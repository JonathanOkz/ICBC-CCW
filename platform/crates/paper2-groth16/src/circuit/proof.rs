use super::constraints::SegmentCircuit;
use super::transcript::{
    statement_from_transcript, statement_public_inputs, transcript_commitment,
    witness_from_transcript,
};
use super::types::{SegmentProofBundle, SegmentStatement};
use anyhow::{bail, Context, Result};
use ark_bn254::Bn254;
use ark_groth16::{prepare_verifying_key, Groth16, Proof, ProvingKey, VerifyingKey};
use paper2_core::artifact_v2::SegmentTranscript;
use paper2_core::hexutil::B256;
use rand_chacha::rand_core::SeedableRng;
use rand_chacha::ChaCha20Rng;

pub fn generate_setup(seed: [u8; 32]) -> Result<(ProvingKey<Bn254>, VerifyingKey<Bn254>)> {
    let circuit = SegmentCircuit::padded_empty();
    let mut rng = ChaCha20Rng::from_seed(seed);
    let proving_key =
        Groth16::<Bn254>::generate_random_parameters_with_reduction(circuit, &mut rng)
            .context("failed to generate Groth16 setup")?;
    let verifying_key = proving_key.vk.clone();
    Ok((proving_key, verifying_key))
}

pub fn build_bundle(
    transcript: &SegmentTranscript,
    vk_hash: &B256,
    circuit_id: u64,
    pk: &ProvingKey<Bn254>,
) -> Result<SegmentProofBundle> {
    let witness = witness_from_transcript(transcript)?;
    let mut statement = statement_from_transcript(transcript, vk_hash, circuit_id);
    statement.segment_transcript_commitment = transcript_commitment(&statement, &witness)?;
    let public_inputs = statement_public_inputs(&statement);
    let circuit = SegmentCircuit {
        statement: statement.clone(),
        witness: witness.clone(),
    };
    let mut rng = ChaCha20Rng::from_seed(deterministic_proof_seed(&statement));
    let proof = Groth16::<Bn254>::create_random_proof_with_reduction(circuit, pk, &mut rng)
        .context("failed to generate Groth16 proof")?;
    Ok(SegmentProofBundle {
        statement,
        witness,
        public_inputs,
        proof,
    })
}

pub fn verify_bundle(
    vk: &VerifyingKey<Bn254>,
    statement: &SegmentStatement,
    proof: &Proof<Bn254>,
) -> Result<()> {
    let pvk = prepare_verifying_key(vk);
    let verified = Groth16::<Bn254>::verify_proof(&pvk, proof, &statement_public_inputs(statement))
        .context("failed to verify Groth16 proof")?;
    if !verified {
        bail!("Groth16 proof verification returned false");
    }
    Ok(())
}

fn deterministic_proof_seed(statement: &SegmentStatement) -> [u8; 32] {
    use sha3::{Digest, Keccak256};
    let mut bytes = Vec::with_capacity(32 * 4);
    bytes.extend_from_slice(&statement.start_root);
    bytes.extend_from_slice(&statement.end_root);
    bytes.extend_from_slice(&statement.segment_transcript_commitment);
    bytes.extend_from_slice(&statement.vk_hash);
    Keccak256::digest(bytes).into()
}
