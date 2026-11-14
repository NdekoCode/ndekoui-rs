//! `cargo ndekoui init`: sets a project up for ndekoui, with the theme beside
//! the project's Tailwind input.

use clap::Args;

use crate::add;
use crate::install;
use crate::project::Project;
use crate::registry::Registry;
use crate::tailwind;
use crate::{ProjectOptions, RegistryOptions, StyleOptions};

/// The registry item that holds the theme.
const THEME: &str = "theme";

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
        add::check_supported(item)?;
        tailwind::place_beside(&input, item);
    }
    let steps = install::plan(&project.root, items, arguments.overwrite)?;

    let flavour = project.flavour.title();
    let place = project.root.display();
    if arguments.dry_run {
        println!("Plan for the {flavour} project in {place}, nothing written (--dry-run):");
    } else {
        println!("Setting up the {flavour} project in {place}:");
    }
    println!(
        "  Tailwind input: {}, named by {}",
        input.target, input.named_by
    );
    add::print_steps(&steps);
    add::print_kept_note(&steps);
    if arguments.dry_run {
        return Ok(());
    }

    install::apply(&steps)?;
    add::print_summary(&steps);
    add::print_imports(&steps);
    Ok(())
}
