use clap::Args;

use crate::ask;
use crate::crates::{self, Older};
use crate::diff;
use crate::flavour::Flavour;
use crate::gpui;
use crate::install;
use crate::mcp::{self, Entry};
use crate::modules;
use crate::project::Project;
use crate::registries::{self, Registries};
use crate::registry::Item;
use crate::report;
use crate::tailwind;
use crate::writes;
use crate::{ProjectOptions, RegistryOptions, StyleOptions};

/// How many items a question lists.
const SHOWN: usize = 10;
const PLAIN_FILE_TYPE: &str = "registry:file";

#[derive(Args)]
pub struct AddArgs {
    /// Items to add, by name [default: asked in a terminal]
    #[arg(value_name = "ITEM")]
    items: Vec<String>,

    /// Replace the files that differ from the registry, even the ones you changed
    #[arg(long)]
    overwrite: bool,

    /// Show what would be written, and write nothing
    #[arg(long)]
    dry_run: bool,

    /// Show what differs from the project's files, line by line, and write nothing
    #[arg(long)]
    diff: bool,

    #[command(flatten)]
    style: StyleOptions,

    #[command(flatten)]
    registry: RegistryOptions,

    #[command(flatten)]
    project: ProjectOptions,
}

pub fn run(arguments: &AddArgs) -> Result<(), String> {
    let project = Project::open(&arguments.project)?;
    let names = match arguments.items.as_slice() {
        [] => asked_items(arguments, project.flavour)?,
        names => names.to_vec(),
    };
    let mut registries = Registries::open(&arguments.registry, &arguments.project, &project)?;
    let mut items = registries.items_with_needs(&names)?;
    for item in &items {
        check_supported(item)?;
    }
    let theme_files = tailwind::file_names(&items);
    let given = arguments.style.tailwind_input.as_deref();
    let styling = style(&project, given, &mut items, &theme_files)?;
    let all: Vec<&Item> = items.iter().collect();
    let manifest = crates::plan(&project, &all, Older::Keep)?;
    let mut setup = None;
    let is_gpui = project.flavour == Flavour::Gpui;
    if is_gpui {
        let calls = gpui::plan(&project, &items, &names)?;
        setup = Some(calls);
    }
    let origins = report::origins(&items);
    let steps = install::plan(&project.root, items, arguments.overwrite)?;
    let modules = modules::plan(&project.root, &steps)?;

    let flavour = project.flavour.title();
    let place = project.root.display();
    if arguments.diff {
        println!("Plan for the {flavour} project in {place}, nothing written (--diff):");
    } else if arguments.dry_run {
        println!("Plan for the {flavour} project in {place}, nothing written (--dry-run):");
    } else {
        println!("Adding to the {flavour} project in {place}:");
    }
    if let Some(problem) = project.problem()? {
        println!("warning: {problem}");
    }
    report::print_steps(&steps);
    report::print_origins(&origins);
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
    if let Some(setup) = &setup {
        report::print_setup(setup);
    }
    if arguments.diff {
        diff::print_steps(&steps)?;
    }
    if arguments.dry_run || arguments.diff {
        return Ok(());
    }

    writes::all_or_nothing(|writes| {
        install::apply(&steps, writes)?;
        if let Some(styling) = &styling {
            tailwind::apply(&styling.wiring, writes)?;
        }
        crates::apply(&manifest, writes)?;
        modules::apply(&modules, writes)?;
        if let Some(setup) = &setup {
            gpui::apply(setup, writes)?;
        }
        Ok(())
    })?;
    report::print_summary(&steps);
    if let Some(styling) = &styling {
        report::print_wiring_summary(&styling.input, &styling.wiring);
    }
    report::print_crates_summary(&manifest);
    report::print_modules_summary(&modules);
    if let Some(setup) = &setup {
        report::print_setup_summary(setup);
    }
    Ok(())
}

/// Looks items up with the person, when the command names none.
fn asked_items(arguments: &AddArgs, flavour: Flavour) -> Result<Vec<String>, String> {
    if !ask::is_terminal() {
        return Err(
            "Name the items to add, as in `ndekoui add button`. `ndekoui search dialog` finds them."
                .to_string(),
        );
    }
    let registry = registries::chosen(&arguments.registry, &arguments.project, None)?;
    let catalogue = mcp::catalogue_of(flavour, registry.index(flavour)?);
    let mut words = ask::ask("What do you need, in a word or two (date picker, pricing...)? ")?;
    loop {
        let (mut found, total) = mcp::matching(&catalogue.entries, &words);
        found.truncate(SHOWN);
        if found.is_empty() {
            println!("Nothing matches `{words}`.");
            words = ask::ask("Other words: ")?;
            continue;
        }
        for (index, entry) in found.iter().enumerate() {
            println!("  {:>2}  {:<28} {}", index + 1, entry.name, entry.title);
        }
        let hidden = total - found.len();
        if hidden > 0 {
            println!("{hidden} more: add a word to narrow them.");
        }
        words = ask::ask("Numbers of the items to add, or other words: ")?;
        let chosen = numbered(&found, &words);
        if !chosen.is_empty() {
            return Ok(chosen);
        }
    }
}

