use crate::hexutil::{u64_be, B256};
use anyhow::{anyhow, bail, Result};

pub const PAYLOAD_V1_LEN: usize = 168;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayloadV1 {
    pub schema_version: u64,
    pub chain_instance_id: u64,
    pub height: u64,
    pub prev_root: B256,
    pub next_root: B256,
    pub artifact_digest: B256,
    pub vk_hash: B256,
    pub segment_count: u64,
    pub circuit_id: u64,
}

impl PayloadV1 {
    pub fn encode(&self) -> [u8; PAYLOAD_V1_LEN] {
        let mut bytes = [0u8; PAYLOAD_V1_LEN];
        let mut offset = 0usize;
        for chunk in [
            u64_be(self.schema_version).to_vec(),
            u64_be(self.chain_instance_id).to_vec(),
            u64_be(self.height).to_vec(),
            self.prev_root.to_vec(),
            self.next_root.to_vec(),
            self.artifact_digest.to_vec(),
            self.vk_hash.to_vec(),
            u64_be(self.segment_count).to_vec(),
            u64_be(self.circuit_id).to_vec(),
        ] {
            let end = offset + chunk.len();
            bytes[offset..end].copy_from_slice(&chunk);
            offset = end;
        }
        bytes
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != PAYLOAD_V1_LEN {
            bail!("invalid payload length: {}", bytes.len());
        }
        let schema_version = read_u64(bytes, 0)?;
        if schema_version != 1 {
            bail!("invalid payload schema version: {schema_version}");
        }

        Ok(Self {
            schema_version,
            chain_instance_id: read_u64(bytes, 8)?,
            height: read_u64(bytes, 16)?,
            prev_root: read_b256(bytes, 24)?,
            next_root: read_b256(bytes, 56)?,
            artifact_digest: read_b256(bytes, 88)?,
            vk_hash: read_b256(bytes, 120)?,
            segment_count: read_u64(bytes, 152)?,
            circuit_id: read_u64(bytes, 160)?,
        })
    }

    pub fn decode_claim(bytes: &[u8]) -> Result<(u64, u64, B256, B256)> {
        let payload = Self::decode(bytes)?;
        Ok((
            payload.chain_instance_id,
            payload.height,
            payload.prev_root,
            payload.next_root,
        ))
    }
}

fn read_u64(bytes: &[u8], offset: usize) -> Result<u64> {
    let slice = bytes
        .get(offset..offset + 8)
        .ok_or_else(|| anyhow!("u64 out of bounds at offset {offset}"))?;
    Ok(u64::from_be_bytes(slice.try_into()?))
}

fn read_b256(bytes: &[u8], offset: usize) -> Result<B256> {
    let slice = bytes
        .get(offset..offset + 32)
        .ok_or_else(|| anyhow!("b256 out of bounds at offset {offset}"))?;
    let mut out = [0u8; 32];
    out.copy_from_slice(slice);
    Ok(out)
}
