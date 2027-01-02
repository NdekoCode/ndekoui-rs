use crate::connect::{Connection, Edit};
use crate::counted;
use crate::crates::{self, CRATES_REPOSITORY, CrateAction, ManifestPlan};
use crate::flavour::Flavour;
use crate::gpui::Setup;
use crate::install::{Action, Step};
use crate::installed::Copy;
use crate::launcher;
use crate::modules::ModulePlan;
use crate::registry::Item;
use crate::tailwind::{Input, Wiring};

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

/// The items that do not come from ndekoui, each with its registry.
pub fn origins(items: &[Item]) -> Vec<String> {
    let mut lines = Vec::new();
    for item in items {
        if let Some(origin) = &item.origin {
            let line = format!("{} from {origin}", item.name);
            lines.push(line);
        }
    }
    lines
}

pub fn print_origins(origins: &[String]) {
    let has_origins = !origins.is_empty();
    if !has_origins {
        return;
    }
    println!("Not from ndekoui, so read their code before you run it:");
    for origin in origins {
        println!("  {origin}");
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
    let has_files = !steps.is_empty();
    if !has_files {
        return;
    }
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

pub fn print_edits(edits: &[Edit]) {
    for edit in edits {
        let target = &edit.target;
        if edit.is_new {
            println!("{target}, a new file:");
        } else {
            println!("{target}:");
        }
        for line in &edit.added {
            println!("  {:<7}  {line}", "add");
        }
    }
}

pub fn print_missing_call(connection: &Connection) {
    let Some(call) = &connection.missing_call else {
        return;
    };
    println!(
        "The app does not load its stylesheet yet. Add this line where it draws its first component:"
    );
    println!("  {call}");
}

pub fn print_wiring(input: &Input, wiring: &Wiring) {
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

pub fn print_presets_note(input: &Input, wiring: &Wiring) {
    let count = wiring.presets.len();
    let has_several = count > 1;
    if !has_several {
        return;
    }
    let order = in_order(&wiring.presets);
    let target = &input.target;
    println!(
        "{target} imports more than one preset: {order}. Where two presets set the same colour, the last one wins. Remove the import of each preset you no longer use."
    );
}

fn in_order(names: &[String]) -> String {
    let Some((last, earlier)) = names.split_last() else {
        return String::new();
    };
    let listed = earlier.join(", ");
    format!("{listed}, then {last}")
}

pub fn print_crates(manifest: &ManifestPlan) {
    let has_steps = !manifest.steps.is_empty();
    if !has_steps {
        return;
    }
    println!("{}:", manifest.name);
    for step in &manifest.steps {
        let label = step.action.label();
        println!("  {label:<7}  {}", step.entry);
    }
}

pub fn print_crates_note(manifest: &ManifestPlan) {
    for step in &manifest.steps {
        let is_kept = step.action == CrateAction::Keep;
        if !is_kept {
            continue;
        }
        println!(
            "keep: {} already names {}, and stays as it is. The items were written for {}.",
            manifest.name, step.name, step.wanted
        );
        if step.is_older {
            println!("`ndekoui update` raises it, with the items you already have.");
        }
    }
}

/// What an update changes in Cargo.toml.
pub fn print_raised_crates(manifest: &ManifestPlan) {
    if !manifest.writes() {
        return;
    }
    println!("{}:", manifest.name);
    for step in &manifest.steps {
        let is_written = matches!(step.action, CrateAction::Add | CrateAction::Raise);
        if is_written {
            println!("  {:<7}  {}", step.action.label(), step.entry);
        }
    }
}

/// The items name the version they came out with, which is the command's too.
pub fn newer_command(copies: &[Copy], flavour: Flavour) -> Option<String> {
    let dependencies = copies.iter().flat_map(|copy| &copy.item.dependencies);
    let mut versions = dependencies
        .filter(|need| need["name"] == flavour.crate_name())
        .filter_map(|need| need["version"].as_str());
    let released = versions.next()?;
    let is_newer = crates::is_before(env!("CARGO_PKG_VERSION"), released);
    is_newer.then(|| released.to_string())
}

pub fn print_newer_command(copies: &[Copy], flavour: Flavour) {
    if let Some(version) = newer_command(copies, flavour) {
        println!(
            "ndekoui {version} is out, and you run {}. `{}` takes it.",
            env!("CARGO_PKG_VERSION"),
            launcher::latest()
        );
    }
}

pub fn print_modules(modules: &ModulePlan) {
    if !modules.has_rust_files {
        return;
    }
    let has_files = !modules.files.is_empty();
    if !has_files {
        println!("`mod` lines: nothing to add.");
        return;
    }
    for file in &modules.files {
        let target = &file.target;
        if file.is_new {
            println!("{target}, a new file:");
        } else {
            println!("{target}:");
        }
        for line in &file.added {
            println!("  {:<7}  {line}", "add");
        }
    }
}

pub fn print_modules_summary(modules: &ModulePlan) {
    let mut count = 0;
    for file in &modules.files {
        count += file.added.len();
    }
    if count == 0 {
        return;
    }
    let lines = counted(count, "`mod` line", "`mod` lines");
    let files = counted(modules.files.len(), "file", "files");
    println!("{lines} written, in {files}.");
}

pub fn print_crates_summary(manifest: &ManifestPlan) {
    for step in &manifest.steps {
        if step.action == CrateAction::Raise {
            println!("{} raised in {}.", step.name, manifest.name);
        }
    }
    let added = manifest.added();
    if added == 0 {
        return;
    }
    let crates = counted(added, "crate", "crates");
    println!("{crates} added to {}.", manifest.name);
}

pub fn print_wiring_summary(input: &Input, wiring: &Wiring) {
    let count = wiring.added.len();
    if count == 0 {
        return;
    }
    let lines = counted(count, "line", "lines");
    let target = &input.target;
    if wiring.is_new {
        println!("{target} created.");
    } else {
        println!("{lines} added to {target}.");
    }
    if wiring.adds_dark_variant() {
        println!(
            "`dark:` classes now follow the `dark` class on <html>, as the theme's dark colours do. The starters set it from the system's light or dark setting."
        );
    }
}

pub fn print_setup(setup: &Setup) {
    let target = &setup.target;
    if let Some(preset) = &setup.preset {
        println!("{target}:");
        println!("  {:<7}  Theme::preset(\"{preset}\", ..)", "set");
    }
    let is_complete = setup.to_add.is_empty();
    if is_complete {
        return;
    }
    println!(
        "A GPUI app needs these calls, and {target} does not make them. Unless another file does, add:"
    );
    let mut widest = 0;
    for call in &setup.to_add {
        widest = widest.max(call.place.len());
    }
    for call in &setup.to_add {
        println!("  {:<widest$}  {}", call.place, call.line);
    }
    println!("The GPUI starter has them in place: {CRATES_REPOSITORY}/tree/main/starters/gpui");
}

pub fn print_setup_summary(setup: &Setup) {
    if let Some(preset) = &setup.preset {
        println!("{} now takes the {preset} preset.", setup.target);
    }
}
