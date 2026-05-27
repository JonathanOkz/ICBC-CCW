mod abi;
mod artifact_check;
mod campaign;
mod cli;
mod config;
mod evm;
mod host;
mod layout;
mod model;
mod report;
mod setup;
mod shell;
mod single_run;

#[cfg(test)]
mod tests;

use anyhow::{bail, Result};
use clap::Parser;
use cli::{Cli, Commands};
use paper2_core::hexutil::decode_b256;

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Setup => setup::run_setup(),
        Commands::SingleRun {
            height,
            seed,
            run_id,
        } => {
            let seed_run = decode_b256(&seed)?;
            let run_id = run_id.unwrap_or_else(|| format!("h{height:03}_manual"));
            let summary = single_run::run_single_run(height, seed_run, &run_id)?;
            println!("{}", serde_json::to_string_pretty(&summary)?);
            Ok(())
        }
        Commands::Experiment { all } => {
            if !all {
                bail!("use `experiment --all` to run the full 3 x 3 campaign");
            }
            campaign::run_experiment_campaign()
        }
        Commands::Report => report::generate_report(),
    }
}