/// The names behind numbers such as `1 3`. Empty when the answer is anything else.
fn numbered(found: &[&Entry], answer: &str) -> Vec<String> {
    let mut names = Vec::new();
    for word in answer.split([' ', ',']).filter(|word| !word.is_empty()) {
        let number: usize = word.parse().unwrap_or(0);
        let index = number.checked_sub(1);
        let Some(entry) = index.and_then(|index| found.get(index)) else {
            return Vec::new();
        };
        names.push(entry.name.clone());
    }
    names
}

pub struct Styling {
    pub input: tailwind::Input,
    pub wiring: tailwind::Wiring,
}

pub fn style(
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

pub fn check_supported(item: &Item) -> Result<(), String> {
    for file in &item.files {
        let is_theme = tailwind::is_theme_file(file);
        let is_rust = modules::is_rust_target(&file.target);
        let is_plain = file.file_type == PLAIN_FILE_TYPE;
        let is_placed = is_theme || is_rust || is_plain;
        if !is_placed {
            return Err(format!(
                "`{}` has the {} file `{}`, and this version of ndekoui places theme files, plain files at their target, and Rust files under src/, only",
                item.name, file.file_type, file.target
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs;
    use std::path::{Path, PathBuf};

    use serde_json::{Value, json};

    use super::*;

    const REGISTRY: &str = "registry/gpui";
    const MANIFEST: &str = "[package]
name = \"desk\"
version = \"0.1.0\"
edition = \"2024\"

[dependencies]
gpui = \"0.3.0\"
";
    const MAIN: &str = "use gpui::App;

fn open(cx: &mut App) {
    gpui_base::init(cx);
    Theme::apply(cx, Theme::preset(\"rust\", is_dark));
    Root::new(view, window, cx);
}
";
    const EXPECTED_MANIFEST: &str = "[package]
name = \"desk\"
version = \"0.1.0\"
edition = \"2024\"

[dependencies]
gpui = \"0.3.0\"
gpui-base = \"=1.2.0\"
gpui_platform = { version = \"=0.3.0\", features = [\"font-kit\"] }
ndekoui-gpui = { git = \"https://github.com/NdekoCode/ndekoui-rs\", tag = \"v0.2.0\" }
";
    const EXPECTED_MAIN: &str = "mod components;

use gpui::App;

fn open(cx: &mut App) {
    gpui_base::init(cx);
    Theme::apply(cx, Theme::preset(\"indigo\", is_dark));
    Root::new(view, window, cx);
}
";
    const BUTTON: &str = "pub struct Button;\n";
    const DIALOG: &str = "use crate::components::ui::button::Button;\n";

    fn write_file(root: &Path, path: &str, content: &str) {
        let full_path = root.join(path);
        let folder = full_path.parent().unwrap();
        fs::create_dir_all(folder).unwrap();
        fs::write(&full_path, content).unwrap();
    }

    fn write_item(root: &Path, name: &str, item_type: &str, needs: &[&str], extra: Value) {
        let mut addresses = Vec::new();
        for need in needs {
            let address = format!("https://rs.ndekocode.dev/r/rs/gpui/{need}.json");
            addresses.push(address);
        }
        let mut item = json!({
            "name": name,
            "type": item_type,
            "flavour": "gpui",
            "registryDependencies": addresses,
            "files": [],
        });
        let extra = extra.as_object().unwrap().clone();
        item.as_object_mut().unwrap().extend(extra);
        write_file(root, &format!("{REGISTRY}/{name}.json"), &item.to_string());
    }

    fn write_ui_item(root: &Path, name: &str, needs: &[&str], content: &str) {
        let extra = json!({
            "files": [
                {
                    "path": format!("registry/gpui/ui/{name}.rs"),
                    "type": "registry:ui",
                    "target": format!("src/components/ui/{name}.rs"),
                    "sha256": install::sha256_hex(content.as_bytes()),
                    "content": content,
                },
            ],
        });
        write_item(root, name, "registry:ui", needs, extra);
    }

    /// A registry with a dialog that needs a button, beside a project that has neither.
    fn write_sample(name: &str) -> PathBuf {
        let process = std::process::id();
        let folder_name = format!("ndekoui-add-{name}-{process}");
        let root = env::temp_dir().join(folder_name);
        let crates = json!({
            "dependencies": [
                { "name": "gpui", "version": "=0.3.0", "features": [] },
                { "name": "gpui-base", "version": "=1.2.0", "features": [] },
                { "name": "gpui_platform", "version": "=0.3.0", "features": ["font-kit"] },
                { "name": "ndekoui-gpui", "version": "0.2.0", "features": [] },
            ],
        });
        write_item(&root, "theme", "registry:theme", &[], crates);
        write_item(
            &root,
            "theme-indigo",
            "registry:theme",
            &["theme"],
            json!({}),
        );
        write_ui_item(&root, "button", &["theme"], BUTTON);
        write_ui_item(&root, "dialog", &["button"], DIALOG);
        write_file(&root, "desk/Cargo.toml", MANIFEST);
        write_file(&root, "desk/src/main.rs", MAIN);
        root
    }

    fn add(root: &Path, items: &[&str], overwrite: bool) -> Result<(), String> {
        let arguments = AddArgs {
            items: items.iter().map(|item| item.to_string()).collect(),
            overwrite,
            diff: false,
            dry_run: false,
            style: StyleOptions {
                tailwind_input: None,
            },
            registry: RegistryOptions {
                registry: root.join("registry").display().to_string(),
            },
            project: ProjectOptions {
                manifest_path: Some(root.join("desk/Cargo.toml")),
                flavour: None,
            },
        };
        run(&arguments)
    }

    fn read(root: &Path, path: &str) -> String {
        let full_path = root.join("desk").join(path);
        fs::read_to_string(full_path).unwrap_or_default()
    }

    #[test]
    fn adds_a_gpui_item_with_the_one_it_needs() {
        let root = write_sample("needs");
        let result = add(&root, &["dialog", "theme-indigo"], false);
        let manifest = read(&root, "Cargo.toml");
        let main = read(&root, "src/main.rs");
        let components = read(&root, "src/components/mod.rs");
        let ui = read(&root, "src/components/ui/mod.rs");
        let button = read(&root, "src/components/ui/button.rs");
        let dialog = read(&root, "src/components/ui/dialog.rs");
        fs::remove_dir_all(&root).unwrap();

        result.unwrap();
        assert_eq!(manifest, EXPECTED_MANIFEST);
        assert_eq!(main, EXPECTED_MAIN);
        assert_eq!(components, "pub mod ui;\n");
        assert_eq!(ui, "pub mod button;\npub mod dialog;\n");
        assert_eq!(button, BUTTON);
        assert_eq!(dialog, DIALOG);
    }

    #[test]
    fn replaces_a_changed_file_only_when_asked() {
        let root = write_sample("overwrite");
        let changed = "pub struct Button(pub u8);\n";
        write_file(&root, "desk/src/components/ui/button.rs", changed);
        let first = add(&root, &["button"], false);
        let kept = read(&root, "src/components/ui/button.rs");
        let second = add(&root, &["button"], true);
        let replaced = read(&root, "src/components/ui/button.rs");
        fs::remove_dir_all(&root).unwrap();

        first.unwrap();
        second.unwrap();
        assert_eq!(kept, changed);
        assert_eq!(replaced, BUTTON);
    }

    #[test]
    fn puts_the_project_back_when_a_file_cannot_be_written() {
        let root = write_sample("undo");
        let main_path = root.join("desk/src/main.rs");
        let usual = fs::metadata(&main_path).unwrap().permissions();
        let mut locked = usual.clone();
        locked.set_readonly(true);
        fs::set_permissions(&main_path, locked).unwrap();
        let result = add(&root, &["dialog", "theme-indigo"], false);
        fs::set_permissions(&main_path, usual).unwrap();
        let manifest = read(&root, "Cargo.toml");
        let main = read(&root, "src/main.rs");
        let has_components = root.join("desk/src/components").exists();
        fs::remove_dir_all(&root).unwrap();

        let message = result.unwrap_err();
        assert!(message.starts_with("Cannot write src/main.rs"), "{message}");
        assert!(message.ends_with("as it was before."), "{message}");
        assert_eq!(manifest, MANIFEST);
        assert_eq!(main, MAIN);
        assert!(!has_components);
    }

    #[test]
    fn refuses_a_file_that_was_changed_on_the_way() {
        let root = write_sample("sha256");
        let item_path = format!("{REGISTRY}/dialog.json");
        let item = fs::read_to_string(root.join(&item_path)).unwrap();
        let altered = item.replace("use crate::components", "use crate::elsewhere");
        write_file(&root, &item_path, &altered);
        let result = add(&root, &["dialog"], false);
        let manifest = read(&root, "Cargo.toml");
        let has_components = root.join("desk/src/components").exists();
        fs::remove_dir_all(&root).unwrap();

        let message = result.unwrap_err();
        assert!(message.contains("SHA-256"), "{message}");
        assert_eq!(manifest, MANIFEST);
        assert!(!has_components);
    }

    #[test]
    fn refuses_a_file_outside_the_project() {
        let root = write_sample("outside");
        let item_path = format!("{REGISTRY}/dialog.json");
        let item = fs::read_to_string(root.join(&item_path)).unwrap();
        let altered = item.replace("src/components/ui/dialog.rs", "src/../../escaped.rs");
        write_file(&root, &item_path, &altered);
        let result = add(&root, &["dialog"], false);
        let has_escaped = root.join("escaped.rs").exists();
        let manifest = read(&root, "Cargo.toml");
        fs::remove_dir_all(&root).unwrap();

        let message = result.unwrap_err();
        assert!(
            message.contains("not a path inside the project"),
            "{message}"
        );
        assert_eq!(manifest, MANIFEST);
        assert!(!has_escaped);
    }
}
