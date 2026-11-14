//! `cargo ndekoui init`: sets a project up for ndekoui. The theme lands beside
//! the project's Tailwind input, and the input gains the lines that import it.

use clap::Args;

use crate::install;
use crate::project::Project;
use crate::registry::{Item, Registry};
use crate::report;
use crate::tailwind;
use crate::{ProjectOptions, RegistryOptions, StyleOptions};

/// The registry item that holds the theme.
const THEME: &str = "theme";
const THEME_TYPE: &str = "registry:theme";

#[derive(Args)]
pub struct InitArgs {
    /// Replace the theme when it differs from the registry, even if you changed it
    #[arg(long)]
    overwrite: bool,

    /// Show what would be written, and write nothing
    #[arg(long)]
    dry_run: bool,

    #[command(flatten)]
    style: StyleOptions,

    #[command(flatten)]
    registry: RegistryOptions,

    #[command(flatten)]
    project: ProjectOptions,
}

pub fn run(arguments: &InitArgs) -> Result<(), String> {
    let project = Project::open(&arguments.project)?;
    let given = arguments.style.tailwind_input.as_deref();
    let input = tailwind::find(&project, given)?;
    let registry = Registry::open(&arguments.registry.registry)?;
    let names = [THEME.to_string()];
    let mut items = registry.items_with_needs(project.flavour, &names)?;
    for item in &mut items {
        check_theme(item)?;
        tailwind::place_beside(&input, item);
    }
    let theme_files = tailwind::file_names(&items);
    let wiring = tailwind::wire(&project.root, &input, &theme_files)?;
    let steps = install::plan(&project.root, items, arguments.overwrite)?;

    let flavour = project.flavour.title();
    let place = project.root.display();
    if arguments.dry_run {
        println!("Plan for the {flavour} project in {place}, nothing written (--dry-run):");
    } else {
        println!("Setting up the {flavour} project in {place}:");
    }
    report::print_steps(&steps);
    report::print_kept_note(&steps);
    report::print_wiring(&input, &wiring);
    if arguments.dry_run {
        return Ok(());
    }

    install::apply(&steps)?;
    tailwind::apply(&wiring)?;
    report::print_summary(&steps);
    report::print_wiring_summary(&input, &wiring);
    Ok(())
}

/// `init` writes no `mod` lines and no crates, which code items need: `add`
/// writes them.
fn check_theme(item: &Item) -> Result<(), String> {
    let is_theme = item.item_type == THEME_TYPE;
    if is_theme {
        return Ok(());
    }
    Err(format!(
        "`{}` is a {} item, and init installs theme items only. `cargo ndekoui add {}` adds it.",
        item.name, item.item_type, item.name
    ))
}
