use std::cell::RefCell;
use std::collections::HashMap;

use serde_json::Value;

use super::frameworks::Framework;
use crate::docs::motion_item_name_of;
use crate::registry::{gpui_item_named, has_gpui_page};

thread_local! {
    // NOTE: A code read once is shown at once when its tab or its item comes back.
    static READ_FILES: RefCell<HashMap<String, Vec<CodeFile>>> = RefCell::default();
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeSource {
    Item(&'static str),
    Docs(&'static str),
}

#[derive(Clone, PartialEq, Eq)]
pub struct CodeFile {
    pub label: String,
    pub source: String,
}

fn motion_item_in(file: &str) -> Option<String> {
    let name = file.strip_prefix("core/")?;
    let name = name.strip_suffix(".rs")?;
    let slug = name.replace('_', "-");
    Some(motion_item_name_of(&slug))
}

fn example_in(file: &str) -> Option<String> {
    let path = file.strip_prefix("docs/")?;
    let (_, name) = path.rsplit_once('/')?;
    let name = name.strip_suffix(".rs")?;
    Some(name.replace('_', "-"))
}

impl CodeSource {
    // NOTE: The site keeps the GPUI examples, and the registry the GPUI items.
    pub fn written_for(self, framework: Framework) -> Option<Self> {
        if framework != Framework::Gpui {
            return Some(self);
        }
        if let Self::Docs(file) = self {
            let example = example_in(file);
            let is_example = example.is_some_and(|name| has_gpui_page(&name));
            if is_example {
                return Some(self);
            }
        }
        let item_name = match self {
            Self::Item(name) => name.to_string(),
            Self::Docs(file) => motion_item_in(file)?,
        };
        gpui_item_named(&item_name).map(Self::Item)
    }

    pub fn address(self, framework: Framework) -> String {
        let folder = framework.slug();
        match self {
            Self::Item(name) => format!("/r/rs/{folder}/{name}.json"),
            Self::Docs(file) => format!("/code/{folder}/{file}"),
        }
    }

    pub fn files_read(self, framework: Framework) -> Option<Vec<CodeFile>> {
        let address = self.address(framework);
        READ_FILES.with_borrow(|read| read.get(&address).cloned())
    }

    pub fn files_in(self, framework: Framework, answer: String) -> Option<Vec<CodeFile>> {
        let files = match self {
            Self::Item(_) => item_files_in(&answer),
            Self::Docs(file) => docs_file_in(file, answer),
        };
        let files = files?;
        let address = self.address(framework);
        let kept = files.clone();
        READ_FILES.with_borrow_mut(|read| read.insert(address, kept));
        Some(files)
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
