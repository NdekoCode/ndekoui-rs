//! `cargo ndekoui init`: sets a project up for ndekoui. The theme lands beside
//! the project's Tailwind input, and the input gains the lines that import it.

use clap::Args;

use crate::add;
use crate::install;
use crate::project::Project;
use crate::registry::Registry;
use crate::tailwind::{self, Input, Wiring};
use crate::{ProjectOptions, RegistryOptions, StyleOptions, counted};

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
    add::print_steps(&steps);
    add::print_kept_note(&steps);
    print_wiring(&input, &wiring);
    if arguments.dry_run {
        return Ok(());
    }

    install::apply(&steps)?;
    tailwind::apply(&wiring)?;
    add::print_summary(&steps);
    print_wiring_summary(&input, &wiring);
    Ok(())
}

/// The lines the input gains, in the column of the files' actions.
fn print_wiring(input: &Input, wiring: &Wiring) {
    let target = &input.target;
    let named_by = &input.named_by;
    let has_lines = !wiring.added.is_empty();
    if !has_lines {
        println!("Tailwind input {target}, named by {named_by}: nothing to add.");
        return;
    }
    if wiring.is_new {
        println!("Tailwind input {target}, named by {named_by}, a new file:");
    } else {
        println!("Tailwind input {target}, named by {named_by}:");
    }
    for line in &wiring.added {
        println!("  {:<7}  {line}", "add");
    }
}

fn print_wiring_summary(input: &Input, wiring: &Wiring) {
    let count = wiring.added.len();
    if count == 0 {
        return;
    }
    let lines = counted(count, "line", "lines");
    let target = &input.target;
    if wiring.is_new {
        println!("{target} created, with {lines}.");
    } else {
        println!("{lines} added to {target}.");
    }
    if wiring.adds_dark_variant() {
        println!(
            "`dark:` classes now follow the `dark` class on <html>, as the theme's dark colours do. The starters set it from the system's light or dark setting."
        );
    }
}
