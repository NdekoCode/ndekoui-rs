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

/// The kind of ndekoui's plain files, such as sample-scenes' images, which
/// land at their target as they are.
const PLAIN_FILE_TYPE: &str = "registry:file";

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
    let registry = Registry::open(&arguments.registry.registry)?;
    let mut items = registry.items_with_needs(project.flavour, &arguments.items)?;
    for item in &items {
        check_supported(item)?;
    }
    let theme_files = tailwind::file_names(&items);
    let given = arguments.style.tailwind_input.as_deref();
    let styling = style(&project, given, &mut items, &theme_files)?;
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
    if let Some(styling) = &styling {
        report::print_wiring(&styling.input, &styling.wiring);
        let includes_preset = theme_files
            .iter()
            .any(|file| tailwind::is_preset_file(file));
        if includes_preset {
            report::print_presets_note(&styling.input, &styling.wiring);
        }
    }
    report::print_crates(&manifest);
    report::print_crates_note(&manifest);
    report::print_modules(&modules);
    if arguments.dry_run {
        return Ok(());
    }

    install::apply(&steps)?;
    if let Some(styling) = &styling {
        tailwind::apply(&styling.wiring)?;
    }
    crates::apply(&manifest)?;
    modules::apply(&modules)?;
    report::print_summary(&steps);
    if let Some(styling) = &styling {
        report::print_wiring_summary(&styling.input, &styling.wiring);
    }
    report::print_crates_summary(&manifest);
    report::print_modules_summary(&modules);
    Ok(())
}

/// The project's Tailwind input, and the lines it gains.
struct Styling {
    input: tailwind::Input,
    wiring: tailwind::Wiring,
}

/// Lays the theme's files beside the Tailwind input, which imports them.
/// Items without such files leave the input alone, so they need none.
fn style(
    project: &Project,
    given: Option<&str>,
    items: &mut [Item],
    theme_files: &[String],
) -> Result<Option<Styling>, String> {
    let has_theme_files = !theme_files.is_empty();
    if !has_theme_files {
        return Ok(None);
    }
    let input = tailwind::find(project, given)?;
    for item in items.iter_mut() {
        tailwind::place_beside(&input, item);
    }
    let wiring = tailwind::wire(&project.root, &input, theme_files)?;
    let styling = Styling { input, wiring };
    Ok(Some(styling))
}

/// Each file of an item is a stylesheet of the theme, laid beside the
/// Tailwind input, a plain file, laid at its target, or a Rust file under
/// `src/`, which gets its `mod` lines.
pub fn check_supported(item: &Item) -> Result<(), String> {
    for file in &item.files {
        let is_theme = tailwind::is_theme_file(file);
        let is_rust = modules::is_rust_target(&file.target);
        let is_plain = file.file_type == PLAIN_FILE_TYPE;
        let is_placed = is_theme || is_rust || is_plain;
        if !is_placed {
            return Err(format!(
                "`{}` has the {} file `{}`, and this version of cargo ndekoui places theme files, plain files at their target, and Rust files under src/, only",
                item.name, file.file_type, file.target
            ));
        }
    }
    Ok(())
}
