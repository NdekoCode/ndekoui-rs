//! `cargo ndekoui add <items>`: copies items, and the items they need, into
//! the project.

use clap::Args;

use crate::install::{self, Action, Step};
use crate::project::Project;
use crate::registry::{Item, Registry};
use crate::{ProjectOptions, RegistryOptions, counted};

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
    registry: RegistryOptions,

    #[command(flatten)]
    project: ProjectOptions,
}

pub fn run(arguments: &AddArgs) -> Result<(), String> {
    let project = Project::open(&arguments.project)?;
    let registry = Registry::local(&arguments.registry.registry)?;
    let items = registry.items_with_needs(project.flavour, &arguments.items)?;
    for item in &items {
        check_supported(item)?;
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
    Ok(())
}

/// Code items also need their `mod` lines and crate dependencies, which this
/// version does not write yet.
fn check_supported(item: &Item) -> Result<(), String> {
    let is_theme = item.item_type == THEME_TYPE;
    if is_theme {
        return Ok(());
    }
    Err(format!(
        "`{}` is a {} item, and this version of cargo ndekoui adds theme items only",
        item.name, item.item_type
    ))
}

fn print_steps(steps: &[Step]) {
    let mut widest = 0;
    for step in steps {
        widest = widest.max(step.target.len());
    }
    for step in steps {
        let label = step.action.label();
        println!("  {label:<7}  {:<widest$}  {}", step.target, step.item);
    }
}

fn print_kept_note(steps: &[Step]) {
    let keeps_one = steps.iter().any(|step| step.action == Action::Keep);
    if keeps_one {
        println!(
            "keep: the project's file differs from the registry and may hold your changes. Pass --overwrite to replace it."
        );
    }
}

fn print_summary(steps: &[Step]) {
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
