//! The few functions written by hand, in `gpui/translate/pieces`: a file there has the place of
//! the item it completes, and each of its items stands for the one of the same name.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use syn::{ImplItem, ImplItemFn, Item, ItemUse, Signature};

use super::files::{module_of_place, relative_to, rust_files};
use super::twins::Needs;

#[derive(Default)]
pub struct Pieces {
    /// The types written whole: nothing of theirs is translated.
    pub whole: HashSet<String>,
    /// By name, in the order of the file.
    pub items: Vec<(String, Item)>,
    /// By type and name.
    pub methods: HashMap<(String, String), ImplItemFn>,
    pub imports: Vec<ItemUse>,
}

impl Pieces {
    pub fn named(&self, name: &str) -> Vec<Item> {
        let same = self.items.iter().filter(|(known, _)| known == name);
        same.map(|(_, item)| item.clone()).collect()
    }
}

fn needs_of(signature: &Signature) -> Needs {
    let mut needs = Needs::default();
    for input in &signature.inputs {
        let syn::FnArg::Typed(input) = input else {
            continue;
        };
        let syn::Pat::Ident(name) = &*input.pat else {
            continue;
        };
        match name.ident.to_string().trim_start_matches('_') {
            "window" => needs.window = true,
            "cx" => needs.app = true,
            _ => {}
        }
    }
    needs
}

pub struct ByHand {
    files: HashMap<String, Pieces>,
    /// What the functions take beside their own parameters, by module, type and name.
    pub needs: HashMap<String, Needs>,
}

impl ByHand {
    pub fn read(root: &Path) -> Result<Self, String> {
        let folder = root.join("gpui/translate/pieces");
        let mut by_hand = Self {
            files: HashMap::new(),
            needs: HashMap::new(),
        };
        for path in rust_files(&folder) {
            let place = relative_to(&path, &folder);
            let code = std::fs::read_to_string(&path).map_err(|error| error.to_string())?;
            let file = syn::parse_file(&code).map_err(|error| format!("{place}: {error}"))?;
            let module = module_of_place(&place);
            let pieces = by_hand.pieces_of(&module, file);
            by_hand.files.insert(module, pieces);
        }
        Ok(by_hand)
    }

    pub fn of(&self, module: &str) -> Option<&Pieces> {
        self.files.get(module)
    }

    fn pieces_of(&mut self, module: &str, file: syn::File) -> Pieces {
        let mut pieces = Pieces::default();
        for item in &file.items {
            if let Item::Struct(item) = item {
                pieces.whole.insert(item.ident.to_string());
            }
        }
        for item in file.items {
            let name = match &item {
                Item::Use(item) => {
                    pieces.imports.push(item.clone());
                    continue;
                }
                Item::Impl(found) if found.trait_.is_none() => {
                    self.add_methods(module, found, &mut pieces);
                    let owner = type_name(&found.self_ty);
                    if !pieces.whole.contains(&owner) {
                        continue;
                    }
                    owner
                }
                Item::Fn(function) => {
                    let id = format!("{module}::{}", function.sig.ident);
                    self.needs.insert(id, needs_of(&function.sig));
                    function.sig.ident.to_string()
                }
                Item::Struct(item) => item.ident.to_string(),
                Item::Enum(item) => item.ident.to_string(),
                Item::Const(item) => item.ident.to_string(),
                Item::Static(item) => item.ident.to_string(),
                Item::Impl(item) => type_name(&item.self_ty),
                Item::Macro(item) => match declared(item) {
                    Some(name) => name,
                    None => continue,
                },
                _ => continue,
            };
            pieces.items.push((name, item));
        }
        pieces
    }

    fn add_methods(&mut self, module: &str, found: &syn::ItemImpl, pieces: &mut Pieces) {
        let owner = type_name(&found.self_ty);
        for inner in &found.items {
            let ImplItem::Fn(method) = inner else {
                continue;
            };
            let name = method.sig.ident.to_string();
            let id = format!("{module}::{owner}::{name}");
            self.needs.insert(id, needs_of(&method.sig));
            pieces.methods.insert((owner.clone(), name), method.clone());
        }
    }
}

/// The type that `component!(Name)` declares.
fn declared(item: &syn::ItemMacro) -> Option<String> {
    let name: syn::Ident = syn::parse2(item.mac.tokens.clone()).ok()?;
    Some(name.to_string())
}

fn type_name(written: &syn::Type) -> String {
    let syn::Type::Path(path) = written else {
        return String::new();
    };
    let last = path.path.segments.last();
    last.map(|last| last.ident.to_string()).unwrap_or_default()
}
