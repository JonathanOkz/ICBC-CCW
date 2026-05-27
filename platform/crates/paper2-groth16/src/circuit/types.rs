use ark_bn254::{Bn254, Fr};
use ark_groth16::Proof;
use paper2_core::hexutil::B256;
use serde::{Deserialize, Serialize};

pub const MAX_STEPS: usize = 3;
pub const PROOF_ENCODING_ID: &str = "ark-groth16-bn254-canonical-v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SegmentStatement {
    pub chain_instance_id: u64,
    pub segment_index: u64,
    pub start_height: u64,
    pub end_height: u64,
    pub step_count: u64,
    pub start_root: B256,
    pub end_root: B256,
    pub segment_transcript_commitment: B256,
    pub vk_hash: B256,
    pub circuit_id: u64,
}

#[derive(Debug, Clone)]
pub struct SegmentWitness {
    pub step_prev_roots: [B256; MAX_STEPS],
    pub step_msgs: [B256; MAX_STEPS],
    pub step_next_roots: [B256; MAX_STEPS],
}

#[derive(Debug, Clone)]
pub struct SegmentProofBundle {
    pub statement: SegmentStatement,
    pub witness: SegmentWitness,
    pub public_inputs: Vec<Fr>,
    pub proof: Proof<Bn254>,
}
