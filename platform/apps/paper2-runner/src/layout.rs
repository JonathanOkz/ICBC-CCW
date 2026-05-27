use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub(crate) struct WorkspaceLayout {
    pub(crate) repo_root: PathBuf,
    pub(crate) lab_root: PathBuf,
    pub(crate) evm_root: PathBuf,
}

impl WorkspaceLayout {
    pub(crate) fn discover() -> Self {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let platform_root = manifest_dir
            .ancestors()
            .nth(2)
            .expect("platform root should be two levels above runner crate")
            .to_path_buf();
        let repo_root = platform_root
            .parent()
            .expect("repo root should contain platform/")
            .to_path_buf();

        Self {
            repo_root: repo_root.clone(),
            lab_root: repo_root.join("lab"),
            evm_root: platform_root.join("evm"),
        }
    }

    pub(crate) fn setup_root(&self) -> PathBuf {
        self.lab_root.join("setup/generated")
    }

    pub(crate) fn runs_root(&self) -> PathBuf {
        self.lab_root.join("runs")
    }

    pub(crate) fn reports_root(&self) -> PathBuf {
        self.lab_root.join("reports")
    }

    #[cfg(test)]
    pub(crate) fn specs_root(&self) -> PathBuf {
        self.repo_root.join("platform/docs/specs")
    }
}
