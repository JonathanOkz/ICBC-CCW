use crate::hexutil::{u64_be, B256};
use anyhow::{bail, Result};
use sha3::{Digest, Keccak256};

#[derive(Debug, Clone)]
pub struct LocalInputs {
    pub chain_instance_id: u64,
    pub genesis_root: B256,
    pub height: u64,
    pub seed_run: B256,
    pub params_workload_hash: B256,
}

#[derive(Debug, Clone)]
pub struct LocalExecution {
    pub omega_bytes: Vec<u8>,
    pub omega_hash: B256,
    pub prg: Vec<B256>,
    pub step_msgs: Vec<B256>,
    pub roots: Vec<B256>,
}

pub fn prg(seed_run: &B256, step: u64) -> B256 {
    let mut hasher = Keccak256::new();
    hasher.update([0x01]);
    hasher.update(seed_run);
    hasher.update(u64_be(step));
    hasher.finalize().into()
}

pub fn step_msg(
    chain_instance_id: u64,
    step: u64,
    prg_value: &B256,
    params_workload_hash: &B256,
) -> B256 {
    let mut hasher = Keccak256::new();
    hasher.update([0x02]);
    hasher.update(u64_be(chain_instance_id));
    hasher.update(u64_be(step));
    hasher.update(prg_value);
    hasher.update(params_workload_hash);
    hasher.finalize().into()
}

pub fn root_transition(previous_root: &B256, step_msg_value: &B256) -> B256 {
    let mut hasher = Keccak256::new();
    hasher.update([0x03]);
    hasher.update(previous_root);
    hasher.update(step_msg_value);
    hasher.finalize().into()
}

pub fn omega_bytes(
    chain_instance_id: u64,
    height: u64,
    seed_run: &B256,
    params_workload_hash: &B256,
) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(81);
    bytes.push(0x04);
    bytes.extend_from_slice(&u64_be(chain_instance_id));
    bytes.extend_from_slice(&u64_be(height));
    bytes.extend_from_slice(seed_run);
    bytes.extend_from_slice(params_workload_hash);
    bytes
}

pub fn execute(inputs: &LocalInputs) -> LocalExecution {
    let mut prg_values = Vec::with_capacity(inputs.height as usize);
    let mut step_msgs = Vec::with_capacity(inputs.height as usize);
    let mut roots = Vec::with_capacity(inputs.height as usize + 1);
    roots.push(inputs.genesis_root);

    for step in 1..=inputs.height {
        let prg_value = prg(&inputs.seed_run, step);
        let step_msg_value = step_msg(
            inputs.chain_instance_id,
            step,
            &prg_value,
            &inputs.params_workload_hash,
        );
        let next_root = root_transition(
            roots.last().expect("genesis root must exist"),
            &step_msg_value,
        );
        prg_values.push(prg_value);
        step_msgs.push(step_msg_value);
        roots.push(next_root);
    }

    let omega_bytes_value = omega_bytes(
        inputs.chain_instance_id,
        inputs.height,
        &inputs.seed_run,
        &inputs.params_workload_hash,
    );
    let omega_hash = Keccak256::digest(&omega_bytes_value).into();

    LocalExecution {
        omega_bytes: omega_bytes_value,
        omega_hash,
        prg: prg_values,
        step_msgs,
        roots,
    }
}

pub fn verify(
    inputs: &LocalInputs,
    candidate_roots: &[B256],
    candidate_omega_bytes: &[u8],
) -> Result<()> {
    if candidate_roots.len() != inputs.height as usize + 1 {
        bail!(
            "expected {} roots, got {}",
            inputs.height as usize + 1,
            candidate_roots.len()
        );
    }
    if candidate_roots[0] != inputs.genesis_root {
        bail!("genesis root mismatch");
    }

    let expected_omega = omega_bytes(
        inputs.chain_instance_id,
        inputs.height,
        &inputs.seed_run,
        &inputs.params_workload_hash,
    );
    if expected_omega != candidate_omega_bytes {
        bail!("omega bytes mismatch");
    }

    let replay = execute(inputs);
    if replay.roots != candidate_roots {
        bail!("root history mismatch");
    }
    Ok(())
}
