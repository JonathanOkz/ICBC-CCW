use anyhow::{bail, Context, Result};
use paper2_core::hexutil::{encode_b256, B256};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::config::{
    CHAIN_ID, CHAIN_INSTANCE_ID, CIRCUIT_ID, DEPLOYER_PRIVATE_KEY, GENESIS_ROOT_HEX,
};
use crate::layout::WorkspaceLayout;
use crate::shell::run_command_capture;

#[derive(Debug)]
pub(crate) struct Deployment {
    pub(crate) anchor: String,
    pub(crate) consumer: String,
}

pub(crate) struct AnvilHandle {
    child: Child,
    pub(crate) rpc_url: String,
}

impl Drop for AnvilHandle {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub(crate) fn start_anvil() -> Result<AnvilHandle> {
    let port = free_port()?;
    let rpc_url = format!("http://127.0.0.1:{port}");
    let child = Command::new("anvil")
        .arg("--silent")
        .arg("--chain-id")
        .arg(CHAIN_ID.to_string())
        .arg("--port")
        .arg(port.to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("failed to start anvil")?;

    let handle = AnvilHandle { child, rpc_url };
    wait_for_anvil(&handle.rpc_url)?;
    Ok(handle)
}

pub(crate) fn deploy_contracts(
    evm_root: &Path,
    rpc_url: &str,
    verifier_address: &str,
    vk_hash: &B256,
) -> Result<Deployment> {
    let anchor_output = run_command_capture(
        evm_root,
        "forge",
        &[
            "create",
            "src/Anchor.sol:Anchor",
            "--broadcast",
            "--rpc-url",
            rpc_url,
            "--private-key",
            DEPLOYER_PRIVATE_KEY,
            "--constructor-args",
            verifier_address,
            &CHAIN_INSTANCE_ID.to_string(),
            &encode_b256(vk_hash),
            &CIRCUIT_ID.to_string(),
            GENESIS_ROOT_HEX,
        ],
    )?;
    let anchor = parse_deployed_address(&anchor_output)?;

    let consumer_output = run_command_capture(
        evm_root,
        "forge",
        &[
            "create",
            "src/CheckpointConsumer.sol:CheckpointConsumer",
            "--broadcast",
            "--rpc-url",
            rpc_url,
            "--private-key",
            DEPLOYER_PRIVATE_KEY,
            "--constructor-args",
            &anchor,
        ],
    )?;
    let consumer = parse_deployed_address(&consumer_output)?;

    Ok(Deployment { anchor, consumer })
}

pub(crate) fn ensure_foundry_build(layout: &WorkspaceLayout) -> Result<()> {
    run_command_capture(&layout.evm_root, "forge", &["build"])?;
    Ok(())
}

fn parse_deployed_address(output: &str) -> Result<String> {
    for line in output.lines() {
        if let Some(rest) = line.strip_prefix("Deployed to: ") {
            return Ok(rest.trim().to_owned());
        }
    }
    bail!("could not parse deployed address from forge output: {output}");
}

fn free_port() -> Result<u16> {
    let listener = TcpListener::bind("127.0.0.1:0").context("failed to bind random local port")?;
    let port = listener.local_addr()?.port();
    drop(listener);
    Ok(port)
}

fn wait_for_anvil(rpc_url: &str) -> Result<()> {
    let layout = WorkspaceLayout::discover();
    let start = Instant::now();
    loop {
        let result = Command::new("cast")
            .arg("block-number")
            .arg("--rpc-url")
            .arg(rpc_url)
            .current_dir(&layout.repo_root)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if let Ok(status) = result {
            if status.success() {
                return Ok(());
            }
        }
        if start.elapsed() > Duration::from_secs(10) {
            bail!("timed out waiting for anvil at {rpc_url}");
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}
