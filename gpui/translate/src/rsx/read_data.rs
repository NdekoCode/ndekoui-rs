//! The `data-*` and `aria-*` names the looks react to.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;

use super::files::rust_files;
use crate::classes;

/// Every text given to a method whose name ends in `data`.
fn names_in(code: &str, names: &mut HashSet<String>) {
    for (start, _) in code.match_indices("data(") {
        let mut rest = code[start + "data(".len()..].trim_start();
        while let Some(text) = rest.strip_prefix('"') {
            let Some((name, after)) = text.split_once('"') else {
                break;
            };
            names.insert(name.to_string());
            rest = after.trim_start_matches(',').trim_start();
        }
    }
}

fn words_with_states(tokens: TokenStream, words: &mut HashSet<String>) {
    for token in tokens {
        match token {
            TokenTree::Group(group) => words_with_states(group.stream(), words),
            TokenTree::Literal(literal) => {
                let text = literal.to_string();
                let states = text.trim_matches('"').split_whitespace();
                let states = states.filter(|word| word.contains(':') && !word.starts_with(':'));
                words.extend(states.map(str::to_string));
            }
            _ => {}
        }
    }
}

/// `[data-row="..."]` in a script: the element it looks for keeps its name.
fn names_searched(tokens: TokenStream, names: &mut HashSet<String>) {
    for token in tokens {
        match token {
            TokenTree::Group(group) => names_searched(group.stream(), names),
            TokenTree::Literal(literal) => {
                let text = literal.to_string();
                for (start, open) in text.match_indices("[data-") {
                    let rest = &text[start + open.len()..];
                    let is_part = |letter: &char| letter.is_alphanumeric() || *letter == '-';
                    let name: String = rest.chars().take_while(is_part).collect();
                    let has_value = rest[name.len()..].starts_with('=');
                    let is_mark = name.starts_with("ndekoui-");
                    match (is_mark, has_value) {
                        (true, _) => {}
                        (false, true) => {
                            names.insert(format!("{name}=*"));
                        }
                        (false, false) => {
                            names.insert(name);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

pub struct ReadData {
    /// By a look or a script.
    pub names: HashSet<String>,
    /// By a script, which acts on the element.
    pub searched: HashSet<String>,
}

pub fn read<'a>(files: impl Iterator<Item = &'a syn::File>, root: &Path) -> ReadData {
    let mut words = HashSet::new();
    let mut searched = HashSet::new();
    for file in files {
        words_with_states(file.to_token_stream(), &mut words);
        names_searched(file.to_token_stream(), &mut searched);
    }
    let mut names = searched.clone();
    let mut known: HashMap<String, ()> = HashMap::new();
    for word in words {
        let Some((states, _)) = word.rsplit_once(':') else {
            continue;
        };
        let says_state = states.contains("data-") || states.contains("aria-");
        let is_new = known.insert(states.to_string(), ()).is_none();
        if says_state && is_new {
            let code = classes::look_of(&format!("{states}:flex")).code;
            names_in(&code, &mut names);
        }
    }
    let folders = ["registry/gpui/ui", "registry/gpui/core", "gpui/runtime/src"];
    for folder in folders {
        for path in rust_files(&root.join(folder)) {
            let code = std::fs::read_to_string(path).unwrap_or_default();
            names_in(&code, &mut names);
        }
    }
    ReadData { names, searched }
}
