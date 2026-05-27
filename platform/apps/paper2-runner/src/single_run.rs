use anyhow::{anyhow, bail, Context, Result};
use paper2_core::artifact_v2::{
    artifact_digest, artifact_size_metrics, build_manifest, descriptor_bytes, manifest_bytes,
    segment_bounds, transcript_for_segment,
};
use paper2_core::attestation_v1::{keccak, payload_hash, typed_data_json};
use paper2_core::hexutil::{decode_hex, encode_b256, encode_hex_prefixed, B256};
use paper2_core::local_v1::{execute, verify as verify_local, LocalInputs};
use paper2_core::payload_v1::PayloadV1;
use paper2_core::workload_v1::workload_for_run;
use paper2_groth16::{
    build_bundle, load_proving_key, load_verifying_key, serialize_proof, vk_bytes,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::time::Instant;

use crate::abi::{
    decode_abi_bool_output, decode_abi_bytes_output, parse_key_value_output, parse_u64_maybe_hex,
};
use crate::artifact_check::{build_descriptor, verify_artifact_v2, ProofRow};
use crate::campaign::segment_count_for_height;
use crate::config::{
    CHAIN_ID, CHAIN_INSTANCE_ID, CIRCUIT_ID, DEPLOYER_PRIVATE_KEY, GENESIS_ROOT_HEX,
    VERIFIER_PRIVATE_KEY,
};
use crate::evm::{deploy_contracts, ensure_foundry_build, start_anvil};
use crate::layout::WorkspaceLayout;
use crate::model::{RunMetrics, RunSummary};
use crate::setup::ensure_setup;
use crate::shell::{run_command_capture, write_json_pretty};

pub(crate) fn run_single_run(height: u64, seed_run: B256, run_id: &str) -> Result<RunSummary> {
    ensure_setup()?;
    let layout = WorkspaceLayout::discover();
    let run_dir = layout.runs_root().join(run_id);
    if run_dir.exists() {
        fs::remove_dir_all(&run_dir).with_context(|| {
            format!(
                "failed to replace existing run directory {}",
                run_dir.display()
            )
        })?;
    }
    fs::create_dir_all(run_dir.join("proofs"))?;

    let segment_count = segment_count_for_height(height)?;
    let workload = workload_for_run(height, segment_count, run_id);
    let workload_bytes = workload.canonical_bytes()?;
    let params_workload_hash = workload.params_workload_hash()?;
    let genesis_root = paper2_core::hexutil::decode_b256(GENESIS_ROOT_HEX)?;

    let local_inputs = LocalInputs {
        chain_instance_id: CHAIN_INSTANCE_ID,
        genesis_root,
        height,
        seed_run,
        params_workload_hash,
    };

    let tau_exec_start = Instant::now();
    let execution = execute(&local_inputs);
    let tau_exec_s = tau_exec_start.elapsed().as_secs_f64();

    verify_local(&local_inputs, &execution.roots, &execution.omega_bytes)?;

    ensure_foundry_build(&layout)?;
    let verifier_address = run_command_capture(
        &layout.repo_root,
        "cast",
        &["wallet", "address", "--private-key", VERIFIER_PRIVATE_KEY],
    )?
    .trim()
    .to_owned();

    let setup_dir = layout.setup_root();
    let pk = load_proving_key(&setup_dir.join("proving_key.bin"))?;
    let vk = load_verifying_key(&setup_dir.join("vk.bin"))?;
    let vk_bytes_value = vk_bytes(&vk)?;
    let vk_hash = keccak(&vk_bytes_value);

    let anvil = start_anvil()?;
    let deployment = deploy_contracts(
        &layout.evm_root,
        &anvil.rpc_url,
        &verifier_address,
        &vk_hash,
    )?;

    let bounds = segment_bounds(height, segment_count)?;
    let tau_prove_start = Instant::now();
    let mut commitments = Vec::with_capacity(bounds.len());
    let mut proof_bytes_by_name = BTreeMap::<String, Vec<u8>>::new();
    let mut proof_rows = Vec::<ProofRow>::with_capacity(bounds.len());
    for bound in &bounds {
        let transcript = transcript_for_segment(&local_inputs, &execution, bound);
        let bundle = build_bundle(&transcript, &vk_hash, CIRCUIT_ID, &pk)?;
        commitments.push(bundle.statement.segment_transcript_commitment);
        let proof_bytes = serialize_proof(&bundle.proof)?;
        let proof_name = format!("proofs/segment_{}.bin", bound.index);
        proof_bytes_by_name.insert(proof_name, proof_bytes.clone());
        proof_rows.push((
            bound.clone(),
            transcript,
            bundle.statement,
            bundle.proof,
            proof_bytes,
        ));
    }
    let tau_prove_s = tau_prove_start.elapsed().as_secs_f64();

    let manifest = build_manifest(&local_inputs, &execution, segment_count, &commitments)?;
    let descriptor = build_descriptor(
        &seed_run,
        &params_workload_hash,
        height,
        segment_count,
        &genesis_root,
        &vk_hash,
        &deployment.anchor,
        &verifier_address,
    )?;
    let descriptor_bytes_value = descriptor_bytes(&descriptor)?;
    let manifest_bytes_value = manifest_bytes(&manifest)?;

    let mut artifact_entries = BTreeMap::<String, Vec<u8>>::new();
    artifact_entries.insert("descriptor.json".to_owned(), descriptor_bytes_value.clone());
    artifact_entries.insert("manifest.json".to_owned(), manifest_bytes_value.clone());
    artifact_entries.insert("workload.json".to_owned(), workload_bytes.clone());
    artifact_entries.insert("vk.bin".to_owned(), vk_bytes_value.clone());
    for (name, bytes) in &proof_bytes_by_name {
        artifact_entries.insert(name.clone(), bytes.clone());
    }

    let artifact_digest_value = artifact_digest(&artifact_entries);
    let (b_art_total, b_art_proofs) = artifact_size_metrics(&artifact_entries);

    let payload = PayloadV1 {
        schema_version: 1,
        chain_instance_id: CHAIN_INSTANCE_ID,
        height,
        prev_root: execution.roots[height as usize - 1],
        next_root: execution.roots[height as usize],
        artifact_digest: artifact_digest_value,
        vk_hash,
        segment_count,
        circuit_id: CIRCUIT_ID,
    };
    let payload_bytes = payload.encode().to_vec();
    let payload_hash_value = payload_hash(&payload_bytes);

    let typed_data = typed_data_json(
        payload.chain_instance_id,
        payload.height,
        &payload_hash_value,
        CHAIN_ID,
        &deployment.anchor,
    );
    let typed_data_bytes = serde_json::to_vec_pretty(&typed_data)?;
    let typed_data_path = run_dir.join("typed_data.json");
    fs::write(&typed_data_path, &typed_data_bytes)?;

    let signature_hex = run_command_capture(
        &layout.repo_root,
        "cast",
        &[
            "wallet",
            "sign",
            "--private-key",
            VERIFIER_PRIVATE_KEY,
            "--data",
            "--from-file",
            typed_data_path
                .to_str()
                .ok_or_else(|| anyhow!("invalid typed data path"))?,
        ],
    )?;
    let signature_hex = signature_hex.trim().to_owned();
    let signature_bytes = decode_hex(&signature_hex)?;

    let tau_ver_off_start = Instant::now();
    verify_artifact_v2(
        &payload_bytes,
        &workload,
        &workload_bytes,
        &descriptor,
        &manifest,
        &artifact_entries,
        &proof_rows,
        &vk,
    )?;
    let tau_ver_off_s = tau_ver_off_start.elapsed().as_secs_f64();

    let send_output = run_command_capture(
        &layout.repo_root,
        "cast",
        &[
            "send",
            "--rpc-url",
            &anvil.rpc_url,
            "--private-key",
            DEPLOYER_PRIVATE_KEY,
            &deployment.anchor,
            "materialize(bytes,bytes)",
            &encode_hex_prefixed(&payload_bytes),
            &signature_hex,
        ],
    )?;
    let send_map = parse_key_value_output(&send_output);
    let tx_hash = send_map
        .get("transactionHash")
        .cloned()
        .ok_or_else(|| anyhow!("cast send output missing transactionHash"))?;
    let c_pub = parse_u64_maybe_hex(
        send_map
            .get("gasUsed")
            .ok_or_else(|| anyhow!("cast send output missing gasUsed"))?,
    )?;

    let tx_json: Value = serde_json::from_str(&run_command_capture(
        &layout.repo_root,
        "cast",
        &["tx", &tx_hash, "--rpc-url", &anvil.rpc_url, "--json"],
    )?)?;
    let input_hex = tx_json["input"]
        .as_str()
        .ok_or_else(|| anyhow!("missing tx input field"))?;
    let b_calldata = ((input_hex.len() - 2) / 2) as u64;

    let record_output_hex = run_command_capture(
        &layout.repo_root,
        "cast",
        &[
            "call",
            &deployment.anchor,
            "record(uint64)",
            &height.to_string(),
            "--rpc-url",
            &anvil.rpc_url,
        ],
    )?;
    let stored_payload = decode_abi_bytes_output(record_output_hex.trim())?;
    if stored_payload != payload_bytes {
        bail!("stored record mismatch after publication");
    }

    let checkpointed_output_hex = run_command_capture(
        &layout.repo_root,
        "cast",
        &[
            "call",
            &deployment.consumer,
            "isCheckpointed(uint64)",
            &height.to_string(),
            "--rpc-url",
            &anvil.rpc_url,
        ],
    )?;
    if !decode_abi_bool_output(checkpointed_output_hex.trim())? {
        bail!("CheckpointConsumer did not observe the checkpoint");
    }

    fs::write(run_dir.join("workload.json"), &workload_bytes)?;
    fs::write(run_dir.join("descriptor.json"), &descriptor_bytes_value)?;
    fs::write(run_dir.join("manifest.json"), &manifest_bytes_value)?;
    fs::write(run_dir.join("vk.bin"), &vk_bytes_value)?;
    for (name, bytes) in &proof_bytes_by_name {
        fs::write(run_dir.join(name), bytes)?;
    }
    fs::write(run_dir.join("payload.bin"), &payload_bytes)?;
    fs::write(run_dir.join("attestation.sig"), &signature_bytes)?;

    let metrics = RunMetrics {
        tau_exec_s,
        tau_prove_s,
        tau_ver_off_s,
        b_art_total,
        b_art_proofs,
        b_post: payload_bytes.len() as u64,
        b_att: signature_bytes.len() as u64,
        b_calldata,
        c_pub,
    };

    let summary = RunSummary {
        run_id: run_id.to_owned(),
        height,
        segment_count,
        seed_run: encode_b256(&seed_run),
        artifact_digest: encode_b256(&artifact_digest_value),
        vk_hash: encode_b256(&vk_hash),
        verifier_address: verifier_address.clone(),
        anchor_address: deployment.anchor.clone(),
        consumer_address: deployment.consumer.clone(),
        payload_hash: encode_b256(&payload_hash_value),
        metrics: metrics.clone(),
    };

    write_json_pretty(run_dir.join("metrics.json"), &metrics)?;
    write_json_pretty(run_dir.join("summary.json"), &summary)?;

    Ok(summary)
}
