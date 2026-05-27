use anyhow::{bail, Result};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use crate::layout::WorkspaceLayout;
use crate::model::{MetricStats, Report, ReportRow, RunSummary};
use crate::shell::write_json_pretty;

pub(crate) fn generate_report() -> Result<()> {
    let layout = WorkspaceLayout::discover();
    let runs_dir = layout.runs_root();
    let mut summaries = Vec::new();
    let mut skipped_runs = 0usize;
    if runs_dir.exists() {
        for entry in fs::read_dir(&runs_dir)? {
            let entry = entry?;
            let path = entry.path().join("summary.json");
            if path.exists() {
                let summary: RunSummary = serde_json::from_slice(&fs::read(&path)?)?;
                if is_campaign_run_id(&summary.run_id) {
                    summaries.push(summary);
                } else {
                    skipped_runs += 1;
                }
            }
        }
    }
    if summaries.is_empty() {
        if skipped_runs > 0 {
            bail!(
                "no campaign run summaries found under {}; found {skipped_runs} non-campaign run(s). `report` only aggregates runs named like hNNN_rNN",
                runs_dir.display()
            );
        }
        bail!("no run summaries found under {}", runs_dir.display());
    }
    summaries.sort_by_key(|summary| (summary.height, summary.run_id.clone()));

    let included_runs = summaries.len();
    let rows = build_report_rows(&summaries)?;
    let report = Report { rows };

    fs::create_dir_all(layout.reports_root())?;
    write_json_pretty(layout.reports_root().join("report.json"), &report)?;
    write_report_csv(layout.reports_root().join("report.csv"), &report.rows)?;
    println!(
        "wrote {} report rows from {} campaign run(s) into {}",
        report.rows.len(),
        included_runs,
        layout.reports_root().display()
    );
    if skipped_runs > 0 {
        eprintln!(
            "ignored {skipped_runs} non-campaign run(s) under {}; single-run outputs are excluded from report aggregation",
            runs_dir.display()
        );
    }
    Ok(())
}

fn build_report_rows(summaries: &[RunSummary]) -> Result<Vec<ReportRow>> {
    let mut grouped: HashMap<u64, Vec<&RunSummary>> = HashMap::new();
    for summary in summaries {
        grouped.entry(summary.height).or_default().push(summary);
    }

    let mut heights = grouped.keys().copied().collect::<Vec<_>>();
    heights.sort_unstable();

    let mut rows = Vec::new();
    for height in heights {
        let group = grouped.get(&height).expect("height group must exist");
        if group.len() != 3 {
            bail!(
                "expected exactly 3 campaign runs for height {height}, found {}",
                group.len()
            );
        }
        let segment_count = group[0].segment_count;
        rows.push(ReportRow {
            height,
            segment_count,
            tau_exec_s: stats(group.iter().map(|summary| summary.metrics.tau_exec_s)),
            tau_prove_s: stats(group.iter().map(|summary| summary.metrics.tau_prove_s)),
            tau_ver_off_s: stats(group.iter().map(|summary| summary.metrics.tau_ver_off_s)),
            b_art_total: stats(
                group
                    .iter()
                    .map(|summary| summary.metrics.b_art_total as f64),
            ),
            b_art_proofs: stats(
                group
                    .iter()
                    .map(|summary| summary.metrics.b_art_proofs as f64),
            ),
            b_post: stats(group.iter().map(|summary| summary.metrics.b_post as f64)),
            b_att: stats(group.iter().map(|summary| summary.metrics.b_att as f64)),
            b_calldata: stats(
                group
                    .iter()
                    .map(|summary| summary.metrics.b_calldata as f64),
            ),
            c_pub: stats(group.iter().map(|summary| summary.metrics.c_pub as f64)),
        });
    }
    Ok(rows)
}

fn is_campaign_run_id(run_id: &str) -> bool {
    let bytes = run_id.as_bytes();
    bytes.len() == 8
        && bytes[0] == b'h'
        && bytes[1..4].iter().all(|byte| byte.is_ascii_digit())
        && bytes[4] == b'_'
        && bytes[5] == b'r'
        && bytes[6..8].iter().all(|byte| byte.is_ascii_digit())
}

fn write_report_csv(path: PathBuf, rows: &[ReportRow]) -> Result<()> {
    let mut writer = csv::Writer::from_path(path)?;
    writer.write_record([
        "height",
        "segmentCount",
        "tauExecMedian",
        "tauExecMin",
        "tauExecMax",
        "tauProveMedian",
        "tauVerOffMedian",
        "bArtTotalMedian",
        "bArtProofsMedian",
        "bPostMedian",
        "bAttMedian",
        "bCalldataMedian",
        "cPubMedian",
    ])?;
    for row in rows {
        writer.write_record([
            row.height.to_string(),
            row.segment_count.to_string(),
            format!("{:.6}", row.tau_exec_s.median),
            format!("{:.6}", row.tau_exec_s.min),
            format!("{:.6}", row.tau_exec_s.max),
            format!("{:.6}", row.tau_prove_s.median),
            format!("{:.6}", row.tau_ver_off_s.median),
            format!("{:.2}", row.b_art_total.median),
            format!("{:.2}", row.b_art_proofs.median),
            format!("{:.2}", row.b_post.median),
            format!("{:.2}", row.b_att.median),
            format!("{:.2}", row.b_calldata.median),
            format!("{:.2}", row.c_pub.median),
        ])?;
    }
    writer.flush()?;
    Ok(())
}

fn stats<I>(values: I) -> MetricStats
where
    I: IntoIterator<Item = f64>,
{
    let mut values = values.into_iter().collect::<Vec<_>>();
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let len = values.len();
    let median = if len % 2 == 0 {
        (values[len / 2 - 1] + values[len / 2]) / 2.0
    } else {
        values[len / 2]
    };

    MetricStats {
        median,
        min: *values.first().unwrap_or(&0.0),
        max: *values.last().unwrap_or(&0.0),
    }
}
