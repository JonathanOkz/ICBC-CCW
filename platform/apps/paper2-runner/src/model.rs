use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SetupMetadata {
    pub(crate) setup_seed: String,
    pub(crate) vk_hash: String,
    pub(crate) proof_encoding_id: String,
    pub(crate) circuit_id: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RunMetrics {
    pub(crate) tau_exec_s: f64,
    pub(crate) tau_prove_s: f64,
    pub(crate) tau_ver_off_s: f64,
    pub(crate) b_art_total: u64,
    pub(crate) b_art_proofs: u64,
    pub(crate) b_post: u64,
    pub(crate) b_att: u64,
    pub(crate) b_calldata: u64,
    pub(crate) c_pub: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RunSummary {
    pub(crate) run_id: String,
    pub(crate) height: u64,
    pub(crate) segment_count: u64,
    pub(crate) seed_run: String,
    pub(crate) artifact_digest: String,
    pub(crate) vk_hash: String,
    pub(crate) verifier_address: String,
    pub(crate) anchor_address: String,
    pub(crate) consumer_address: String,
    pub(crate) payload_hash: String,
    pub(crate) metrics: RunMetrics,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MetricStats {
    pub(crate) median: f64,
    pub(crate) min: f64,
    pub(crate) max: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReportRow {
    pub(crate) height: u64,
    pub(crate) segment_count: u64,
    pub(crate) tau_exec_s: MetricStats,
    pub(crate) tau_prove_s: MetricStats,
    pub(crate) tau_ver_off_s: MetricStats,
    pub(crate) b_art_total: MetricStats,
    pub(crate) b_art_proofs: MetricStats,
    pub(crate) b_post: MetricStats,
    pub(crate) b_att: MetricStats,
    pub(crate) b_calldata: MetricStats,
    pub(crate) c_pub: MetricStats,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Report {
    pub(crate) rows: Vec<ReportRow>,
}
