use clap::Args;

use crate::crates;
use crate::flavour::Flavour;
use crate::gpui;
use crate::install;
use crate::project::Project;
use crate::registries::Registries;
use crate::registry::Item;
use crate::report;
use crate::tailwind;
use crate::writes;
use crate::{ProjectOptions, RegistryOptions, StyleOptions};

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
    let is_gpui = project.flavour == Flavour::Gpui;
    if is_gpui {
        return set_up_gpui(arguments, &project);
    }
    let given = arguments.style.tailwind_input.as_deref();
    let input = tailwind::find(&project, given)?;
    let mut registries = Registries::open(&arguments.registry, &arguments.project, &project)?;
    let names = [THEME.to_string()];
    let mut items = registries.items_with_needs(&names)?;
    for item in &mut items {
        check_theme(item)?;
        tailwind::place_beside(&input, item);
    }
    let theme_files = tailwind::file_names(&items);
    let wiring = tailwind::wire(&project.root, &input, &theme_files)?;
    let steps = install::plan(&project.root, items, arguments.overwrite)?;

    print_heading(arguments, &project);
    report::print_steps(&steps);
    report::print_kept_note(&steps);
    report::print_wiring(&input, &wiring);
    if arguments.dry_run {
        return Ok(());
    }

    writes::all_or_nothing(|writes| {
        install::apply(&steps, writes)?;
        tailwind::apply(&wiring, writes)
    })?;
    report::print_summary(&steps);
    report::print_wiring_summary(&input, &wiring);
    Ok(())
}

fn set_up_gpui(arguments: &InitArgs, project: &Project) -> Result<(), String> {
    let mut registries = Registries::open(&arguments.registry, &arguments.project, project)?;
    let names = [THEME.to_string()];
    let items = registries.items_with_needs(&names)?;
    for item in &items {
        check_theme(item)?;
    }
    let manifest = crates::plan(project, &items)?;
    let setup = gpui::plan(project, &items, &[])?;

    print_heading(arguments, project);
    report::print_crates(&manifest);
    report::print_crates_note(&manifest);
    report::print_setup(&setup);
    if arguments.dry_run {
        return Ok(());
    }

    writes::all_or_nothing(|writes| crates::apply(&manifest, writes))?;
    report::print_crates_summary(&manifest);
    Ok(())
}

fn print_heading(arguments: &InitArgs, project: &Project) {
    let flavour = project.flavour.title();
    let place = project.root.display();
    if arguments.dry_run {
        println!("Plan for the {flavour} project in {place}, nothing written (--dry-run):");
    } else {
        println!("Setting up the {flavour} project in {place}:");
    }
}

fn check_theme(item: &Item) -> Result<(), String> {
    let is_theme = item.item_type == tailwind::THEME_TYPE;
    if is_theme {
        return Ok(());
    }
    Err(format!(
        "`{}` is a {} item, and init installs theme items only. `ndekoui add {}` adds it.",
        item.name, item.item_type, item.name
    ))
}
