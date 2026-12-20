use std::fs;
use std::path::{Path, PathBuf};

pub fn root() -> Result<PathBuf, String> {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root = manifest_dir
        .parent()
        .ok_or("The xtask folder has no parent")?;
    Ok(root.to_path_buf())
}

pub fn default_ndekoui(root: &Path) -> Result<PathBuf, String> {
    let parent = root.parent().ok_or("The workspace folder has no parent")?;
    Ok(parent.join("ndekoui"))
}

pub fn is_unchanged(path: &Path, content: &[u8]) -> bool {
    let current = fs::read(path).ok();
    current.as_deref() == Some(content)
}
