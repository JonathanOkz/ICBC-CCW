use anyhow::Result;
use paper2_core::attestation_v1::keccak;
use paper2_core::hexutil::{decode_b256, encode_b256};
use paper2_groth16::{
    generate_setup, save_proving_key, save_verifying_key, vk_bytes, PROOF_ENCODING_ID,
};
use std::fs;

use crate::config::{CIRCUIT_ID, SETUP_SEED_HEX};
use crate::layout::WorkspaceLayout;
use crate::model::SetupMetadata;
use crate::shell::write_json_pretty;

pub(crate) fn run_setup() -> Result<()> {
    let layout = WorkspaceLayout::discover();
    let setup_dir = layout.setup_root();
    fs::create_dir_all(&setup_dir)?;

    let seed = decode_b256(SETUP_SEED_HEX)?;
    let (pk, vk) = generate_setup(seed)?;
    let proving_key_path = setup_dir.join("proving_key.bin");
    let verifying_key_path = setup_dir.join("vk.bin");
    save_proving_key(&proving_key_path, &pk)?;
    save_verifying_key(&verifying_key_path, &vk)?;

    let vk_hash = keccak(&vk_bytes(&vk)?);
    let metadata = SetupMetadata {
        setup_seed: SETUP_SEED_HEX.to_owned(),
        vk_hash: encode_b256(&vk_hash),
        proof_encoding_id: PROOF_ENCODING_ID.to_owned(),
        circuit_id: CIRCUIT_ID,
    };
    write_json_pretty(setup_dir.join("setup.json"), &metadata)?;
    Ok(())
}

pub(crate) fn ensure_setup() -> Result<()> {
    let layout = WorkspaceLayout::discover();
    let setup_dir = layout.setup_root();
    if !setup_dir.join("proving_key.bin").exists() || !setup_dir.join("vk.bin").exists() {
        run_setup()?;
    }
    Ok(())
}
