use crate::hexutil::{decode_hex, encode_hex_prefixed, B256};
use anyhow::{bail, Result};
use serde_json::{json, Value};
use sha3::{Digest, Keccak256};

pub const NAME: &str = "Papier2Anchor";
pub const VERSION: &str = "1";

pub fn payload_hash(payload: &[u8]) -> B256 {
    Keccak256::digest(payload).into()
}

pub fn domain_separator(chain_id: u64, verifying_contract: &str) -> Result<B256> {
    let verifying_contract_bytes = decode_hex(verifying_contract)?;
    if verifying_contract_bytes.len() != 20 {
        bail!(
            "expected 20-byte verifyingContract, got {}",
            verifying_contract_bytes.len()
        );
    }

    let mut encoded = Vec::with_capacity(32 * 5);
    encoded.extend_from_slice(&keccak(
        b"EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)",
    ));
    encoded.extend_from_slice(&keccak(NAME.as_bytes()));
    encoded.extend_from_slice(&keccak(VERSION.as_bytes()));
    encoded.extend_from_slice(&left_pad32(&chain_id.to_be_bytes()));
    encoded.extend_from_slice(&left_pad32(&verifying_contract_bytes));
    Ok(keccak(&encoded))
}

pub fn struct_hash(chain_instance_id: u64, height: u64, payload_hash: &B256) -> B256 {
    let mut encoded = Vec::with_capacity(32 * 4);
    encoded.extend_from_slice(&keccak(
        b"MaterializeAttestationV1(uint64 chainInstanceId,uint64 height,bytes32 payloadHash)",
    ));
    encoded.extend_from_slice(&left_pad32(&chain_instance_id.to_be_bytes()));
    encoded.extend_from_slice(&left_pad32(&height.to_be_bytes()));
    encoded.extend_from_slice(payload_hash);
    keccak(&encoded)
}

pub fn typed_data_digest(
    chain_instance_id: u64,
    height: u64,
    payload_hash_value: &B256,
    chain_id: u64,
    verifying_contract: &str,
) -> Result<B256> {
    let domain = domain_separator(chain_id, verifying_contract)?;
    let sh = struct_hash(chain_instance_id, height, payload_hash_value);
    let mut encoded = Vec::with_capacity(66);
    encoded.extend_from_slice(b"\x19\x01");
    encoded.extend_from_slice(&domain);
    encoded.extend_from_slice(&sh);
    Ok(keccak(&encoded))
}

pub fn typed_data_json(
    chain_instance_id: u64,
    height: u64,
    payload_hash_value: &B256,
    chain_id: u64,
    verifying_contract: &str,
) -> Value {
    json!({
        "types": {
            "EIP712Domain": [
                {"name": "name", "type": "string"},
                {"name": "version", "type": "string"},
                {"name": "chainId", "type": "uint256"},
                {"name": "verifyingContract", "type": "address"}
            ],
            "MaterializeAttestationV1": [
                {"name": "chainInstanceId", "type": "uint64"},
                {"name": "height", "type": "uint64"},
                {"name": "payloadHash", "type": "bytes32"}
            ]
        },
        "primaryType": "MaterializeAttestationV1",
        "domain": {
            "name": NAME,
            "version": VERSION,
            "chainId": chain_id,
            "verifyingContract": verifying_contract
        },
        "message": {
            "chainInstanceId": chain_instance_id,
            "height": height,
            "payloadHash": encode_hex_prefixed(payload_hash_value)
        }
    })
}

pub fn keccak(data: &[u8]) -> B256 {
    Keccak256::digest(data).into()
}

fn left_pad32(bytes: &[u8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    out[32 - bytes.len()..].copy_from_slice(bytes);
    out
}
