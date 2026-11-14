//! `cargo ndekoui add <items>`: copies items, and the items they need, into
//! the project.

use std::path::Path;

use clap::Args;

use crate::install::{self, Action, Step};
use crate::project::Project;
use crate::registry::{Item, Registry};
use crate::tailwind::{self, Input};
use crate::{ProjectOptions, RegistryOptions, StyleOptions, counted};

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
    let steps = install::plan(&project.root, items, arguments.overwrite)?;

    let flavour = project.flavour.title();
    let place = project.root.display();
    if arguments.dry_run {
        println!("Plan for the {flavour} project in {place}, nothing written (--dry-run):");
    } else {
        println!("Adding to the {flavour} project in {place}:");
    }
    print_steps(&steps);
    print_kept_note(&steps);
    if arguments.dry_run {
        return Ok(());
    }

    install::apply(&steps)?;
    print_summary(&steps);
    print_imports(&steps, &input);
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

pub fn print_steps(steps: &[Step]) {
    let mut widest = 0;
    for step in steps {
        widest = widest.max(step.target.len());
    }
    for step in steps {
        let label = step.action.label();
        println!("  {label:<7}  {:<widest$}  {}", step.target, step.item);
    }
}

pub fn print_kept_note(steps: &[Step]) {
    let keeps_one = steps.iter().any(|step| step.action == Action::Keep);
    if keeps_one {
        println!(
            "keep: the project's file differs from the registry and may hold your changes. Pass --overwrite to replace it."
        );
    }
}

pub fn print_summary(steps: &[Step]) {
    let written = steps.iter().filter(|step| step.action.writes()).count();
    let same = steps
        .iter()
        .filter(|step| step.action == Action::Same)
        .count();
    let files = counted(written, "file", "files");
    if same == 0 {
        println!("{files} written.");
    } else {
        println!("{files} written, {same} already up to date.");
    }
}

/// A theme file lands beside the project's Tailwind input, which imports it.
fn print_imports(steps: &[Step], input: &Input) {
    let mut imports = Vec::new();
    for step in steps {
        let is_new = step.action == Action::Create;
        if !is_new {
            continue;
        }
        let file_name = Path::new(&step.target).file_name();
        let Some(file_name) = file_name else {
            continue;
        };
        let import = format!("  @import \"./{}\";", file_name.display());
        imports.push(import);
    }
    if imports.is_empty() {
        return;
    }
    let target = &input.target;
    let is_one = imports.len() == 1;
    if is_one {
        println!(
            "Import the new theme file in {target}, after Tailwind's import and the theme files it imports already:"
        );
    } else {
        println!(
            "Import the new theme files in {target}, in this order, after Tailwind's import and the theme files it imports already:"
        );
    }
    for import in imports {
        println!("{import}");
    }
}
