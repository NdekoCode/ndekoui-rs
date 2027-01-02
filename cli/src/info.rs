use clap::Args;

use crate::crates;
use crate::installed::{self, Copy, State};
use crate::project::Project;
use crate::registries::Registries;
use crate::report;
use crate::settings;
use crate::tailwind;
use crate::{ProjectOptions, RegistryOptions, StyleOptions, counted};

#[derive(Args)]
pub struct InfoArgs {
    #[command(flatten)]
    style: StyleOptions,

    #[command(flatten)]
    registry: RegistryOptions,

    #[command(flatten)]
    project: ProjectOptions,
}

pub fn run(arguments: &InfoArgs) -> Result<(), String> {
    let project = Project::open(&arguments.project)?;
    let given = arguments.style.tailwind_input.as_deref();
    print_line("ndekoui", env!("CARGO_PKG_VERSION"));
    print_line("Project", &project.manifest.display().to_string());
    let asked = project.framework_version()?.unwrap_or_default();
    let framework = format!("{} {asked}", project.flavour.title());
    print_line("Framework", framework.trim_end());
    let own = crates::own_entry(&project)?;
    let entry = own.unwrap_or_else(|| "none yet, `ndekoui init` adds it".to_string());
    print_line("Crate", &entry);
    if let Ok(input) = tailwind::find(&project, given) {
        let place = format!("{}, named by {}", input.target, input.named_by);
        print_line("Tailwind", &place);
    }
    for (name, registry) in settings::read(&project.manifest)? {
        print_line("Registry", &format!("@{name}, {}", registry.address));
    }
    if let Some(problem) = project.problem()? {
        println!("warning: {problem}");
    }

    let mut registries = Registries::open(&arguments.registry, &arguments.project, &project)?;
    let copies = installed::find(&project, &mut registries, given, &[])?;
    let names: Vec<&str> = copies.iter().map(|copy| copy.item.name.as_str()).collect();
    print_line("Items", &format!("{}: {}", names.len(), names.join(", ")));
    print_updates(&project, &copies)?;
    report::print_newer_command(&copies, project.flavour);
    Ok(())
}

fn print_line(label: &str, value: &str) {
    println!("{label:<10} {value}");
}

fn print_updates(project: &Project, copies: &[Copy]) -> Result<(), String> {
    if copies.is_empty() {
        return Ok(());
    }
    let is_old = |copy: &&Copy| copy.has(State::Old, |_| true);
    let old = copies.iter().filter(is_old).count();
    let items = copies.iter().map(|copy| &copy.item).collect::<Vec<_>>();
    let manifest = crates::plan(project, &items, crates::Older::Raise)?;
    if old > 0 {
        let count = counted(old, "item has", "items have");
        println!("{count} a newer version. `ndekoui update` takes it.");
    } else if manifest.raises() {
        println!("The crate has a newer version. `ndekoui update` takes it.");
    } else {
        println!("No newer version to take.");
    }
    Ok(())
}
