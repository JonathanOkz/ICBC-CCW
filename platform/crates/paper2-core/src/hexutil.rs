use anyhow::{anyhow, bail, Context, Result};

pub type B256 = [u8; 32];

pub fn strip_0x(value: &str) -> &str {
    value.strip_prefix("0x").unwrap_or(value)
}

pub fn decode_hex(value: &str) -> Result<Vec<u8>> {
    hex::decode(strip_0x(value)).with_context(|| format!("invalid hex: {value}"))
}

pub fn decode_b256(value: &str) -> Result<B256> {
    let bytes = decode_hex(value)?;
    if bytes.len() != 32 {
        bail!("expected 32 bytes, got {}", bytes.len());
    }
    let mut out = [0u8; 32];
    out.copy_from_slice(&bytes);
    Ok(out)
}

pub fn encode_hex_prefixed(bytes: &[u8]) -> String {
    format!("0x{}", hex::encode(bytes))
}

pub fn encode_b256(value: &B256) -> String {
    encode_hex_prefixed(value)
}

pub fn u64_be(value: u64) -> [u8; 8] {
    value.to_be_bytes()
}

pub fn u32_be(value: u32) -> [u8; 4] {
    value.to_be_bytes()
}

pub fn parse_u64_string_map_key(value: &str) -> Result<u64> {
    value
        .parse::<u64>()
        .map_err(|error| anyhow!("invalid u64 map key {value}: {error}"))
}
