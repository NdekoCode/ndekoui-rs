//! `cargo ndekoui add <items>`: copies items, and the items they need, into
//! the project. The project's Tailwind input gains an import of each theme
//! file it lacks, as `init` writes them, its `Cargo.toml` each crate the
//! items need, and its modules a `mod` line for each Rust file.

use clap::Args;

use crate::crates;
use crate::install;
use crate::modules;
use crate::project::Project;
use crate::registry::{Item, Registry};
use crate::report;
use crate::tailwind;
use crate::{ProjectOptions, RegistryOptions, StyleOptions};

const THEME_TYPE: &str = "registry:theme";

#[derive(Args)]
pub struct AddArgs {
    /// Items to add, by name
    #[arg(required = true, value_name = "ITEM")]
    items: Vec<String>,

    /// Replace the files that differ from the registry, even the ones you changed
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

pub fn run(arguments: &AddArgs) -> Result<(), String> {
    let project = Project::open(&arguments.project)?;
    let given = arguments.style.tailwind_input.as_deref();
    let input = tailwind::find(&project, given)?;
    let registry = Registry::open(&arguments.registry.registry)?;
    let mut items = registry.items_with_needs(project.flavour, &arguments.items)?;
    for item in &mut items {
        check_supported(item)?;
        tailwind::place_beside(&input, item);
    }
    let theme_files = tailwind::file_names(&items);
    let wiring = tailwind::wire(&project.root, &input, &theme_files)?;
    let manifest = crates::plan(&project, &items)?;
    let steps = install::plan(&project.root, items, arguments.overwrite)?;
    let modules = modules::plan(&project.root, &steps)?;

    let flavour = project.flavour.title();
    let place = project.root.display();
    if arguments.dry_run {
        println!("Plan for the {flavour} project in {place}, nothing written (--dry-run):");
    } else {
        println!("Adding to the {flavour} project in {place}:");
    }
    report::print_steps(&steps);
    report::print_kept_note(&steps);
    report::print_wiring(&input, &wiring);
    let includes_preset = theme_files
        .iter()
        .any(|file| tailwind::is_preset_file(file));
    if includes_preset {
        report::print_presets_note(&input, &wiring);
    }
    report::print_crates(&manifest);
    report::print_crates_note(&manifest);
    report::print_modules(&modules);
    if arguments.dry_run {
        return Ok(());
    }

    install::apply(&steps)?;
    tailwind::apply(&wiring)?;
    crates::apply(&manifest)?;
    modules::apply(&modules)?;
    report::print_summary(&steps);
    report::print_wiring_summary(&input, &wiring);
    report::print_crates_summary(&manifest);
    report::print_modules_summary(&modules);
    Ok(())
}

/// Code items also need their `mod` lines and crate dependencies, which this
/// version does not write yet.
pub fn check_supported(item: &Item) -> Result<(), String> {
    let is_theme = item.item_type == THEME_TYPE;
    if is_theme {
        return Ok(());
    }
    Err(format!(
        "`{}` is a {} item, and this version of cargo ndekoui adds theme items only",
        item.name, item.item_type
    ))
}
