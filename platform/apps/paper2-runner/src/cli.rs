use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "paper2-runner")]
#[command(about = "End-to-end runner for the ICBC-CCW checkpoint prototype")]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Commands,
}

#[derive(Subcommand)]
pub(crate) enum Commands {
    Setup,
    SingleRun {
        #[arg(long)]
        height: u64,
        #[arg(long)]
        seed: String,
        #[arg(long)]
        run_id: Option<String>,
    },
    Experiment {
        #[arg(long, default_value_t = false)]
        all: bool,
    },
    Report,
}
