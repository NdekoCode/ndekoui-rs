//! The plan of an `add`: where each file of each item goes in the project, and
//! what happens to a file that is already there. Every file passes its checks
//! before anything is written.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::registry::{Item, ItemFile};

/// What `add` does with one file.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// The project has no file there yet.
    Create,
    /// The project's file already holds the registry's content.
    Same,
    /// The project's file differs, and `--overwrite` replaces it.
    Replace,
    /// The project's file differs, and stays: it may hold the user's changes.
    Keep,
}

impl Action {
    pub fn label(self) -> &'static str {
        match self {
            Action::Create => "create",
            Action::Same => "same",
            Action::Replace => "replace",
            Action::Keep => "keep",
        }
    }

    pub fn writes(self) -> bool {
        matches!(self, Action::Create | Action::Replace)
    }
}

pub struct Step {
    pub item: String,
    pub target: String,
    pub path: PathBuf,
    pub content: String,
    pub action: Action,
}

/// One step per file, in the order of the items. `root` is the project folder
/// with its links resolved.
pub fn plan(root: &Path, items: Vec<Item>, overwrite: bool) -> Result<Vec<Step>, String> {
    let mut steps = Vec::new();
    let mut planned: BTreeMap<String, (String, String)> = BTreeMap::new();
    for item in items {
        for file in item.files {
            check_target(&item.name, &file.target)?;
            check_sha256(&item.name, &file)?;
            if let Some((owner, sha256)) = planned.get(&file.target) {
                let is_same_file = *sha256 == file.sha256;
                if is_same_file {
                    continue;
                }
                return Err(format!(
                    "`{owner}` and `{}` both write `{}`, with different content",
                    item.name, file.target
                ));
            }
            let owner = (item.name.clone(), file.sha256.clone());
            planned.insert(file.target.clone(), owner);

            check_inside(root, &file.target)?;
            let path = root.join(&file.target);
            let action = action_for(&path, &file, overwrite)?;
            let step = Step {
                item: item.name.clone(),
                target: file.target,
                path,
                content: file.content,
                action,
            };
            steps.push(step);
        }
    }
    Ok(steps)
}

/// Writes the files that the plan creates or replaces.
pub fn apply(steps: &[Step]) -> Result<(), String> {
    for step in steps {
        if !step.action.writes() {
            continue;
        }
        if let Some(folder) = step.path.parent() {
            fs::create_dir_all(folder)
                .map_err(|error| format!("Cannot create the folder of {}: {error}", step.target))?;
        }
        fs::write(&step.path, &step.content)
            .map_err(|error| format!("Cannot write {}: {error}", step.target))?;
    }
    Ok(())
}

/// Why a target cannot be written.
#[derive(Clone, Copy)]
pub enum TargetProblem {
    /// It starts from a root, or has a `..` or a `.` in it.
    NotInside,
    /// One of its names starts with a dot, as `.git` does.
    Hidden,
    /// It names nothing.
    Empty,
}

/// A target is a relative path of plain names, none of them hidden, so that
/// nothing is written outside the project or into a folder such as `.git`.
pub fn target_problem(target: &str) -> Option<TargetProblem> {
    let mut has_names = false;
    for component in Path::new(target).components() {
        let Component::Normal(name) = component else {
            return Some(TargetProblem::NotInside);
        };
        let is_hidden = name.as_encoded_bytes().starts_with(b".");
        if is_hidden {
            return Some(TargetProblem::Hidden);
        }
        has_names = true;
    }
    if !has_names {
        return Some(TargetProblem::Empty);
    }
    None
}

fn check_target(item: &str, target: &str) -> Result<(), String> {
    let Some(problem) = target_problem(target) else {
        return Ok(());
    };
    let message = match problem {
        TargetProblem::NotInside => {
            format!("`{item}` would write `{target}`, which is not a path inside the project")
        }
        TargetProblem::Hidden => {
            format!("`{item}` would write `{target}`, in a hidden file or folder")
        }
        TargetProblem::Empty => format!("`{item}` has a file without a target"),
    };
    Err(message)
}

/// The registry gives each file's SHA-256: content that does not match it was
/// damaged or changed on the way.
fn check_sha256(item: &str, file: &ItemFile) -> Result<(), String> {
    let actual = sha256_hex(file.content.as_bytes());
    let is_intact = actual == file.sha256;
    if is_intact {
        return Ok(());
    }
    Err(format!(
        "The content of `{}` in `{item}` does not match the SHA-256 the registry gives for it",
        file.target
    ))
}

/// Each part of the target that already exists and is a link must lead to a
/// place inside the project: a folder linked to another place would take the
/// file out of it. `root` has no link left in it.
pub fn check_inside(root: &Path, target: &str) -> Result<(), String> {
    let mut walked = root.to_path_buf();
    let mut part = PathBuf::new();
    for component in Path::new(target).components() {
        walked.push(component);
        part.push(component);
        let Ok(metadata) = fs::symlink_metadata(&walked) else {
            return Ok(());
        };
        let is_link = metadata.file_type().is_symlink();
        if !is_link {
            continue;
        }
        let shown = part.display();
        let Ok(resolved) = fs::canonicalize(&walked) else {
            return Err(format!(
                "`{target}` cannot be written: `{shown}` is a link to a place that does not exist"
            ));
        };
        let is_inside = resolved.starts_with(root);
        if !is_inside {
            return Err(format!(
                "`{target}` would leave the project: `{shown}` is a link to {}",
                resolved.display()
            ));
        }
    }
    Ok(())
}

fn action_for(path: &Path, file: &ItemFile, overwrite: bool) -> Result<Action, String> {
    let current = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Action::Create),
        Err(error) => return Err(format!("Cannot read {}: {error}", file.target)),
    };
    let is_same = current == file.content.as_bytes();
    if is_same {
        return Ok(Action::Same);
    }
    if overwrite {
        return Ok(Action::Replace);
    }
    Ok(Action::Keep)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut pairs = Vec::new();
    for byte in digest.iter() {
        let pair = format!("{byte:02x}");
        pairs.push(pair);
    }
    pairs.concat()
}
