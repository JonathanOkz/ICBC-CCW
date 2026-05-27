use paper2_core::artifact_v2::ToolchainHost;

use crate::layout::WorkspaceLayout;
use crate::shell::{run_command_capture, run_shell_capture};

pub(crate) fn host_descriptor() -> ToolchainHost {
    let layout = WorkspaceLayout::discover();
    let os = run_command_capture(&layout.repo_root, "uname", &["-s"])
        .unwrap_or_else(|_| "unknown".to_owned())
        .trim()
        .to_owned();
    let arch = run_command_capture(&layout.repo_root, "uname", &["-m"])
        .unwrap_or_else(|_| "unknown".to_owned())
        .trim()
        .to_owned();

    let cpu = if cfg!(target_os = "macos") {
        run_command_capture(
            &layout.repo_root,
            "sysctl",
            &["-n", "machdep.cpu.brand_string"],
        )
        .unwrap_or_else(|_| "unknown".to_owned())
    } else {
        run_shell_capture(
            &layout.repo_root,
            "grep -m1 'model name' /proc/cpuinfo | cut -d: -f2 | xargs",
        )
        .unwrap_or_else(|_| "unknown".to_owned())
    };

    ToolchainHost {
        os,
        arch,
        cpu: cpu.trim().to_owned(),
    }
}
