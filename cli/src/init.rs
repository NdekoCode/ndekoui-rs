use clap::Args;

use crate::connect;
use crate::crates::{self, Older};
use crate::create::{self, Template};
use crate::flavour::Flavour;
use crate::gpui;
use crate::install;
use crate::project::{self, Project};
use crate::registries::Registries;
use crate::registry::Item;
use crate::report;
use crate::tailwind;
use crate::writes;
use crate::{ProjectOptions, RegistryOptions, StyleOptions};

const THEME: &str = "theme";

#[derive(Args)]
pub struct InitArgs {
    /// Folder of a new project, whose last name is the name of the app, or . for this folder
    #[arg(value_name = "NAME", conflicts_with_all = ["overwrite", "tailwind_input", "manifest_path", "flavour"])]
    name: Option<String>,

    /// What the new project is made with
    #[arg(long, value_enum, conflicts_with_all = ["overwrite", "tailwind_input", "manifest_path", "flavour"])]
    template: Option<Template>,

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
    let asks_for_new = arguments.name.is_some() || arguments.template.is_some();
    let is_new = asks_for_new || !project::is_inside(&arguments.project)?;
    if is_new {
        let name = arguments.name.as_deref();
        return create::run(name, arguments.template, arguments.dry_run);
    }
    let project = Project::open(&arguments.project)?;
    if let Some(problem) = project.problem()? {
        return Err(problem);
    }
    let is_gpui = project.flavour == Flavour::Gpui;
    if is_gpui {
        return set_up_gpui(arguments, &project);
    }
    let given = arguments.style.tailwind_input.as_deref();
    let connection = match (given, project.flavour) {
        (None, Flavour::Leptos) => connect::plan_leptos(&project)?,
        (None, Flavour::Dioxus) => connect::plan_dioxus(&project)?,
        _ => connect::connected(tailwind::find(&project, given)?),
    };
    let input = &connection.input;
    let mut registries = Registries::open(&arguments.registry, &arguments.project, &project)?;
    let names = [THEME.to_string()];
    let mut items = registries.items_with_needs(&names)?;
    for item in &mut items {
        check_theme(item)?;
        tailwind::place_beside(input, item);
    }
    let theme_files = tailwind::file_names(&items);
    let wiring = tailwind::wire(&project.root, input, &theme_files)?;
    let steps = install::plan(&project.root, items, arguments.overwrite)?;

    print_heading(arguments, &project);
    report::print_steps(&steps);
    report::print_kept_note(&steps);
    report::print_wiring(input, &wiring);
    report::print_edits(&connection.edits);
    if arguments.dry_run {
        return Ok(());
    }

    writes::all_or_nothing(|writes| {
        install::apply(&steps, writes)?;
        tailwind::apply(&wiring, writes)?;
        connect::apply(&connection, writes)
    })?;
    report::print_summary(&steps);
    report::print_wiring_summary(input, &wiring);
    report::print_missing_call(&connection);
    Ok(())
}

fn set_up_gpui(arguments: &InitArgs, project: &Project) -> Result<(), String> {
    let mut registries = Registries::open(&arguments.registry, &arguments.project, project)?;
    let names = [THEME.to_string()];
    let items = registries.items_with_needs(&names)?;
    for item in &items {
        check_theme(item)?;
    }
    let all: Vec<&Item> = items.iter().collect();
    let manifest = crates::plan(project, &all, Older::Keep)?;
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
