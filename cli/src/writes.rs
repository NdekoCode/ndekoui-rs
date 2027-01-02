use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

struct Written {
    path: PathBuf,
    before: Option<Vec<u8>>,
}

/// What a command wrote so far, to put the project back when a later file fails.
#[derive(Default)]
pub struct Writes {
    files: Vec<Written>,
    folders: Vec<PathBuf>,
}

/// Runs all the writes of a command. When one fails, the earlier ones are undone.
pub fn all_or_nothing(
    write_all: impl FnOnce(&mut Writes) -> Result<(), String>,
) -> Result<(), String> {
    let mut writes = Writes::default();
    let result = write_all(&mut writes);
    let Err(problem) = result else {
        return Ok(());
    };
    let left = writes.undo();
    if left.is_empty() {
        return Err(format!("{problem}. The project is as it was before."));
    }
    let places = left.join(", ");
    Err(format!(
        "{problem}. These could not be put back as they were: {places}"
    ))
}

impl Writes {
    /// `shown` is the name of the file in the messages.
    pub fn write(
        &mut self,
        path: &Path,
        shown: &str,
        content: impl AsRef<[u8]>,
    ) -> Result<(), String> {
        let before = content_of(path).map_err(|error| format!("Cannot read {shown}: {error}"))?;
        if let Some(folder) = path.parent() {
            let missing = missing_folders(folder);
            self.folders.extend(missing);
            fs::create_dir_all(folder)
                .map_err(|error| format!("Cannot create the folder of {shown}: {error}"))?;
        }
        let written = Written {
            path: path.to_path_buf(),
            before,
        };
        let result = fs::write(path, content);
        if let Err(error) = result {
            self.keep_if_changed(written);
            return Err(format!("Cannot write {shown}: {error}"));
        }
        self.files.push(written);
        Ok(())
    }

    /// A write that fails on a full disk can leave half a file. One that is refused changes nothing.
    fn keep_if_changed(&mut self, written: Written) {
        let now = content_of(&written.path);
        let is_untouched = now.is_ok_and(|content| content == written.before);
        if !is_untouched {
            self.files.push(written);
        }
    }

    /// The last write goes first, since a file can be written twice.
    fn undo(self) -> Vec<String> {
        let mut left = Vec::new();
        for file in self.files.into_iter().rev() {
            let result = match file.before {
                Some(content) => fs::write(&file.path, content),
                None => fs::remove_file(&file.path),
            };
            if result.is_err() {
                let shown = file.path.display();
                left.push(shown.to_string());
            }
        }
        for folder in self.folders.iter().rev() {
            // A folder that is not empty holds something the command did not write: it stays.
            let _ = fs::remove_dir(folder);
        }
        left
    }
}

fn content_of(path: &Path) -> Result<Option<Vec<u8>>, std::io::Error> {
    match fs::read(path) {
        Ok(content) => Ok(Some(content)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// The folders that do not exist yet, the outer one first.
fn missing_folders(folder: &Path) -> Vec<PathBuf> {
    let mut missing = Vec::new();
    for ancestor in folder.ancestors() {
        let is_there = ancestor.exists();
        if is_there {
            break;
        }
        missing.push(ancestor.to_path_buf());
    }
    missing.reverse();
    missing
}
