use anyhow::{anyhow, bail, Result};
use paper2_core::artifact_v2::{
    artifact_digest, segment_bounds, segment_statement_v2_bytes, DescriptorAnchor, DescriptorLocal,
    DescriptorProof, DescriptorV2, ManifestV2, SegmentBounds, SegmentTranscript,
    ToolchainDescriptor, ToolchainProver,
};
use paper2_core::attestation_v1::keccak;
use paper2_core::canonical_json;
use paper2_core::hexutil::{decode_b256, encode_b256, B256};
use paper2_core::local_v1::{execute, verify as verify_local, LocalInputs};
use paper2_core::payload_v1::PayloadV1;
use paper2_core::workload_v1::WorkloadV1;
use paper2_groth16::{
    deserialize_proof, transcript_commitment, verify_bundle, vk_bytes, Bn254, Proof,
    SegmentStatement, VerifyingKey, PROOF_ENCODING_ID,
};
use std::collections::BTreeMap;

use crate::config::{CHAIN_ID, CHAIN_INSTANCE_ID, CIRCUIT_ID};
use crate::host::host_descriptor;
use crate::shell::git_commit;

pub(crate) type ProofRow = (
    SegmentBounds,
    SegmentTranscript,
    SegmentStatement,
    Proof<Bn254>,
    Vec<u8>,
);

pub(crate) fn build_descriptor(
    seed_run: &B256,
    params_workload_hash: &B256,
    height: u64,
    segment_count: u64,
    genesis_root: &B256,
    vk_hash: &B256,
    anchor_address: &str,
    verifier_address: &str,
) -> Result<DescriptorV2> {
    Ok(DescriptorV2 {
        schema_version: 2,
        chain_instance_id: CHAIN_INSTANCE_ID,
        genesis_root: encode_b256(genesis_root),
        local: DescriptorLocal {
            local_spec: "PAPIER2-LOCAL-V1".to_owned(),
            workload_spec: "PAPIER2-WORKLOAD-V1".to_owned(),
            workload_file: "workload.json".to_owned(),
            h: height,
            seed_run: encode_b256(seed_run),
            params_workload_hash: encode_b256(params_workload_hash),
        },
        proof: DescriptorProof {
            artifact_spec: "PAPIER2-ARTIFACT-V2".to_owned(),
            attestation_spec: "PAPIER2-ATTESTATION-V1".to_owned(),
            proof_backend_id: "groth16".to_owned(),
            circuit_id: CIRCUIT_ID,
            segment_count,
            vk_file: "vk.bin".to_owned(),
            vk_hash: encode_b256(vk_hash),
            proof_encoding_id: PROOF_ENCODING_ID.to_owned(),
        },
        anchor: DescriptorAnchor {
            chain_id: CHAIN_ID,
            verifying_contract: anchor_address.to_owned(),
            verifier: verifier_address.to_owned(),
        },
        toolchain: ToolchainDescriptor {
            repo_commit: git_commit().unwrap_or_else(|_| "unknown".to_owned()),
            driver_version: env!("CARGO_PKG_VERSION").to_owned(),
            prover: ToolchainProver {
                implementation: "arkworks-groth16".to_owned(),
                version: "0.5.0".to_owned(),
                proof_encoding_id: PROOF_ENCODING_ID.to_owned(),
            },
            host: host_descriptor(),
        },
    })
}

