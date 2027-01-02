//! Finds a value the written code names and nothing declares, before the compiler does.

use std::collections::HashSet;

use proc_macro2::{TokenStream, TokenTree};
use quote::ToTokens;
use syn::visit::{self, Visit};
use syn::{Expr, Item};

#[derive(Default)]
struct Names {
    bound: HashSet<String>,
    /// What is used before anything declared it, in the order of the code.
    used: Vec<String>,
}

impl Names {
    fn note(&mut self, name: String) {
        let is_bound = self.bound.contains(&name);
        if !is_bound {
            self.used.push(name);
        }
    }

    fn used_in(&mut self, tokens: TokenStream) {
        let mut previous = String::new();
        let mut tokens = tokens.into_iter().peekable();
        while let Some(token) = tokens.next() {
            let next = tokens.peek().map(ToString::to_string).unwrap_or_default();
            let is_member = previous == ".";
            let is_path = previous == ":" || next == ":";
            let is_called = next == "!" || next.starts_with('(') || next == "=";
            match &token {
                TokenTree::Group(group) => self.used_in(group.stream()),
                TokenTree::Ident(name) if !is_member && !is_path && !is_called => {
                    self.note(name.to_string());
                }
                TokenTree::Literal(text) => self.used_in_text(&text.to_string()),
                _ => {}
            }
            previous = token.to_string();
        }
    }

    /// `"{name} left"` and `"{share:.2}"`.
    fn used_in_text(&mut self, text: &str) {
        if !text.starts_with('"') {
            return;
        }
        let whole = text.replace("\\u{", "").replace("{{", "").replace("}}", "");
        for part in whole.split('{').skip(1) {
            let hole = part.split('}').next().unwrap_or("");
            let name = hole.split(':').next().unwrap_or("");
            self.note(name.to_string());
        }
    }
}

impl<'ast> Visit<'ast> for Names {
    fn visit_pat_ident(&mut self, pattern: &'ast syn::PatIdent) {
        self.bound.insert(pattern.ident.to_string());
        visit::visit_pat_ident(self, pattern);
    }

    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        self.bound.insert(function.sig.ident.to_string());
        visit::visit_item_fn(self, function);
    }

    fn visit_local(&mut self, local: &'ast syn::Local) {
        if let Some(init) = &local.init {
            self.visit_local_init(init);
        }
        self.visit_pat(&local.pat);
    }

    fn visit_expr_let(&mut self, tested: &'ast syn::ExprLet) {
        self.visit_expr(&tested.expr);
        self.visit_pat(&tested.pat);
    }

    fn visit_expr_for_loop(&mut self, repeated: &'ast syn::ExprForLoop) {
        self.visit_expr(&repeated.expr);
        self.visit_pat(&repeated.pat);
        self.visit_block(&repeated.body);
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        // What is called may come from the prelude.
        let is_named = matches!(&*call.func, Expr::Path(_));
        if !is_named {
            self.visit_expr(&call.func);
        }
        for argument in &call.args {
            self.visit_expr(argument);
        }
    }

    fn visit_expr_path(&mut self, path: &'ast syn::ExprPath) {
        if let Some(name) = path.path.get_ident() {
            self.note(name.to_string());
        }
    }

    fn visit_macro(&mut self, found: &'ast syn::Macro) {
        let is_test = found.path.is_ident("matches");
        if is_test {
            return;
        }
        let values = found
            .parse_body_with(syn::punctuated::Punctuated::<Expr, syn::Token![,]>::parse_terminated);
        let Ok(values) = values else {
            self.used_in(found.tokens.clone());
            return;
        };
        for value in &values {
            match value {
                Expr::Lit(text) => self.used_in_text(&text.to_token_stream().to_string()),
                Expr::Assign(named) => self.visit_expr(&named.right),
                value => self.visit_expr(value),
            }
        }
    }
}

fn imported(tree: &syn::UseTree, names: &mut HashSet<String>) {
    match tree {
        syn::UseTree::Path(path) => imported(&path.tree, names),
        syn::UseTree::Name(name) => {
            names.insert(name.ident.to_string());
        }
        syn::UseTree::Rename(renamed) => {
            names.insert(renamed.rename.to_string());
        }
        syn::UseTree::Group(group) => {
            for inner in &group.items {
                imported(inner, names);
            }
        }
        syn::UseTree::Glob(_) => {}
    }
}

/// The first local value that is used and never declared.
pub fn unbound_in(file: &syn::File) -> Option<String> {
    let mut known: HashSet<String> = HashSet::new();
    known.insert("self".to_string());
    for item in &file.items {
        match item {
            Item::Fn(function) => {
                known.insert(function.sig.ident.to_string());
            }
            Item::Use(line) => imported(&line.tree, &mut known),
            _ => {}
        }
    }
    for item in &file.items {
        let is_code = matches!(item, Item::Fn(_) | Item::Impl(_));
        if !is_code {
            continue;
        }
        let mut names = Names::default();
        names.visit_item(item);
        let missing = names.used.into_iter().find(|name| {
            let first = name.chars().next().unwrap_or('A');
            let is_value = first.is_lowercase() && name.chars().all(is_name_letter);
            let is_word = matches!(
                name.as_str(),
                "usize"
                    | "true"
                    | "false"
                    | "move"
                    | "as"
                    | "mut"
                    | "async"
                    | "await"
                    | "if"
                    | "else"
                    | "match"
                    | "let"
                    | "in"
                    | "for"
                    | "return"
                    | "ref"
            );
            is_value && !is_word && !known.contains(name)
        });
        if missing.is_some() {
            return missing;
        }
    }
    None
}

fn is_name_letter(letter: char) -> bool {
    letter.is_lowercase() || letter.is_ascii_digit() || letter == '_'
}
