//! `cargo ndekoui list`: the items of one flavour, with their titles.

use clap::Args;

use crate::project;
use crate::registry::Registry;
use crate::{ProjectOptions, RegistryOptions, counted};

#[derive(Args)]
pub struct ListArgs {
    #[command(flatten)]
    registry: RegistryOptions,

    #[command(flatten)]
    project: ProjectOptions,
}

pub fn run(arguments: &ListArgs) -> Result<(), String> {
    let flavour = project::chosen_flavour(&arguments.project)?;
    let registry = Registry::local(&arguments.registry.registry)?;
    let index = registry.index(flavour)?;

    let count = counted(index.items.len(), "item", "items");
    let place = registry.root().display();
    println!("{count} for {} in {place}:", flavour.title());

    let mut widest = 0;
    for item in &index.items {
        widest = widest.max(item.name.len());
    }
    for item in &index.items {
        println!("  {:<widest$}  {}", item.name, item.title);
    }
    Ok(())
}
