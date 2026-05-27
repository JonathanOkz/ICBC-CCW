use anyhow::{anyhow, Result};
use paper2_core::artifact_v2::{
    self, artifact_digest, artifact_size_metrics, DescriptorV2, ManifestV2,
};
use paper2_core::attestation_v1::payload_hash;
use paper2_core::hexutil::{decode_b256, decode_hex, encode_b256};
use paper2_core::local_v1::{execute, LocalInputs};
use paper2_core::payload_v1::PayloadV1;
use paper2_core::workload_v1::WorkloadV1;
use paper2_groth16::{
    deserialize_proof, deserialize_verifying_key, statement_from_transcript, transcript_commitment,
    witness_from_transcript, Bn254, Proof, VerifyingKey,
};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::fs;

use crate::artifact_check::{verify_artifact_v2, ProofRow};
use crate::layout::WorkspaceLayout;

#[derive(Debug, Deserialize)]
struct ArtifactVectorSet {
    vectors: Vec<ArtifactVector>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ArtifactVector {
    payload_hex: String,
    workload_bytes_hex: String,
    descriptor_bytes_hex: String,
    manifest_bytes_hex: String,
    vk_bytes_hex: String,
    proofs: Vec<ArtifactProofBlob>,
    expected: ArtifactExpected,
}

#[derive(Debug, Deserialize)]
struct ArtifactProofBlob {
    name: String,
    #[serde(rename = "bytesHex")]
    bytes_hex: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ArtifactExpected {
    params_workload_hash: String,
    vk_hash: String,
    payload_hash: String,
    artifact_digest: String,
    b_art_total: u64,
    b_art_proofs: u64,
    segment_transcript_commitments: HashMap<String, String>,
}

struct ArtifactFixture {
    payload_bytes: Vec<u8>,
    workload: WorkloadV1,
    workload_bytes: Vec<u8>,
    descriptor: DescriptorV2,
    manifest: ManifestV2,
    entries: BTreeMap<String, Vec<u8>>,
    proof_rows: Vec<ProofRow>,
    vk: VerifyingKey<Bn254>,
    expected: ArtifactExpected,
}

#[test]
fn artifact_v2_vector_verifies_and_matches_metrics() -> Result<()> {
    let fixture = load_artifact_v2_fixture()?;
    let payload = PayloadV1::decode(&fixture.payload_bytes)?;

    assert_eq!(
        encode_b256(&payload_hash(&fixture.payload_bytes)),
        fixture.expected.payload_hash
    );
    assert_eq!(
        encode_b256(&artifact_digest(&fixture.entries)),
        fixture.expected.artifact_digest
    );
    assert_eq!(encode_b256(&payload.vk_hash), fixture.expected.vk_hash);
    assert_eq!(
        fixture.descriptor.local.params_workload_hash,
        fixture.expected.params_workload_hash
    );
    assert_eq!(
        artifact_size_metrics(&fixture.entries),
        (fixture.expected.b_art_total, fixture.expected.b_art_proofs)
    );

    for segment in &fixture.manifest.segments {
        let expected = fixture
            .expected
            .segment_transcript_commitments
            .get(&segment.index.to_string())
            .expect("missing expected segment commitment");
        assert_eq!(&segment.segment_transcript_commitment, expected);
    }

    verify_artifact_v2(
        &fixture.payload_bytes,
        &fixture.workload,
        &fixture.workload_bytes,
        &fixture.descriptor,
        &fixture.manifest,
        &fixture.entries,
        &fixture.proof_rows,
        &fixture.vk,
    )?;

    Ok(())
}

#[test]
fn artifact_v2_rejects_corrupted_proof_blob() -> Result<()> {
    let mut fixture = load_artifact_v2_fixture()?;
    let proof_name = "proofs/segment_0.bin".to_owned();
    let corrupted = fixture
        .entries
        .get(&proof_name)
        .expect("proof entry must exist")
        .iter()
        .enumerate()
        .map(|(index, byte)| if index == 0 { byte ^ 0x01 } else { *byte })
        .collect::<Vec<_>>();
    fixture
        .entries
        .insert(proof_name.clone(), corrupted.clone());
    fixture.proof_rows[0].4 = corrupted;

    verify_artifact_v2(
        &fixture.payload_bytes,
        &fixture.workload,
        &fixture.workload_bytes,
        &fixture.descriptor,
        &fixture.manifest,
        &fixture.entries,
        &fixture.proof_rows,
        &fixture.vk,
    )
    .expect_err("corrupted proof blob must be rejected");

    Ok(())
}

#[test]
fn artifact_v2_rejects_corrupted_manifest_field() -> Result<()> {
    let fixture = load_artifact_v2_fixture()?;
    let mut manifest = fixture.manifest.clone();
    manifest.segments[0].end_root = encode_b256(&[0u8; 32]);

    let error = verify_artifact_v2(
        &fixture.payload_bytes,
        &fixture.workload,
        &fixture.workload_bytes,
        &fixture.descriptor,
        &manifest,
        &fixture.entries,
        &fixture.proof_rows,
        &fixture.vk,
    )
    .unwrap_err();
    assert!(error.to_string().contains("manifest endRoot mismatch"));

    Ok(())
}

#[test]
fn artifact_v2_rejects_corrupted_commitment() -> Result<()> {
    let fixture = load_artifact_v2_fixture()?;
    let mut manifest = fixture.manifest.clone();
    manifest.segments[0].segment_transcript_commitment = encode_b256(&[0u8; 32]);

    let error = verify_artifact_v2(
        &fixture.payload_bytes,
        &fixture.workload,
        &fixture.workload_bytes,
        &fixture.descriptor,
        &manifest,
        &fixture.entries,
        &fixture.proof_rows,
        &fixture.vk,
    )
    .unwrap_err();
    assert!(error
        .to_string()
        .contains("segment transcript commitment mismatch"));

    Ok(())
}

fn load_artifact_v2_fixture() -> Result<ArtifactFixture> {
    let layout = WorkspaceLayout::discover();
    let vectors: ArtifactVectorSet = serde_json::from_slice(&fs::read(
        layout.specs_root().join("test_vectors/artifact_v2.json"),
    )?)?;
    let vector = vectors
        .vectors
        .into_iter()
        .next()
        .ok_or_else(|| anyhow!("missing artifact vector"))?;

    let payload_bytes = decode_hex(&vector.payload_hex)?;
    let workload_bytes = decode_hex(&vector.workload_bytes_hex)?;
    let descriptor_bytes = decode_hex(&vector.descriptor_bytes_hex)?;
    let manifest_bytes = decode_hex(&vector.manifest_bytes_hex)?;
    let vk_bytes = decode_hex(&vector.vk_bytes_hex)?;

    let workload: WorkloadV1 = serde_json::from_slice(&workload_bytes)?;
    let descriptor: DescriptorV2 = serde_json::from_slice(&descriptor_bytes)?;
    let manifest: ManifestV2 = serde_json::from_slice(&manifest_bytes)?;
    let vk = deserialize_verifying_key(&vk_bytes)?;

    let mut entries = BTreeMap::new();
    entries.insert("descriptor.json".to_owned(), descriptor_bytes);
    entries.insert("manifest.json".to_owned(), manifest_bytes);
    entries.insert("workload.json".to_owned(), workload_bytes.clone());
    entries.insert("vk.bin".to_owned(), vk_bytes);
    for proof in &vector.proofs {
        entries.insert(proof.name.clone(), decode_hex(&proof.bytes_hex)?);
    }

    let payload = PayloadV1::decode(&payload_bytes)?;
    let local_inputs = LocalInputs {
        chain_instance_id: descriptor.chain_instance_id,
        genesis_root: decode_b256(&descriptor.genesis_root)?,
        height: descriptor.local.h,
        seed_run: decode_b256(&descriptor.local.seed_run)?,
        params_workload_hash: decode_b256(&descriptor.local.params_workload_hash)?,
    };
    let execution = execute(&local_inputs);
    let bounds = artifact_v2::segment_bounds(payload.height, payload.segment_count)?;

    let mut proof_rows = Vec::<ProofRow>::new();
    for bound in bounds {
        let transcript = artifact_v2::transcript_for_segment(&local_inputs, &execution, &bound);
        let mut statement =
            statement_from_transcript(&transcript, &payload.vk_hash, payload.circuit_id);
        statement.segment_transcript_commitment =
            transcript_commitment(&statement, &witness_from_transcript(&transcript)?)?;
        let proof_name = format!("proofs/segment_{}.bin", bound.index);
        let proof_bytes = entries
            .get(&proof_name)
            .cloned()
            .ok_or_else(|| anyhow!("missing proof entry {proof_name}"))?;
        let proof: Proof<Bn254> = deserialize_proof(&proof_bytes)?;
        proof_rows.push((bound, transcript, statement, proof, proof_bytes));
    }

    Ok(ArtifactFixture {
        payload_bytes,
        workload,
        workload_bytes,
        descriptor,
        manifest,
        entries,
        proof_rows,
        vk,
        expected: vector.expected,
    })
}
