use clap::Args;

use crate::mcp::{self, Entry};
use crate::project;
use crate::registries;
use crate::{ProjectOptions, RegistryOptions, counted};

const MAX_LIMIT: i64 = 100;

#[derive(Args)]
pub struct SearchArgs {
    /// Words that describe the item, such as `date range picker`
    #[arg(required = true, value_name = "WORD")]
    words: Vec<String>,

    /// How many items to show
    #[arg(long, default_value_t = 20, value_name = "COUNT", value_parser = clap::value_parser!(u32).range(1..=MAX_LIMIT))]
    limit: u32,

    #[command(flatten)]
    registry: RegistryOptions,

    #[command(flatten)]
    project: ProjectOptions,
}

pub fn run(arguments: &SearchArgs) -> Result<(), String> {
    let flavour = project::chosen_flavour(&arguments.project)?;
    let registry = registries::chosen(&arguments.registry, &arguments.project, None)?;
    let words = arguments.words.join(" ");
    let limit = arguments.limit as usize;
    let index = registry.index_for(flavour, &words, limit)?;
    let filtered_total = index.pagination.as_ref().map(|page| page.total);
    let catalogue = mcp::catalogue_of(flavour, index);
    let (found, total) = match filtered_total {
        Some(total) => (catalogue.entries.iter().collect(), total),
        None => mcp::matching(&catalogue.entries, &words),
    };

    if found.is_empty() {
        println!("No item for {} matches `{words}`.", flavour.title());
        return Ok(());
    }
    let shown: Vec<&Entry> = found.into_iter().take(limit).collect();
    let count = counted(total, "item", "items");
    println!(
        "{count} for {} in {}:",
        flavour.title(),
        registry.location()
    );
    let mut widest = 0;
    for entry in &shown {
        widest = widest.max(entry.name.len());
    }
    for entry in &shown {
        println!("  {:<widest$}  {}", entry.name, entry.title);
    }
    let hidden = total.saturating_sub(shown.len());
    if hidden > 0 {
        println!("{hidden} more: raise --limit, or add a word.");
    }
    Ok(())
}
