//! `list_categories`: the map of the catalogue, each family, category and
//! group with its count.

use rmcp::model::CallToolResult;
use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize};

use super::catalogue::{Catalogue, FAMILIES, ItemKind};
use super::{Sources, json_answer};
use crate::flavour::Flavour;

#[derive(Deserialize, JsonSchema)]
pub struct CategoriesArguments {
    /// The framework of the items: leptos or dioxus. Defaults to the framework of the project the server runs in.
    framework: Option<Flavour>,
}

#[derive(Clone, Serialize)]
struct CategoryCount<'a> {
    slug: &'a str,
    name: String,
    count: usize,
}

#[derive(Serialize)]
struct FamilyCount<'a> {
    name: &'static str,
    count: usize,
    categories: Vec<CategoryCount<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Components<'a> {
    families: Vec<FamilyCount<'a>>,
    outside_families: Vec<CategoryCount<'a>>,
}

#[derive(Serialize)]
struct Totals {
    primitive: usize,
    component: usize,
    block: usize,
    template: usize,
    motion: usize,
    lib: usize,
}

#[derive(Serialize)]
struct CategoriesAnswer<'a> {
    framework: Flavour,
    totals: Totals,
    primitives: Vec<CategoryCount<'a>>,
    components: Components<'a>,
    blocks: Vec<CategoryCount<'a>>,
    templates: Vec<CategoryCount<'a>>,
    motion: Vec<CategoryCount<'a>>,
    lib: Vec<CategoryCount<'a>>,
}

pub fn answer(
    sources: &Sources,
    arguments: &CategoriesArguments,
) -> Result<CallToolResult, String> {
    let catalogue = sources.catalogue(arguments.framework)?;
    let primitives = counts_of(&catalogue, ItemKind::Primitive);
    let components = counts_of(&catalogue, ItemKind::Component);
    let blocks = counts_of(&catalogue, ItemKind::Block);
    let templates = counts_of(&catalogue, ItemKind::Template);
    let motion = counts_of(&catalogue, ItemKind::Motion);
    let lib = counts_of(&catalogue, ItemKind::Lib);
    let totals = Totals {
        primitive: total_of(&primitives),
        component: total_of(&components),
        block: total_of(&blocks),
        template: total_of(&templates),
        motion: total_of(&motion),
        lib: total_of(&lib),
    };
    json_answer(&CategoriesAnswer {
        framework: catalogue.flavour,
        totals,
        primitives,
        components: in_families(&components),
        blocks,
        templates,
        motion,
        lib,
    })
}

/// The categories of one kind, in the order of the registry.
fn counts_of(catalogue: &Catalogue, kind: ItemKind) -> Vec<CategoryCount<'_>> {
    let mut counts: Vec<CategoryCount<'_>> = Vec::new();
    let entries = catalogue.entries.iter();
    for entry in entries.filter(|entry| entry.kind == kind) {
        let known = counts.iter_mut().find(|count| count.slug == entry.category);
        if let Some(known) = known {
            known.count += 1;
            continue;
        }
        counts.push(CategoryCount {
            slug: &entry.category,
            name: sentence_name_of(&entry.category),
            count: 1,
        });
    }
    counts
}

fn total_of(categories: &[CategoryCount<'_>]) -> usize {
    categories.iter().map(|category| category.count).sum()
}

fn in_families<'a>(components: &[CategoryCount<'a>]) -> Components<'a> {
    let mut families = Vec::new();
    for family in FAMILIES {
        let slugs = family.slugs.iter();
        let listed = slugs.filter_map(|slug| components.iter().find(|count| count.slug == *slug));
        let categories: Vec<_> = listed.cloned().collect();
        if categories.is_empty() {
            continue;
        }
        families.push(FamilyCount {
            name: family.name,
            count: total_of(&categories),
            categories,
        });
    }
    let is_outside = |count: &&CategoryCount<'_>| !is_in_a_family(count.slug);
    let outside_families = components.iter().filter(is_outside).cloned().collect();
    Components {
        families,
        outside_families,
    }
}

fn is_in_a_family(slug: &str) -> bool {
    FAMILIES.iter().any(|family| family.slugs.contains(&slug))
}

/// `empty-states` reads `Empty states`.
fn sentence_name_of(slug: &str) -> String {
    let spaced = slug.replace('-', " ");
    let mut letters = spaced.chars();
    let Some(first) = letters.next() else {
        return spaced;
    };
    let capital = first.to_ascii_uppercase();
    let rest = letters.as_str();
    format!("{capital}{rest}")
}
