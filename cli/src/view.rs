use clap::Args;

use crate::flavour::Flavour;
use crate::project;
use crate::registries::{self, Registries};
use crate::{ProjectOptions, RegistryOptions};

#[derive(Args)]
pub struct ViewArgs {
    /// Item to read
    #[arg(value_name = "ITEM")]
    item: String,

    #[command(flatten)]
    registry: RegistryOptions,

    #[command(flatten)]
    project: ProjectOptions,
}

pub fn run(arguments: &ViewArgs) -> Result<(), String> {
    let flavour = project::chosen_flavour(&arguments.project)?;
    let mut registries = opened(&arguments.registry, &arguments.project, flavour)?;
    let item = registries.item(&arguments.item)?;

    println!("{}: {}", item.name, item.title);
    let has_description = !item.description.is_empty();
    if has_description {
        println!("{}", item.description);
    }
    if let Some(origin) = &item.origin {
        println!("From {origin}");
    }
    print_list("Needs the items:", &item.registry_dependencies);
    let mut crates = Vec::new();
    for need in &item.dependencies {
        let name = need["name"].as_str().unwrap_or_default();
        let version = need["version"].as_str().unwrap_or_default();
        crates.push(format!("{name} {version}"));
    }
    print_list("Needs the crates:", &crates);
    for file in &item.files {
        println!();
        println!("// {}", file.target);
        println!("{}", file.content.trim_end());
    }
    Ok(())
}

fn print_list(title: &str, lines: &[String]) {
    let has_lines = !lines.is_empty();
    if !has_lines {
        return;
    }
    println!("{title}");
    for line in lines {
        println!("  {line}");
    }
}

/// The registries of a command that also works outside a project.
pub fn opened(
    registry: &RegistryOptions,
    project: &ProjectOptions,
    flavour: Flavour,
) -> Result<Registries, String> {
    let chosen = registries::chosen(registry, project, None)?;
    let manifest = project::manifest_path(project, None).ok();
    Registries::with(chosen, flavour, manifest.as_deref())
}
