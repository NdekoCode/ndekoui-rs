//! Where the site finds the Rust code it shows, in either framework, and how
//! it reads the answer. `cargo xtask build-site` puts the files at these
//! addresses. Both galleries read this file.

use serde_json::Value;

use super::frameworks::Framework;

/// What a code panel shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeSource {
    /// The files of the registry item of this name, such as `button-01`.
    Item(&'static str),
    /// One file of the documentation, such as `core/accordion.rs`.
    Docs(&'static str),
}

/// One Rust file of an item.
#[derive(Clone, PartialEq, Eq)]
pub struct CodeFile {
    /// Where a project gets it, such as `src/components/ui/button.rs`.
    pub label: String,
    /// What it holds.
    pub source: String,
}

impl CodeSource {
    /// The address of the code, on the site itself.
    pub fn address(self, framework: Framework) -> String {
        let folder = framework.slug();
        match self {
            Self::Item(name) => format!("/r/rs/{folder}/{name}.json"),
            Self::Docs(file) => format!("/code/{folder}/{file}"),
        }
    }

    /// The Rust files in the answer of that address, or `None` when the
    /// answer is something else.
    pub fn files_in(self, answer: String) -> Option<Vec<CodeFile>> {
        match self {
            Self::Item(_) => item_files_in(&answer),
            Self::Docs(file) => docs_file_in(file, answer),
        }
    }
}

fn code_file_of(file: &Value) -> Option<CodeFile> {
    let label = file["target"].as_str()?;
    let source = file["content"].as_str()?;
    let is_rust = label.ends_with(".rs");
    is_rust.then(|| CodeFile {
        label: label.to_string(),
        source: source.to_string(),
    })
}

fn item_files_in(answer: &str) -> Option<Vec<CodeFile>> {
    let item: Value = serde_json::from_str(answer).ok()?;
    let files = item["files"].as_array()?;
    let files = files.iter().filter_map(code_file_of);
    Some(files.collect())
}

/// Some hosts answer a missing address with the site's own page, which is
/// not Rust.
fn docs_file_in(file: &str, answer: String) -> Option<Vec<CodeFile>> {
    let is_page = answer.trim_start().starts_with("<!");
    if is_page {
        return None;
    }
    let code_file = CodeFile {
        label: file.to_string(),
        source: answer,
    };
    Some(vec![code_file])
}
