use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::registry::{Item, ItemFile};
use crate::writes::Writes;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Create,
    Same,
    Replace,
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

pub fn apply(steps: &[Step], writes: &mut Writes) -> Result<(), String> {
    for step in steps {
        if !step.action.writes() {
            continue;
        }
        writes.write(&step.path, &step.target, &step.content)?;
    }
    Ok(())
}

#[derive(Clone, Copy)]
pub enum TargetProblem {
    NotInside,
    Hidden,
    Empty,
}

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

pub fn check_target(item: &str, target: &str) -> Result<(), String> {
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

pub fn check_sha256(item: &str, file: &ItemFile) -> Result<(), String> {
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

/// The text of a project's file, with the line ends of the registry. None when there is no file.
pub fn read_text(path: &Path, shown: &str) -> Result<Option<String>, String> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("Cannot read {shown}: {error}")),
    };
    let text = String::from_utf8_lossy(&bytes);
    Ok(Some(plain_ends(&text)))
}

/// Git on Windows may give a file other line ends.
pub fn plain_ends(text: &str) -> String {
    text.replace("\r\n", "\n")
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

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut pairs = Vec::new();
    for byte in digest.iter() {
        let pair = format!("{byte:02x}");
        pairs.push(pair);
    }
    pairs.concat()
}
