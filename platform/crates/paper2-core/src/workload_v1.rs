use crate::canonical_json;
use crate::hexutil::{encode_hex_prefixed, B256};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha3::{Digest, Keccak256};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkloadV1 {
    pub schema_version: u64,
    pub workload_spec: String,
    pub workload_id: String,
    pub params: Value,
}

impl WorkloadV1 {
    pub fn new(workload_id: impl Into<String>, params: Value) -> Self {
        Self {
            schema_version: 1,
            workload_spec: "PAPIER2-WORKLOAD-V1".to_owned(),
            workload_id: workload_id.into(),
            params,
        }
    }

    pub fn canonical_value(&self) -> Value {
        json!({
            "schemaVersion": self.schema_version,
            "workloadSpec": self.workload_spec,
            "workloadId": self.workload_id,
            "params": self.params,
        })
    }

    pub fn canonical_bytes(&self) -> Result<Vec<u8>> {
        canonical_json::to_vec(&self.canonical_value())
    }

    pub fn params_workload_hash(&self) -> Result<B256> {
        let bytes = self.canonical_bytes()?;
        Ok(Keccak256::digest(bytes).into())
    }

    pub fn params_workload_hash_hex(&self) -> Result<String> {
        Ok(encode_hex_prefixed(&self.params_workload_hash()?))
    }
}

pub fn workload_for_run(height: u64, segment_count: u64, run_label: &str) -> WorkloadV1 {
    WorkloadV1::new(
        format!("localv1_h{height}_{run_label}"),
        json!({
            "height": height,
            "segmentCount": segment_count,
            "driver": "local_v1"
        }),
    )
}
