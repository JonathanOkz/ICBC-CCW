use anyhow::{bail, Context, Result};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::layout::WorkspaceLayout;

pub(crate) fn git_commit() -> Result<String> {
    let layout = WorkspaceLayout::discover();
    Ok(
        run_command_capture(&layout.repo_root, "git", &["rev-parse", "HEAD"])?
            .trim()
            .to_owned(),
    )
}

pub(crate) fn run_command_capture(root: &Path, program: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(program)
        .args(args)
        .current_dir(root)
        .output()
        .with_context(|| format!("failed to run {program} {}", args.join(" ")))?;
    if !output.status.success() {
        bail!(
            "command failed: {program} {}\nstdout:\n{}\nstderr:\n{}",
            args.join(" "),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

pub(crate) fn run_shell_capture(root: &Path, script: &str) -> Result<String> {
    let output = Command::new("zsh")
        .arg("-lc")
        .arg(script)
        .current_dir(root)
        .output()
        .with_context(|| format!("failed to run shell script: {script}"))?;
    if !output.status.success() {
        bail!(
            "shell script failed: {script}\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

pub(crate) fn write_json_pretty(path: PathBuf, value: &impl Serialize) -> Result<()> {
    fs::write(path, serde_json::to_vec_pretty(value)?)?;
    Ok(())
}
