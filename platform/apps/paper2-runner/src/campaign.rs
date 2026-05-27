use anyhow::{bail, Result};
use paper2_core::attestation_v1::keccak;
use paper2_core::hexutil::B256;

use crate::report::generate_report;
use crate::setup::ensure_setup;
use crate::single_run::run_single_run;

pub(crate) fn run_experiment_campaign() -> Result<()> {
    ensure_setup()?;
    for height in [10u64, 50, 100] {
        for repeat in 0..3u64 {
            let seed = deterministic_run_seed(height, repeat);
            let run_id = format!("h{height:03}_r{:02}", repeat + 1);
            run_single_run(height, seed, &run_id)?;
        }
    }
    generate_report()
}

pub(crate) fn segment_count_for_height(height: u64) -> Result<u64> {
    match height {
        10 => Ok(4),
        50 => Ok(20),
        100 => Ok(40),
        _ => bail!("unsupported height {height}, expected one of 10, 50, 100"),
    }
}

fn deterministic_run_seed(height: u64, repeat: u64) -> B256 {
    keccak(format!("paper2-run-seed-{height}-{repeat}").as_bytes())
}
