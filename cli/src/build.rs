use std::fs;
use std::path::{Path, PathBuf};

use clap::Args;
use serde::Serialize;

use crate::counted;
use crate::registry;
use crate::source::{self, SourceRegistry};
use crate::writes;

const INDEX: &str = "index";

#[derive(Args)]
pub struct BuildArgs {
    /// The registry.json to read
    #[arg(default_value = source::FILE, value_name = "FILE")]
    source: PathBuf,

    /// Folder to write the registry in
    #[arg(long, default_value = "public/r", value_name = "FOLDER")]
    out: PathBuf,

    /// Check the registry, and write nothing
    #[arg(long)]
    dry_run: bool,
}

pub fn run(arguments: &BuildArgs) -> Result<(), String> {
    let shown = arguments.source.display().to_string();
    let text = fs::read_to_string(&arguments.source)
        .map_err(|error| format!("Cannot read {shown}: {error}"))?;
    let source = SourceRegistry::parse(&shown, &text)?;
    let root = arguments.source.parent().unwrap_or(Path::new(""));
    let read = |path: &str| registry::read_file(&root.join(path));

    let mut files = Vec::new();
    for item in &source.items {
        let built = item.built(&read)?;
        let name = format!("{}/{}.json", item.flavour.name(), item.name);
        files.push((name, json(&built)?));
    }
    for flavour in source.flavours() {
        let index = source.index(flavour);
        let name = format!("{}/{INDEX}.json", flavour.name());
        files.push((name, json(&index)?));
    }

    let items = counted(source.items.len(), "item", "items");
    if arguments.dry_run {
        println!("{shown} is valid: {items}, nothing written (--dry-run).");
        return Ok(());
    }
    writes::all_or_nothing(|writes| {
        for (name, content) in &files {
            let path = arguments.out.join(name);
            writes.write(&path, name, content)?;
        }
        Ok(())
    })?;
    let place = arguments.out.display();
    println!("{items} written in {place}:");
    for (name, _) in &files {
        println!("  {name}");
    }
    Ok(())
}

fn json<T: Serialize>(value: &T) -> Result<String, String> {
    let text = serde_json::to_string_pretty(value)
        .map_err(|error| format!("Cannot write the registry: {error}"))?;
    Ok(format!("{text}\n"))
}