pub(crate) fn verify_artifact_v2(
    payload_bytes: &[u8],
    workload: &WorkloadV1,
    workload_bytes: &[u8],
    descriptor: &DescriptorV2,
    manifest: &ManifestV2,
    entries: &BTreeMap<String, Vec<u8>>,
    proof_rows: &[ProofRow],
    vk: &VerifyingKey<Bn254>,
) -> Result<()> {
    let payload = PayloadV1::decode(payload_bytes)?;
    let canonical_workload = canonical_json::to_vec(&serde_json::to_value(workload)?)?;
    if canonical_workload != workload_bytes {
        bail!("workload.json is not canonical");
    }
    if workload.params_workload_hash()? != decode_b256(&descriptor.local.params_workload_hash)? {
        bail!("paramsWorkloadHash mismatch");
    }
    if descriptor.chain_instance_id != payload.chain_instance_id {
        bail!("descriptor/payload chainInstanceId mismatch");
    }
    if descriptor.local.h != payload.height {
        bail!("descriptor/payload height mismatch");
    }
    if descriptor.proof.segment_count != payload.segment_count {
        bail!("descriptor/payload segmentCount mismatch");
    }
    if descriptor.proof.circuit_id != payload.circuit_id {
        bail!("descriptor/payload circuitId mismatch");
    }
    if decode_b256(&descriptor.proof.vk_hash)? != payload.vk_hash {
        bail!("descriptor/payload vkHash mismatch");
    }

    let local_inputs = LocalInputs {
        chain_instance_id: descriptor.chain_instance_id,
        genesis_root: decode_b256(&descriptor.genesis_root)?,
        height: descriptor.local.h,
        seed_run: decode_b256(&descriptor.local.seed_run)?,
        params_workload_hash: decode_b256(&descriptor.local.params_workload_hash)?,
    };
    let execution = execute(&local_inputs);
    verify_local(&local_inputs, &execution.roots, &execution.omega_bytes)?;
    if execution.roots[payload.height as usize - 1] != payload.prev_root {
        bail!("payload prevRoot mismatch");
    }
    if execution.roots[payload.height as usize] != payload.next_root {
        bail!("payload nextRoot mismatch");
    }
    if artifact_digest(entries) != payload.artifact_digest {
        bail!("artifactDigest mismatch");
    }
    if keccak(&vk_bytes(vk)?) != payload.vk_hash {
        bail!("vkHash mismatch");
    }

    let expected_bounds = segment_bounds(local_inputs.height, payload.segment_count)?;
    if manifest.segment_count != payload.segment_count {
        bail!("manifest segmentCount mismatch");
    }
    if manifest.schema_version != 2 {
        bail!("manifest schemaVersion mismatch");
    }
    if manifest.segments.len() != expected_bounds.len() {
        bail!("manifest segment length mismatch");
    }

    for (index, (bound, transcript, statement, proof, proof_bytes)) in proof_rows.iter().enumerate()
    {
        let segment = &manifest.segments[index];
        if bound.start_height != segment.start_height || bound.end_height != segment.end_height {
            bail!("manifest deterministic segmentation mismatch");
        }
        if encode_b256(&execution.roots[bound.start_height as usize]) != segment.start_root {
            bail!("manifest startRoot mismatch");
        }
        if encode_b256(&execution.roots[bound.end_height as usize]) != segment.end_root {
            bail!("manifest endRoot mismatch");
        }
        let expected_commitment = transcript_commitment(
            statement,
            &paper2_groth16::witness_from_transcript(transcript)?,
        )?;
        if expected_commitment != decode_b256(&segment.segment_transcript_commitment)? {
            bail!("segment transcript commitment mismatch");
        }
        let statement_bytes = segment_statement_v2_bytes(
            statement.chain_instance_id,
            statement.segment_index,
            statement.start_height,
            statement.end_height,
            statement.step_count,
            &statement.start_root,
            &statement.end_root,
            &statement.segment_transcript_commitment,
            &statement.vk_hash,
            statement.circuit_id,
        );
        if statement_bytes.is_empty() {
            bail!("empty SegmentStatementV2 bytes");
        }
        let proof_name = format!("proofs/segment_{}.bin", bound.index);
        let stored = entries
            .get(&proof_name)
            .ok_or_else(|| anyhow!("missing proof entry {proof_name}"))?;
        if stored != proof_bytes {
            bail!("stored proof bytes mismatch");
        }
        verify_bundle(vk, statement, proof)?;
        let roundtrip_proof = deserialize_proof(stored)?;
        verify_bundle(vk, statement, &roundtrip_proof)?;
    }

    Ok(())
}
