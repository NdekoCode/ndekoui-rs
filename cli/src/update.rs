//! Brings the items of a project to the registry's version, and never loses what a person wrote.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use clap::Args;

use crate::add::{self, Styling};
use crate::ask;
use crate::crates::{self, Older};
use crate::diff;
use crate::install::{self, Action, Step};
use crate::installed::{self, Copy, State};
use crate::modules;
use crate::project::Project;
use crate::registries::Registries;
use crate::registry::Item;
use crate::report;
use crate::tailwind;
use crate::writes;
use crate::{ProjectOptions, RegistryOptions, StyleOptions, counted};

#[derive(Args)]
pub struct UpdateArgs {
    /// Items to update, by name [default: each ndekoui item of the project]
    #[arg(value_name = "ITEM")]
    items: Vec<String>,

    /// Replace the files you changed too, when the registry has a newer version
    #[arg(long)]
    overwrite: bool,

    /// Ask nothing: the files you changed stay as they are
    #[arg(long, short)]
    yes: bool,

    /// Show what would be written, and write nothing
    #[arg(long)]
    dry_run: bool,

    /// Show what would change, line by line, and write nothing
    #[arg(long)]
    diff: bool,

    #[command(flatten)]
    style: StyleOptions,

    #[command(flatten)]
    registry: RegistryOptions,

    #[command(flatten)]
    project: ProjectOptions,
}

/// A file that differs from each version that was published, with the registry's content.
struct Changed {
    target: String,
    content: String,
}

pub fn run(arguments: &UpdateArgs) -> Result<(), String> {
    let project = Project::open(&arguments.project)?;
    let mut registries = Registries::open(&arguments.registry, &arguments.project, &project)?;
    let given = arguments.style.tailwind_input.as_deref();
    let copies = installed::find(&project, &mut registries, given, &arguments.items)?;
    let flavour = project.flavour.title();
    let place = project.root.display();
    if copies.is_empty() {
        println!(
            "No ndekoui item in the {flavour} project in {place}. `ndekoui add button` adds one."
        );
        return Ok(());
    }

    let only_shows = arguments.dry_run || arguments.diff;
    if only_shows {
        println!("Plan for the {flavour} project in {place}, nothing written:");
    } else {
        println!("Updating the {flavour} project in {place}:");
    }
    if let Some(problem) = project.problem()? {
        println!("warning: {problem}");
    }
    let has_own = copies.iter().any(|copy| copy.item.origin.is_none());
    if has_own && registries.own_history()?.is_none() {
        println!(
            "warning: the registry does not list its older versions, so an old copy looks like a file you changed."
        );
    }

    let changed = changed_files(&project, &mut registries, given, &copies)?;
    let can_ask = !only_shows && !arguments.yes && ask::is_terminal();
    let mut replaced = BTreeSet::new();
    for file in &changed {
        let mut is_replaced = arguments.overwrite;
        if can_ask && !is_replaced {
            is_replaced = ask_about(&project, file)?;
        }
        if is_replaced {
            replaced.insert(file.target.clone());
        }
    }

    let outdated = outdated_names(&copies, &replaced);
    let mut items = registries.items_with_needs(&outdated)?;
    for item in &items {
        add::check_supported(item)?;
    }
    let origins = report::origins(&items);
    let states = installed::states(&project, &mut registries, given, &mut items)?;
    let styling = new_styling(&project, given, &mut items, &states)?;
    let manifest = manifest_plan(&project, &copies, &items)?;
    let mut steps = install::plan(&project.root, items, false)?;
    for step in &mut steps {
        settle(step, &states, &replaced)?;
    }
    let modules = modules::plan(&project.root, &steps)?;
    steps.retain(|step| step.action.writes());

    report::print_steps(&steps);
    report::print_origins(&origins);
    if let Some(styling) = &styling {
        report::print_wiring(&styling.input, &styling.wiring);
    }
    report::print_raised_crates(&manifest);
    report::print_crates_note(&manifest);
    let has_modules = !modules.files.is_empty();
    if has_modules {
        report::print_modules(&modules);
    }
    let has_changes = !steps.is_empty() || manifest.writes() || has_modules;
    let is_up_to_date = !has_changes && replaced.len() == changed.len();
    if is_up_to_date {
        let count = counted(copies.len(), "item is", "items are");
        println!("{count} up to date.");
    }
    let kept: Vec<&Changed> = changed
        .iter()
        .filter(|file| !replaced.contains(&file.target))
        .collect();
    print_edited(&copies);
    print_kept(&kept);
    let raises_crate = manifest.raises();
    if raises_crate && !kept.is_empty() {
        println!(
            "They were written for the older crate. If one no longer compiles, compare it with the registry's version."
        );
    }
    if arguments.diff {
        diff::print_steps(&steps)?;
        for file in &kept {
            print_diff(&project, file)?;
        }
    }
    let is_partial = !arguments.items.is_empty() && raises_crate;
    if is_partial {
        print_left_behind(&project, &mut registries, given, &outdated)?;
    }
    report::print_newer_command(&copies, project.flavour);
    if only_shows || !has_changes {
        return Ok(());
    }
    if can_ask {
        let is_wanted = ask::confirm("Write these changes?", true)?;
        if !is_wanted {
            println!("Nothing was written.");
            return Ok(());
        }
    }

    writes::all_or_nothing(|writes| {
        install::apply(&steps, writes)?;
        if let Some(styling) = &styling {
            tailwind::apply(&styling.wiring, writes)?;
        }
        crates::apply(&manifest, writes)?;
        modules::apply(&modules, writes)
    })?;
    report::print_summary(&steps);
    report::print_crates_summary(&manifest);
    report::print_modules_summary(&modules);
    Ok(())
}

