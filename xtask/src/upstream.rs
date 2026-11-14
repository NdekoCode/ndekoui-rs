//! Reads ndekoui's files at the commit `parity.json` follows, with `git show`,
//! so ndekoui's working tree is never touched.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

pub struct Upstream {
    repository: PathBuf,
    commit: String,
}

/// The workspace's `parity.json`.
pub fn read_parity(workspace: &Path) -> Result<Value, String> {
    let parity_path = workspace.join("parity.json");
    let shown = parity_path.display();
    let text = fs::read_to_string(&parity_path)
        .map_err(|error| format!("Cannot read {shown}: {error}"))?;
    serde_json::from_str(&text).map_err(|error| format!("{shown} is not valid JSON: {error}"))
}

fn check_repository(repository: &Path) -> Result<(), String> {
    let has_repository = repository.is_dir();
    if has_repository {
        return Ok(());
    }
    let shown = repository.display();
    Err(format!(
        "ndekoui is not at {shown}. Pass its folder with --ndekoui <path>."
    ))
}

impl Upstream {
    pub fn from_parity(workspace: &Path, repository: PathBuf) -> Result<Self, String> {
        check_repository(&repository)?;
        let parity = read_parity(workspace)?;
        let commit = parity["upstream"]["commit"]
            .as_str()
            .ok_or("parity.json has no upstream.commit")?;

        Ok(Self {
            repository,
            commit: commit.to_string(),
        })
    }

    /// ndekoui read at `commit`, for a task that follows another entry of
    /// `parity.json` than `upstream.commit`.
    pub fn at(repository: PathBuf, commit: &str) -> Result<Self, String> {
        check_repository(&repository)?;
        Ok(Self {
            repository,
            commit: commit.to_string(),
        })
    }

    pub fn commit(&self) -> &str {
        &self.commit
    }

    pub fn read(&self, path: &str) -> Result<Vec<u8>, String> {
        let commit = &self.commit;
        let object = format!("{commit}:{path}");
        let mut command = Command::new("git");
        command.arg("-C");
        command.arg(&self.repository);
        command.args(["show", object.as_str()]);
        let output = command
            .output()
            .map_err(|error| format!("Cannot run git: {error}"))?;

        if output.status.success() {
            return Ok(output.stdout);
        }
        let stderr = String::from_utf8_lossy(&output.stderr);
        let reason = stderr.trim();
        let repository = self.repository.display();
        Err(format!(
            "git show {object} failed in {repository}: {reason}\nFetch ndekoui first: git -C {repository} fetch origin main"
        ))
    }
}
