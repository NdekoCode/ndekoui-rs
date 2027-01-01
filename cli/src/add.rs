use clap::Args;

use crate::crates;
use crate::flavour::Flavour;
use crate::gpui;
use crate::install;
use crate::modules;
use crate::project::Project;
use crate::registry::{Item, Registry};
use crate::report;
use crate::tailwind;
use crate::{ProjectOptions, RegistryOptions, StyleOptions};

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
    let mut setup = None;
    let is_gpui = project.flavour == Flavour::Gpui;
    if is_gpui {
        let calls = gpui::plan(&project, &items, &arguments.items)?;
        setup = Some(calls);
    }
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
    if let Some(setup) = &setup {
        report::print_setup(setup);
    }
    if arguments.dry_run {
        return Ok(());
    }

    install::apply(&steps)?;
    if let Some(styling) = &styling {
        tailwind::apply(&styling.wiring)?;
    }
    crates::apply(&manifest)?;
    modules::apply(&modules)?;
    if let Some(setup) = &setup {
        gpui::apply(setup)?;
    }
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

struct Styling {
    input: tailwind::Input,
    wiring: tailwind::Wiring,
}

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
    use std::path::Path;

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

    #[test]
    fn adds_a_gpui_item_with_the_one_it_needs() {
        let process = std::process::id();
        let folder_name = format!("ndekoui-add-gpui-{process}");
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

        let arguments = AddArgs {
            items: vec!["dialog".to_string(), "theme-indigo".to_string()],
            overwrite: false,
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
        let result = run(&arguments);
        let project = root.join("desk");
        let read = |path: &str| fs::read_to_string(project.join(path)).unwrap_or_default();
        let manifest = read("Cargo.toml");
        let main = read("src/main.rs");
        let components = read("src/components/mod.rs");
        let ui = read("src/components/ui/mod.rs");
        let button = read("src/components/ui/button.rs");
        let dialog = read("src/components/ui/dialog.rs");
        fs::remove_dir_all(&root).unwrap();

        result.unwrap();
        assert_eq!(manifest, EXPECTED_MANIFEST);
        assert_eq!(main, EXPECTED_MAIN);
        assert_eq!(components, "pub mod ui;\n");
        assert_eq!(ui, "pub mod button;\npub mod dialog;\n");
        assert_eq!(button, BUTTON);
        assert_eq!(dialog, DIALOG);
    }
}
