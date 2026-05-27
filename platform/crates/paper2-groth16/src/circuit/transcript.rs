use super::poseidon::poseidon_config;
use super::types::{SegmentStatement, SegmentWitness, MAX_STEPS};
use anyhow::{bail, Result};
use ark_bn254::Fr;
use ark_crypto_primitives::sponge::poseidon::PoseidonSponge;
use ark_crypto_primitives::sponge::CryptographicSponge;
use ark_ff::{BigInteger, PrimeField};
use paper2_core::artifact_v2::SegmentTranscript;
use paper2_core::hexutil::B256;

pub fn transcript_commitment(
    statement: &SegmentStatement,
    witness: &SegmentWitness,
) -> Result<B256> {
    let mut sponge = PoseidonSponge::<Fr>::new(&poseidon_config());
    sponge.absorb(&statement_inputs(statement, witness));
    let commitment = sponge.squeeze_field_elements(1)[0];
    Ok(fr_to_bytes32(commitment))
}

pub fn witness_from_transcript(transcript: &SegmentTranscript) -> Result<SegmentWitness> {
    if transcript.step_count != 2 && transcript.step_count != 3 {
        bail!("stepCount must be 2 or 3, got {}", transcript.step_count);
    }
    let mut prev = [[0u8; 32]; MAX_STEPS];
    let mut msgs = [[0u8; 32]; MAX_STEPS];
    let mut next = [[0u8; 32]; MAX_STEPS];
    for index in 0..transcript.step_count as usize {
        prev[index] = transcript.step_prev_roots[index];
        msgs[index] = transcript.step_msgs[index];
        next[index] = transcript.step_next_roots[index];
    }
    Ok(SegmentWitness {
        step_prev_roots: prev,
        step_msgs: msgs,
        step_next_roots: next,
    })
}

pub fn statement_from_transcript(
    transcript: &SegmentTranscript,
    vk_hash: &B256,
    circuit_id: u64,
) -> SegmentStatement {
    SegmentStatement {
        chain_instance_id: transcript.chain_instance_id,
        segment_index: transcript.segment_index,
        start_height: transcript.start_height,
        end_height: transcript.end_height,
        step_count: transcript.step_count,
        start_root: transcript.start_root,
        end_root: transcript.end_root,
        segment_transcript_commitment: [0u8; 32],
        vk_hash: *vk_hash,
        circuit_id,
    }
}

pub fn statement_public_inputs(statement: &SegmentStatement) -> Vec<Fr> {
    vec![
        Fr::from(statement.chain_instance_id),
        Fr::from(statement.segment_index),
        Fr::from(statement.start_height),
        Fr::from(statement.end_height),
        Fr::from(statement.step_count),
        bytes32_to_fr(&statement.start_root),
        bytes32_to_fr(&statement.end_root),
        bytes32_to_fr(&statement.segment_transcript_commitment),
        bytes32_to_fr(&statement.vk_hash),
        Fr::from(statement.circuit_id),
    ]
}

pub fn bytes32_to_fr(bytes: &B256) -> Fr {
    Fr::from_be_bytes_mod_order(bytes)
}

pub fn fr_to_bytes32(value: Fr) -> B256 {
    let bytes = value.into_bigint().to_bytes_be();
    let mut out = [0u8; 32];
    let start = 32 - bytes.len();
    out[start..].copy_from_slice(&bytes);
    out
}

fn statement_inputs(statement: &SegmentStatement, witness: &SegmentWitness) -> Vec<Fr> {
    vec![
        Fr::from(statement.chain_instance_id),
        Fr::from(statement.segment_index),
        Fr::from(statement.start_height),
        Fr::from(statement.end_height),
        Fr::from(statement.step_count),
        bytes32_to_fr(&statement.start_root),
        bytes32_to_fr(&statement.end_root),
        bytes32_to_fr(&witness.step_prev_roots[0]),
        bytes32_to_fr(&witness.step_msgs[0]),
        bytes32_to_fr(&witness.step_next_roots[0]),
        bytes32_to_fr(&witness.step_prev_roots[1]),
        bytes32_to_fr(&witness.step_msgs[1]),
        bytes32_to_fr(&witness.step_next_roots[1]),
        bytes32_to_fr(&witness.step_prev_roots[2]),
        bytes32_to_fr(&witness.step_msgs[2]),
        bytes32_to_fr(&witness.step_next_roots[2]),
        bytes32_to_fr(&statement.vk_hash),
        Fr::from(statement.circuit_id),
    ]
}
