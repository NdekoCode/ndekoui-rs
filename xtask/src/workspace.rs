//! Paths and file helpers that every task shares.

use std::fs;
use std::path::{Path, PathBuf};

/// The root of the ndekoui-rs workspace.
pub fn root() -> Result<PathBuf, String> {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = manifest_dir
        .parent()
        .ok_or("The xtask folder has no parent")?;
    Ok(root.to_path_buf())
}

/// ndekoui's folder, beside ndekoui-rs.
pub fn default_ndekoui(root: &Path) -> Result<PathBuf, String> {
    let parent = root.parent().ok_or("The workspace folder has no parent")?;
    Ok(parent.join("ndekoui"))
}

/// Whether the file at `path` already holds exactly `content`.
pub fn is_unchanged(path: &Path, content: &[u8]) -> bool {
    let current = fs::read(path).ok();
    current.as_deref() == Some(content)
}
