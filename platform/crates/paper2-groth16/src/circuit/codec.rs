use anyhow::{Context, Result};
use ark_bn254::Bn254;
use ark_groth16::{Proof, ProvingKey, VerifyingKey};
use ark_serialize::{CanonicalDeserialize, CanonicalSerialize, Compress, Validate};
use paper2_core::hexutil::encode_hex_prefixed;
use std::fs;
use std::path::Path;

pub fn save_proving_key(path: &Path, pk: &ProvingKey<Bn254>) -> Result<()> {
    let mut bytes = Vec::new();
    pk.serialize_with_mode(&mut bytes, Compress::Yes)
        .context("failed to serialize proving key")?;
    fs::write(path, bytes)
        .with_context(|| format!("failed to write proving key to {}", path.display()))?;
    Ok(())
}

pub fn save_verifying_key(path: &Path, vk: &VerifyingKey<Bn254>) -> Result<()> {
    let mut bytes = Vec::new();
    vk.serialize_with_mode(&mut bytes, Compress::Yes)
        .context("failed to serialize verifying key")?;
    fs::write(path, bytes)
        .with_context(|| format!("failed to write verifying key to {}", path.display()))?;
    Ok(())
}

pub fn load_proving_key(path: &Path) -> Result<ProvingKey<Bn254>> {
    let bytes = fs::read(path)
        .with_context(|| format!("failed to read proving key from {}", path.display()))?;
    ProvingKey::<Bn254>::deserialize_with_mode(bytes.as_slice(), Compress::Yes, Validate::Yes)
        .context("failed to deserialize proving key")
}

pub fn load_verifying_key(path: &Path) -> Result<VerifyingKey<Bn254>> {
    let bytes = fs::read(path)
        .with_context(|| format!("failed to read verifying key from {}", path.display()))?;
    deserialize_verifying_key(&bytes)
}

pub fn deserialize_verifying_key(bytes: &[u8]) -> Result<VerifyingKey<Bn254>> {
    VerifyingKey::<Bn254>::deserialize_with_mode(bytes, Compress::Yes, Validate::Yes)
        .context("failed to deserialize verifying key")
}

pub fn serialize_proof(proof: &Proof<Bn254>) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    proof
        .serialize_with_mode(&mut bytes, Compress::Yes)
        .context("failed to serialize proof")?;
    Ok(bytes)
}

pub fn deserialize_proof(bytes: &[u8]) -> Result<Proof<Bn254>> {
    Proof::<Bn254>::deserialize_with_mode(bytes, Compress::Yes, Validate::Yes)
        .context("failed to deserialize proof")
}

pub fn vk_bytes(vk: &VerifyingKey<Bn254>) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    vk.serialize_with_mode(&mut bytes, Compress::Yes)?;
    Ok(bytes)
}

pub fn proof_bytes_hex(proof: &Proof<Bn254>) -> Result<String> {
    Ok(encode_hex_prefixed(&serialize_proof(proof)?))
}