fn changed_files(
    project: &Project,
    registries: &mut Registries,
    given: Option<&str>,
    copies: &[Copy],
) -> Result<Vec<Changed>, String> {
    let mut changed = Vec::new();
    let mut seen = BTreeSet::new();
    for copy in copies {
        let has_new = copy.has(State::Changed, |target| !seen.contains(target));
        if !has_new {
            continue;
        }
        // The index has no content, and only these items need theirs.
        let mut full = vec![registries.item(&copy.written)?];
        let states = installed::states(project, registries, given, &mut full)?;
        let files = full.into_iter().flat_map(|item| item.files);
        for file in files {
            let is_changed = states.get(&file.target) == Some(&State::Changed);
            let is_new = is_changed && seen.insert(file.target.clone());
            if is_new {
                changed.push(Changed {
                    target: file.target,
                    content: file.content,
                });
            }
        }
    }
    Ok(changed)
}

fn ask_about(project: &Project, file: &Changed) -> Result<bool, String> {
    print_diff(project, file)?;
    let target = &file.target;
    println!("{target} is none of the versions ndekoui published, so it may hold your changes.");
    ask::confirm("Replace it, and lose them?", false)
}

fn print_diff(project: &Project, file: &Changed) -> Result<(), String> {
    let path = project.root.join(&file.target);
    let before = install::read_text(&path, &file.target)?.unwrap_or_default();
    println!();
    diff::print(&file.target, &before, &file.content);
    Ok(())
}

/// The items with a file to replace.
fn outdated_names(copies: &[Copy], replaced: &BTreeSet<String>) -> Vec<String> {
    let mut names = Vec::new();
    for copy in copies {
        let has_old = copy.has(State::Old, |_| true);
        let has_replaced = copy.has(State::Changed, |target| replaced.contains(target));
        if has_old || has_replaced {
            names.push(copy.written.clone());
        }
    }
    names
}

/// The lines of the stylesheets that arrive with this update. A person may have removed the others.
fn new_styling(
    project: &Project,
    given: Option<&str>,
    items: &mut [Item],
    states: &BTreeMap<String, State>,
) -> Result<Option<Styling>, String> {
    let mut new_files = Vec::new();
    for item in items.iter() {
        for file in &item.files {
            let is_missing = states.get(&file.target) == Some(&State::Missing);
            if tailwind::is_theme_file(file) && is_missing {
                new_files.extend(tailwind::file_name(file));
            }
        }
    }
    add::style(project, given, items, &new_files)
}

/// The crates of each item of the project, since one tag serves them all.
fn manifest_plan(
    project: &Project,
    copies: &[Copy],
    items: &[Item],
) -> Result<crates::ManifestPlan, String> {
    let installed = copies.iter().map(|copy| &copy.item);
    let all: Vec<&Item> = installed.chain(items).collect();
    crates::plan(project, &all, Older::Raise)
}

fn settle(
    step: &mut Step,
    states: &BTreeMap<String, State>,
    replaced: &BTreeSet<String>,
) -> Result<(), String> {
    let is_different = step.action == Action::Keep;
    if !is_different {
        return Ok(());
    }
    let state = states.get(&step.target);
    if state == Some(&State::Current) {
        step.action = Action::Same;
        return Ok(());
    }
    let is_old = state == Some(&State::Old);
    let is_replaced = is_old || replaced.contains(&step.target);
    if !is_replaced {
        return Ok(());
    }
    let before =
        fs::read(&step.path).map_err(|error| format!("Cannot read {}: {error}", step.target))?;
    let newline = tailwind::newline_of(&String::from_utf8_lossy(&before));
    step.content = crates::with_newline(&step.content, newline);
    step.action = Action::Replace;
    Ok(())
}

/// The files a person changed while the registry kept the same version: there is nothing to take.
fn print_edited(copies: &[Copy]) {
    let edited: BTreeSet<&str> = copies
        .iter()
        .flat_map(|copy| copy.targets(State::Edited))
        .collect();
    if edited.is_empty() {
        return;
    }
    println!("You changed these files, and the registry has nothing newer for them:");
    for target in edited {
        println!("  {target}");
    }
}

/// One tag serves every item, so raising it for one leaves the others on code for the older crate.
fn print_left_behind(
    project: &Project,
    registries: &mut Registries,
    given: Option<&str>,
    updated: &[String],
) -> Result<(), String> {
    // The index of another registry may not list its files: there is then nothing to say.
    let Ok(copies) = installed::find(project, registries, given, &[]) else {
        return Ok(());
    };
    let left: Vec<&str> = copies
        .iter()
        .filter(|copy| copy.has(State::Old, |_| true) && !updated.contains(&copy.written))
        .map(|copy| copy.written.as_str())
        .collect();
    if left.is_empty() {
        return Ok(());
    }
    println!(
        "The crate serves every item, and these still have an older version: {}. `ndekoui update` takes them too.",
        left.join(", ")
    );
    Ok(())
}

fn print_kept(kept: &[&Changed]) {
    if kept.is_empty() {
        return;
    }
    println!(
        "These files are none of the versions ndekoui published. They may hold your changes, and stay:"
    );
    for file in kept {
        println!("  {}", file.target);
    }
    println!(
        "`ndekoui update --diff` shows the differences, and --overwrite takes the registry's version."
    );
}
