use crate::canonical_json;
use crate::hexutil::{encode_b256, u32_be, u64_be, B256};
use crate::local_v1::{LocalExecution, LocalInputs};
use crate::payload_v1::PayloadV1;
use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha3::{Digest, Keccak256};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DescriptorLocal {
    pub local_spec: String,
    pub workload_spec: String,
    pub workload_file: String,
    pub h: u64,
    pub seed_run: String,
    pub params_workload_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DescriptorProof {
    pub artifact_spec: String,
    pub attestation_spec: String,
    pub proof_backend_id: String,
    pub circuit_id: u64,
    pub segment_count: u64,
    pub vk_file: String,
    pub vk_hash: String,
    pub proof_encoding_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DescriptorAnchor {
    pub chain_id: u64,
    pub verifying_contract: String,
    pub verifier: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolchainDescriptor {
    pub repo_commit: String,
    pub driver_version: String,
    pub prover: ToolchainProver,
    pub host: ToolchainHost,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolchainProver {
    pub implementation: String,
    pub version: String,
    pub proof_encoding_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolchainHost {
    pub os: String,
    pub arch: String,
    pub cpu: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DescriptorV2 {
    pub schema_version: u64,
    pub chain_instance_id: u64,
    pub genesis_root: String,
    pub local: DescriptorLocal,
    pub proof: DescriptorProof,
    pub anchor: DescriptorAnchor,
    pub toolchain: ToolchainDescriptor,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestSegmentV2 {
    pub index: u64,
    pub start_height: u64,
    pub end_height: u64,
    pub start_root: String,
    pub end_root: String,
    pub segment_transcript_commitment: String,
    pub proof_file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestV2 {
    pub schema_version: u64,
    pub segment_count: u64,
    pub segments: Vec<ManifestSegmentV2>,
}

#[derive(Debug, Clone)]
pub struct SegmentBounds {
    pub index: u64,
    pub start_height: u64,
    pub end_height: u64,
}

pub fn segment_bounds(height: u64, segment_count: u64) -> Result<Vec<SegmentBounds>> {
    if height == 0 {
        bail!("height must be >= 1");
    }
    if segment_count == 0 || segment_count > height {
        bail!("segmentCount must satisfy 1 <= m <= h");
    }

    let q = height / segment_count;
    let r = height % segment_count;
    let mut start = 0u64;
    let mut out = Vec::with_capacity(segment_count as usize);

    for index in 0..segment_count {
        let len = if index < r { q + 1 } else { q };
        let end = start + len;
        out.push(SegmentBounds {
            index,
            start_height: start,
            end_height: end,
        });
        start = end;
    }

    Ok(out)
}

pub fn segment_statement_v2_bytes(
    chain_instance_id: u64,
    segment_index: u64,
    start_height: u64,
    end_height: u64,
    step_count: u64,
    start_root: &B256,
    end_root: &B256,
    segment_transcript_commitment: &B256,
    vk_hash: &B256,
    circuit_id: u64,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(1 + 8 * 7 + 32 * 4);
    out.push(0x21);
    out.extend_from_slice(&u64_be(2));
    out.extend_from_slice(&u64_be(chain_instance_id));
    out.extend_from_slice(&u64_be(segment_index));
    out.extend_from_slice(&u64_be(start_height));
    out.extend_from_slice(&u64_be(end_height));
    out.extend_from_slice(&u64_be(step_count));
    out.extend_from_slice(start_root);
    out.extend_from_slice(end_root);
    out.extend_from_slice(segment_transcript_commitment);
    out.extend_from_slice(vk_hash);
    out.extend_from_slice(&u64_be(circuit_id));
    out
}

pub fn descriptor_value(descriptor: &DescriptorV2) -> Value {
    serde_json::to_value(descriptor).expect("descriptor serialization should never fail")
}

pub fn manifest_value(manifest: &ManifestV2) -> Value {
    serde_json::to_value(manifest).expect("manifest serialization should never fail")
}

pub fn descriptor_bytes(descriptor: &DescriptorV2) -> Result<Vec<u8>> {
    canonical_json::to_vec(&descriptor_value(descriptor))
}

pub fn manifest_bytes(manifest: &ManifestV2) -> Result<Vec<u8>> {
    canonical_json::to_vec(&manifest_value(manifest))
}

pub fn artifact_digest(entries: &BTreeMap<String, Vec<u8>>) -> B256 {
    let mut encoded = Vec::with_capacity(1 + 4 + entries.len() * 32);
    encoded.push(0x11);
    encoded.extend_from_slice(&u32_be(entries.len() as u32));

    for (name, bytes) in entries {
        let name_hash = Keccak256::digest(name.as_bytes());
        let content_hash = Keccak256::digest(bytes);
        let content_len = u64_be(bytes.len() as u64);

        let mut entry = Vec::with_capacity(1 + 32 + 32 + 8);
        entry.push(0x10);
        entry.extend_from_slice(&name_hash);
        entry.extend_from_slice(&content_hash);
        entry.extend_from_slice(&content_len);
        encoded.extend_from_slice(&Keccak256::digest(entry));
    }

    Keccak256::digest(encoded).into()
}

pub fn artifact_size_metrics(entries: &BTreeMap<String, Vec<u8>>) -> (u64, u64) {
    let mut total = 0u64;
    let mut proofs = 0u64;

    for (name, bytes) in entries {
        total += bytes.len() as u64;
        if name.starts_with("proofs/segment_") && name.ends_with(".bin") {
            proofs += bytes.len() as u64;
        }
    }

    (total, proofs)
}

#[derive(Debug, Clone)]
pub struct SegmentTranscript {
    pub chain_instance_id: u64,
    pub segment_index: u64,
    pub start_height: u64,
    pub end_height: u64,
    pub step_count: u64,
    pub start_root: B256,
    pub end_root: B256,
    pub step_prev_roots: Vec<B256>,
    pub step_msgs: Vec<B256>,
    pub step_next_roots: Vec<B256>,
}

pub fn transcript_for_segment(
    local_inputs: &LocalInputs,
    execution: &LocalExecution,
    bounds: &SegmentBounds,
) -> SegmentTranscript {
    let step_count = bounds.end_height - bounds.start_height;
    let mut step_prev_roots = Vec::with_capacity(step_count as usize);
    let mut step_msgs = Vec::with_capacity(step_count as usize);
    let mut step_next_roots = Vec::with_capacity(step_count as usize);

    for height in bounds.start_height..bounds.end_height {
        step_prev_roots.push(execution.roots[height as usize]);
        step_msgs.push(execution.step_msgs[height as usize]);
        step_next_roots.push(execution.roots[height as usize + 1]);
    }

    SegmentTranscript {
        chain_instance_id: local_inputs.chain_instance_id,
        segment_index: bounds.index,
        start_height: bounds.start_height,
        end_height: bounds.end_height,
        step_count,
        start_root: execution.roots[bounds.start_height as usize],
        end_root: execution.roots[bounds.end_height as usize],
        step_prev_roots,
        step_msgs,
        step_next_roots,
    }
}

pub fn build_manifest(
    local_inputs: &LocalInputs,
    execution: &LocalExecution,
    segment_count: u64,
    commitments: &[B256],
) -> Result<ManifestV2> {
    let bounds = segment_bounds(local_inputs.height, segment_count)?;
    let mut segments = Vec::with_capacity(bounds.len());

    for (index, bound) in bounds.iter().enumerate() {
        segments.push(ManifestSegmentV2 {
            index: bound.index,
            start_height: bound.start_height,
            end_height: bound.end_height,
            start_root: encode_b256(&execution.roots[bound.start_height as usize]),
            end_root: encode_b256(&execution.roots[bound.end_height as usize]),
            segment_transcript_commitment: encode_b256(&commitments[index]),
            proof_file: format!("proofs/segment_{}.bin", bound.index),
        });
    }

    Ok(ManifestV2 {
        schema_version: 2,
        segment_count,
        segments,
    })
}

pub fn claim_from_payload(payload: &PayloadV1) -> Value {
    json!({
        "chainInstanceId": payload.chain_instance_id,
        "height": payload.height,
        "prevRoot": encode_b256(&payload.prev_root),
        "nextRoot": encode_b256(&payload.next_root),
    })
}
