//! Puts the items of a file together and lays the code out.

use std::collections::{BTreeMap, HashSet};
use std::io::Write;
use std::process::{Command, Stdio};

use proc_macro2::{Span, TokenStream, TokenTree};
use quote::{ToTokens, quote};
use syn::{Ident, Item, Pat};

use super::rust::BLANK;

pub struct File {
    pub docs: Vec<syn::Attribute>,
    /// `pub mod data;`
    pub modules: Vec<Item>,
    pub imports: Vec<Import>,
    /// Each item, and whether an empty line stands above it.
    pub items: Vec<(bool, Vec<Item>)>,
}

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Import {
    /// `ndekoui_gpui::prelude`
    pub parent: String,
    pub name: String,
    pub renamed: Option<String>,
    /// `pub`, `pub(crate)` or nothing.
    pub visibility: String,
}

impl Import {
    pub fn shown(&self) -> &str {
        self.renamed.as_deref().unwrap_or(&self.name)
    }
}

pub(super) fn blank_item() -> TokenStream {
    let name = Ident::new(BLANK, Span::call_site());
    quote!(#name! {})
}

/// Every word of some code, those inside `{..}` of a text too. Members and paths are left out.
pub fn words_of(tokens: &impl ToTokens) -> HashSet<String> {
    let mut words = HashSet::new();
    collect(tokens.to_token_stream(), &mut words);
    words
}

fn collect(tokens: TokenStream, words: &mut HashSet<String>) {
    let mut before = String::new();
    let tokens = tokens.into_iter().peekable();
    for token in tokens {
        match &token {
            TokenTree::Ident(name) => {
                let is_member = before == "." || before == "::";
                if !is_member {
                    let name = name.to_string();
                    words.insert(name.trim_start_matches("r#").to_string());
                }
                before = String::new();
            }
            TokenTree::Punct(mark) => {
                let mark = mark.as_char();
                let is_range = mark == '.' && before.ends_with('.');
                let is_path = mark == ':' && before == ":";
                before = match (is_range, is_path) {
                    (true, _) => "..".to_string(),
                    (_, true) => "::".to_string(),
                    _ => mark.to_string(),
                };
            }
            TokenTree::Group(group) => {
                collect(group.stream(), words);
                before = String::new();
            }
            TokenTree::Literal(literal) => {
                let text = literal.to_string();
                let is_text = text.starts_with('"') && text.contains('{');
                if is_text {
                    collect_holes(&text, words);
                }
                before = String::new();
            }
        }
    }
}

fn collect_holes(text: &str, words: &mut HashSet<String>) {
    let text = text.replace("{{", "");
    for hole in text.split('{').skip(1) {
        let name: String = hole
            .chars()
            .take_while(|letter| letter.is_alphanumeric() || *letter == '_')
            .collect();
        let is_name = name.starts_with(|first: char| first.is_alphabetic() || first == '_');
        if is_name {
            words.insert(name);
        }
    }
}

/// The first step of every path: `html` in `html::button()`.
pub fn roots_of(tokens: &impl ToTokens) -> HashSet<String> {
    let mut roots = HashSet::new();
    collect_roots(tokens.to_token_stream(), &mut roots);
    roots
}

fn collect_roots(tokens: TokenStream, roots: &mut HashSet<String>) {
    let mut last: Option<String> = None;
    let mut colons = 0;
    let mut is_inside = false;
    for token in tokens {
        match token {
            TokenTree::Punct(mark) if mark.as_char() == ':' => {
                colons += 1;
                let is_path = colons == 2;
                if let (true, false, Some(root)) = (is_path, is_inside, &last) {
                    roots.insert(root.clone());
                }
            }
            TokenTree::Ident(name) => {
                is_inside = colons == 2;
                last = Some(name.to_string());
                colons = 0;
            }
            TokenTree::Group(group) => {
                collect_roots(group.stream(), roots);
                last = None;
                colons = 0;
                is_inside = false;
            }
            _ => {
                last = None;
                colons = 0;
                is_inside = false;
            }
        }
    }
}

pub fn mentions(tokens: &impl ToTokens, name: &str) -> bool {
    words_of(tokens).contains(name.trim_start_matches("r#"))
}

/// The names a pattern gives and the body never reads become `_`.
pub(super) fn used_pattern(pattern: Pat, body: &TokenStream) -> Pat {
    let words = words_of(body);
    hidden(pattern, &words)
}

fn hidden(pattern: Pat, words: &HashSet<String>) -> Pat {
    match pattern {
        Pat::Ident(named) => {
            let name = named.ident.to_string();
            let is_read = words.contains(name.trim_start_matches("r#"));
            match is_read || name.starts_with('_') {
                true => Pat::Ident(named),
                false => syn::parse_quote!(_),
            }
        }
        Pat::Tuple(mut tuple) => {
            for inner in &mut tuple.elems {
                *inner = hidden(inner.clone(), words);
            }
            Pat::Tuple(tuple)
        }
        Pat::Reference(mut inner) => {
            let shown = hidden((*inner.pat).clone(), words);
            if matches!(shown, Pat::Wild(_)) {
                return shown;
            }
            *inner.pat = shown;
            Pat::Reference(inner)
        }
        other => other,
    }
}

/// The groups of imports, as the source has them: std, the crates, then the project.
fn group_of(parent: &str) -> usize {
    let root = parent.split("::").next().unwrap_or(parent);
    match root {
        "std" | "core" | "alloc" => 0,
        "crate" => 2,
        "self" | "super" => 3,
        _ => 1,
    }
}

fn import_lines(imports: &[Import]) -> Vec<String> {
    let mut groups: BTreeMap<(usize, String, String), Vec<String>> = BTreeMap::new();
    for import in imports {
        let place = (
            group_of(&import.parent),
            import.parent.clone(),
            import.visibility.clone(),
        );
        let name = match &import.renamed {
            Some(renamed) => format!("{} as {renamed}", import.name),
            None => import.name.clone(),
        };
        groups.entry(place).or_default().push(name);
    }
    let mut lines = Vec::new();
    let mut previous = None;
    for ((group, parent, visibility), mut names) in groups {
        if previous.is_some_and(|previous| previous != group) {
            lines.push(String::new());
        }
        previous = Some(group);
        names.sort();
        names.dedup();
        let names = names.join(", ");
        let visibility = match visibility.is_empty() {
            true => visibility,
            false => format!("{visibility} "),
        };
        let start = match parent.is_empty() {
            true => String::new(),
            false => format!("{parent}::"),
        };
        let is_alone = !names.contains(", ");
        lines.push(match is_alone {
            true => format!("{visibility}use {start}{names};"),
            false => format!("{visibility}use {start}{{{names}}};"),
        });
    }
    lines
}

/// The empty lines asked for with `blank_line_here!`.
fn opened(code: &str) -> String {
    let mut lines: Vec<&str> = Vec::new();
    for line in code.lines() {
        let is_blank = line.trim_start().starts_with(BLANK);
        lines.push(if is_blank { "" } else { line });
    }
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

fn laid_out(tokens: TokenStream) -> Result<String, String> {
    let file = syn_printed::parse2(tokens).map_err(|error| format!("translator: {error}"))?;
    Ok(prettyplease::unparse(&file))
}

pub fn print(file: &File) -> Result<String, String> {
    let mut items: Vec<Item> = Vec::new();
    let mut is_first = true;
    for (has_gap, code) in &file.items {
        if *has_gap && !is_first {
            items.push(syn::parse_quote!(blank_line_here! {}));
        }
        is_first = false;
        items.extend(code.iter().cloned());
    }
    let whole = syn::File {
        shebang: None,
        attrs: file.docs.clone(),
        items,
    };
    let laid = laid_out(whole.to_token_stream())?;
    let mut head = String::new();
    for module in &file.modules {
        head.push_str(&module.to_token_stream().to_string().replace(" ;", ";"));
        head.push('\n');
    }
    if !file.modules.is_empty() {
        head.push('\n');
    }
    let lines = import_lines(&file.imports);
    let has_imports = !lines.is_empty();
    head.push_str(&lines.join("\n"));
    if has_imports {
        head.push_str("\n\n");
    }
    let whole = format!("{head}{}", opened(&laid));
    formatted(&whole)
}

pub fn formatted(code: &str) -> Result<String, String> {
    let mut running = Command::new("rustfmt")
        .args(["--edition", "2024", "--config", "newline_style=Unix"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("rustfmt: {error}"))?;
    if let Some(mut input) = running.stdin.take() {
        input
            .write_all(code.as_bytes())
            .map_err(|error| format!("rustfmt: {error}"))?;
    }
    let output = running
        .wait_with_output()
        .map_err(|error| format!("rustfmt: {error}"))?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        let error: String = error.lines().take(6).collect::<Vec<_>>().join(" ");
        return Err(format!("rustfmt: {error}"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

struct Bound {
    names: HashSet<String>,
}

impl<'a> syn::visit::Visit<'a> for Bound {
    fn visit_pat_ident(&mut self, pattern: &'a syn::PatIdent) {
        self.names.insert(pattern.ident.to_string());
        syn::visit::visit_pat_ident(self, pattern);
    }
}

/// The names an expression binds for itself.
pub fn bound_in(expr: &syn::Expr) -> HashSet<String> {
    let mut bound = Bound {
        names: HashSet::new(),
    };
    syn::visit::Visit::visit_expr(&mut bound, expr);
    bound.names
}
