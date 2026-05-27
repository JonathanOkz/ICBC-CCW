use anyhow::{anyhow, bail, Context, Result};
use paper2_core::hexutil::decode_hex;
use std::collections::HashMap;

pub(crate) fn parse_key_value_output(output: &str) -> HashMap<String, String> {
    let mut values = HashMap::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        if let Some(key) = parts.next() {
            let value = parts.collect::<Vec<_>>().join(" ");
            if !value.is_empty() {
                values.insert(key.to_owned(), value);
            }
        }
    }
    values
}

pub(crate) fn parse_u64_maybe_hex(value: &str) -> Result<u64> {
    let normalized = value
        .split_whitespace()
        .next()
        .ok_or_else(|| anyhow!("cannot parse empty numeric value"))?;
    if let Some(hex) = normalized.strip_prefix("0x") {
        return u64::from_str_radix(hex, 16)
            .with_context(|| format!("invalid hex integer {value}"));
    }
    normalized
        .parse::<u64>()
        .with_context(|| format!("invalid integer {value}"))
}

pub(crate) fn decode_abi_bytes_output(value: &str) -> Result<Vec<u8>> {
    let bytes = decode_hex(value)?;
    if bytes.len() < 64 {
        bail!("ABI bytes output too short: {}", bytes.len());
    }

    let offset = parse_abi_word_as_usize(&bytes[0..32])?;
    if offset + 32 > bytes.len() {
        bail!("ABI bytes output has invalid offset {offset}");
    }

    let length = parse_abi_word_as_usize(&bytes[offset..offset + 32])?;
    let start = offset + 32;
    let end = start + length;
    if end > bytes.len() {
        bail!(
            "ABI bytes output length {length} exceeds payload size {}",
            bytes.len()
        );
    }

    Ok(bytes[start..end].to_vec())
}

pub(crate) fn decode_abi_bool_output(value: &str) -> Result<bool> {
    let bytes = decode_hex(value)?;
    if bytes.len() != 32 {
        bail!("ABI bool output must be 32 bytes, got {}", bytes.len());
    }
    if bytes[..31].iter().any(|byte| *byte != 0) {
        bail!("ABI bool output has non-zero high bytes");
    }
    match bytes[31] {
        0 => Ok(false),
        1 => Ok(true),
        other => bail!("invalid ABI bool value {other}"),
    }
}

fn parse_abi_word_as_usize(word: &[u8]) -> Result<usize> {
    if word.len() != 32 {
        bail!("ABI word must be 32 bytes, got {}", word.len());
    }
    if word[..24].iter().any(|byte| *byte != 0) {
        bail!("ABI word does not fit in usize");
    }
    let mut low = [0u8; 8];
    low.copy_from_slice(&word[24..32]);
    Ok(u64::from_be_bytes(low) as usize)
}
