use k256::ecdsa::SigningKey;
use paper2_core::attestation_v1::{payload_hash, typed_data_digest, typed_data_json};
use paper2_core::hexutil::{
    decode_b256, decode_hex, encode_b256, encode_hex_prefixed, parse_u64_string_map_key,
};
use paper2_core::local_v1::{execute, verify as verify_local, LocalInputs};
use paper2_core::payload_v1::PayloadV1;
use paper2_core::workload_v1::WorkloadV1;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize)]
struct WorkloadVectorSet {
    vectors: Vec<WorkloadVector>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WorkloadVector {
    workload_jcs: String,
    workload_bytes_hex: String,
    expected: WorkloadExpected,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WorkloadExpected {
    params_workload_hash: String,
    workload_len: usize,
}

#[derive(Debug, Deserialize)]
struct LocalVectorSet {
    vectors: Vec<LocalVector>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LocalVector {
    chain_instance_id: u64,
    genesis_root: String,
    h: u64,
    seed_run: String,
    params_workload_hash: String,
    expected: LocalExpected,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LocalExpected {
    prg: BTreeMap<String, String>,
    step_msg: BTreeMap<String, String>,
    rho: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct AttestationVectorSet {
    vectors: Vec<AttestationVector>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AttestationVector {
    domain: AttestationDomain,
    #[serde(rename = "payloadV1")]
    payload_v1: AttestationPayload,
    #[serde(rename = "typedData")]
    typed_data: Value,
    signer: AttestationSigner,
    expected: AttestationExpected,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AttestationDomain {
    chain_id: u64,
    verifying_contract: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AttestationPayload {
    schema_version: u64,
    chain_instance_id: u64,
    height: u64,
    prev_root: String,
    next_root: String,
    artifact_digest: String,
    vk_hash: String,
    segment_count: u64,
    circuit_id: u64,
    payload_hex: String,
    payload_len: usize,
    payload_hash: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AttestationSigner {
    test_private_key: String,
}

#[derive(Debug, Deserialize)]
struct AttestationExpected {
    signature: String,
}

#[test]
fn workload_v1_vector_matches_canonical_bytes() -> anyhow::Result<()> {
    let vectors: WorkloadVectorSet = read_vector_json("docs/specs/test_vectors/workload_v1.json")?;
    let vector = &vectors.vectors[0];

    let workload = WorkloadV1::new("toy_0", json!({ "n": 10 }));
    let canonical_bytes = workload.canonical_bytes()?;

    assert_eq!(
        String::from_utf8(canonical_bytes.clone())?,
        vector.workload_jcs
    );
    assert_eq!(
        encode_hex_prefixed(&canonical_bytes),
        vector.workload_bytes_hex
    );
    assert_eq!(canonical_bytes.len(), vector.expected.workload_len);
    assert_eq!(
        encode_b256(&workload.params_workload_hash()?),
        vector.expected.params_workload_hash
    );

    Ok(())
}

#[test]
fn local_v1_vector_matches_replay() -> anyhow::Result<()> {
    let vectors: LocalVectorSet = read_vector_json("docs/specs/test_vectors/local_v1.json")?;
    let vector = &vectors.vectors[0];

    let inputs = LocalInputs {
        chain_instance_id: vector.chain_instance_id,
        genesis_root: decode_b256(&vector.genesis_root)?,
        height: vector.h,
        seed_run: decode_b256(&vector.seed_run)?,
        params_workload_hash: decode_b256(&vector.params_workload_hash)?,
    };
    let execution = execute(&inputs);
    verify_local(&inputs, &execution.roots, &execution.omega_bytes)?;

    for (step, expected) in &vector.expected.prg {
        let index = parse_u64_string_map_key(step)? as usize - 1;
        assert_eq!(encode_b256(&execution.prg[index]), *expected);
    }
    for (step, expected) in &vector.expected.step_msg {
        let index = parse_u64_string_map_key(step)? as usize - 1;
        assert_eq!(encode_b256(&execution.step_msgs[index]), *expected);
    }
    for (step, expected) in &vector.expected.rho {
        let index = parse_u64_string_map_key(step)? as usize;
        assert_eq!(encode_b256(&execution.roots[index]), *expected);
    }

    Ok(())
}

#[test]
fn attestation_v1_vector_matches_payload_and_signature() -> anyhow::Result<()> {
    let vectors: AttestationVectorSet =
        read_vector_json("docs/specs/test_vectors/attestation_v1.json")?;
    let vector = &vectors.vectors[0];

    let payload = PayloadV1 {
        schema_version: vector.payload_v1.schema_version,
        chain_instance_id: vector.payload_v1.chain_instance_id,
        height: vector.payload_v1.height,
        prev_root: decode_b256(&vector.payload_v1.prev_root)?,
        next_root: decode_b256(&vector.payload_v1.next_root)?,
        artifact_digest: decode_b256(&vector.payload_v1.artifact_digest)?,
        vk_hash: decode_b256(&vector.payload_v1.vk_hash)?,
        segment_count: vector.payload_v1.segment_count,
        circuit_id: vector.payload_v1.circuit_id,
    };

    let payload_bytes = payload.encode().to_vec();
    assert_eq!(payload_bytes.len(), vector.payload_v1.payload_len);
    assert_eq!(
        encode_hex_prefixed(&payload_bytes),
        vector.payload_v1.payload_hex
    );
    assert_eq!(
        encode_b256(&payload_hash(&payload_bytes)),
        vector.payload_v1.payload_hash
    );
    assert_eq!(PayloadV1::decode(&payload_bytes)?, payload);

    let typed_data = typed_data_json(
        payload.chain_instance_id,
        payload.height,
        &payload_hash(&payload_bytes),
        vector.domain.chain_id,
        &vector.domain.verifying_contract,
    );
    assert_eq!(typed_data, vector.typed_data);

    let digest = typed_data_digest(
        payload.chain_instance_id,
        payload.height,
        &payload_hash(&payload_bytes),
        vector.domain.chain_id,
        &vector.domain.verifying_contract,
    )?;

    let private_key_bytes = decode_hex(&vector.signer.test_private_key)?;
    let signing_key = SigningKey::from_slice(&private_key_bytes)?;
    let (signature, recovery_id) = signing_key.sign_prehash_recoverable(&digest)?;
    let mut signature_bytes = signature.to_bytes().to_vec();
    signature_bytes.push(recovery_id.to_byte() + 27);
    assert_eq!(
        encode_hex_prefixed(&signature_bytes),
        vector.expected.signature
    );

    Ok(())
}

fn read_vector_json<T: for<'de> Deserialize<'de>>(relative: &str) -> anyhow::Result<T> {
    let bytes = fs::read(workspace_root().join(relative))?;
    Ok(serde_json::from_slice(&bytes)?)
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("workspace root should be two levels above paper2-core")
        .to_path_buf()
}
