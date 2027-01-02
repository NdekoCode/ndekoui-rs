use clap::Args;

use crate::project;
use crate::registries;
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
    let registry = registries::chosen(&arguments.registry, &arguments.project, None)?;
    let index = registry.index(flavour)?;

    let count = counted(index.items.len(), "item", "items");
    let place = registry.location();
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
