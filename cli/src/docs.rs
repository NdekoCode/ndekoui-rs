use clap::Args;

use crate::mcp::{self, Entry, ItemKind};
use crate::project;
use crate::registries;
use crate::registry::PUBLIC_SITE;
use crate::{ProjectOptions, RegistryOptions};

const THEME_PREFIX: &str = "theme";

#[derive(Args)]
pub struct DocsArgs {
    /// Item to read about [default: the guides]
    #[arg(value_name = "ITEM")]
    item: Option<String>,

    #[command(flatten)]
    registry: RegistryOptions,

    #[command(flatten)]
    project: ProjectOptions,
}

pub fn run(arguments: &DocsArgs) -> Result<(), String> {
    let Some(name) = &arguments.item else {
        println!("{PUBLIC_SITE}/docs");
        return Ok(());
    };
    let flavour = project::chosen_flavour(&arguments.project)?;
    let registry = registries::chosen(&arguments.registry, &arguments.project, None)?;
    let index = registry.index(flavour)?;
    let homepage = index.homepage.clone();
    let is_own = registry.is_own(flavour)?;
    let catalogue = mcp::catalogue_of(flavour, index);
    let Some(entry) = catalogue.find(name) else {
        return Err(format!(
            "No item for {} is named `{name}`. `ndekoui search {name}` looks for it.",
            flavour.title()
        ));
    };
    println!("{}: {}", entry.title, entry.description);
    if !is_own {
        println!("  {homepage}");
        return Ok(());
    }
    match page_of(entry) {
        Some(page) => println!("  {page}"),
        None => println!(
            "  It has no page. `ndekoui view {}` shows its source.",
            entry.name
        ),
    }
    if let Some(page) = &entry.full_page_url {
        println!("  {page}");
    }
    Ok(())
}

fn page_of(entry: &Entry) -> Option<String> {
    let name = entry.name.as_str();
    let is_theme = entry.kind == ItemKind::Lib && name.starts_with(THEME_PREFIX);
    if is_theme {
        return Some(format!("{PUBLIC_SITE}/themes"));
    }
    entry.preview_url.clone()
}
