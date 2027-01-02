use clap::Args;

use crate::add;
use crate::counted;
use crate::crates;
use crate::flavour::Flavour;
use crate::install;
use crate::registries;
use crate::view;
use crate::{ProjectOptions, RegistryOptions};

#[derive(Args)]
pub struct CheckArgs {
    #[command(flatten)]
    registry: RegistryOptions,

    #[command(flatten)]
    project: ProjectOptions,
}

/// Reads every item of a registry as `add` would, and installs nothing.
pub fn run(arguments: &CheckArgs) -> Result<(), String> {
    let chosen = registries::chosen(&arguments.registry, &arguments.project, None)?;
    let place = chosen.location();
    let mut flavours = Flavour::ALL.to_vec();
    if let Some(flavour) = arguments.project.flavour {
        flavours = vec![flavour];
    }
    println!("Checking {place}:");

    let mut problems = 0;
    let mut checked = 0;
    for flavour in flavours {
        let Ok(index) = chosen.index(flavour) else {
            println!("  {}: no items", flavour.title());
            continue;
        };
        let mut registries = view::opened(&arguments.registry, &arguments.project, flavour)?;
        let count = counted(index.items.len(), "item", "items");
        println!("  {}: {count}", flavour.title());
        for entry in &index.items {
            checked += 1;
            let found = check_item(&mut registries, flavour, &entry.name);
            if let Err(problem) = found {
                problems += 1;
                println!("    {}: {problem}", entry.name);
            }
        }
    }
    if checked == 0 {
        return Err(format!("{place} has no items to check"));
    }
    if problems > 0 {
        let count = counted(problems, "item", "items");
        return Err(format!("{count} of {checked} cannot be installed"));
    }
    println!("{} can be installed.", counted(checked, "item", "items"));
    Ok(())
}

fn check_item(
    registries: &mut registries::Registries,
    flavour: Flavour,
    name: &str,
) -> Result<(), String> {
    let item = registries.item(name)?;
    add::check_supported(&item)?;
    crates::check_needs(flavour, &item)?;
    for file in &item.files {
        install::check_target(&item.name, &file.target)?;
        install::check_sha256(&item.name, file)?;
    }
    for need in &item.registry_dependencies {
        registries.check_need(&item.name, need)?;
    }
    Ok(())
}
