//! `cargo xtask build-site` puts the two galleries under one address. The
//! site has the same pages in Leptos and in Dioxus, and its page starts the
//! build of the framework the visitor chose (`gallery/shared/framework.js`).
//! The task takes the two built galleries and adds what both show: the
//! registry, which the code windows read and `cargo ndekoui` can install
//! from, and the Rust files of the documentation.

use std::fs;
use std::path::{Path, PathBuf};

use crate::workspace;

const USAGE: &str = "Usage: cargo xtask build-site --leptos <built gallery> --dioxus <built gallery> --out <new folder>";

/// The page both builds start from.
const PAGE: &str = "gallery/dioxus/index.html";
const PAGE_STYLE: &str = "    <link rel=\"stylesheet\" href=\"/tailwind.css\" />\n";
const LOADER: &str = "gallery/shared/framework.js";
const ICON: &str = "gallery/dioxus/icon.svg";
const PUBLIC_FILES: &str = "gallery/dioxus/public";
const REGISTRY: &str = "dist/r";
const FRAMEWORKS: [&str; 2] = ["leptos", "dioxus"];

#[derive(Default)]
struct Options {
    leptos: Option<PathBuf>,
    dioxus: Option<PathBuf>,
    out: Option<PathBuf>,
}

fn options_in(arguments: &[String]) -> Result<Options, String> {
    let mut options = Options::default();
    let mut rest = arguments.iter();
    while let Some(name) = rest.next() {
        let value = rest.next().ok_or(USAGE)?;
        let value = Some(PathBuf::from(value));
        match name.as_str() {
            "--leptos" => options.leptos = value,
            "--dioxus" => options.dioxus = value,
            "--out" => options.out = value,
            _ => return Err(format!("Unknown option: {name}\n{USAGE}")),
        }
    }
    Ok(options)
}

fn copy_file(from: &Path, to: &Path) -> Result<(), String> {
    fs::copy(from, to).map_err(|error| format!("Cannot copy {}: {error}", from.display()))?;
    Ok(())
}

fn create_folder(folder: &Path) -> Result<(), String> {
    fs::create_dir_all(folder)
        .map_err(|error| format!("Cannot create {}: {error}", folder.display()))
}

fn copy_folder(from: &Path, to: &Path) -> Result<(), String> {
    create_folder(to)?;
    let unreadable = |error| format!("Cannot read {}: {error}", from.display());
    let entries = fs::read_dir(from).map_err(unreadable)?;
    for entry in entries {
        let entry = entry.map_err(unreadable)?;
        let source = entry.path();
        let target = to.join(entry.file_name());
        if source.is_dir() {
            copy_folder(&source, &target)?;
        } else {
            copy_file(&source, &target)?;
        }
    }
    Ok(())
}

/// The gallery's page, with the script that picks a build in place of its
/// stylesheet.
fn site_page(root: &Path) -> Result<String, String> {
    let read = |path: &str| {
        fs::read_to_string(root.join(path)).map_err(|error| format!("Cannot read {path}: {error}"))
    };
    let page = read(PAGE)?;
    let loader = read(LOADER)?;
    let has_style = page.contains(PAGE_STYLE);
    if !has_style {
        return Err(format!("{PAGE} no longer has its stylesheet's line"));
    }
    let script = format!("    <script>\n{loader}    </script>\n");
    Ok(page.replace(PAGE_STYLE, &script))
}

pub fn run(arguments: &[String]) -> Result<(), String> {
    let options = options_in(arguments)?;
    let leptos = options.leptos.ok_or(USAGE)?;
    let dioxus = options.dioxus.ok_or(USAGE)?;
    let out = options.out.ok_or(USAGE)?;
    if out.exists() {
        return Err(format!("{} already exists", out.display()));
    }
    let root = workspace::root()?;
    create_folder(&out)?;
    copy_folder(&leptos, &out.join("leptos"))?;
    copy_folder(&dioxus, &out.join("dioxus"))?;
    copy_folder(&root.join(PUBLIC_FILES), &out)?;
    copy_file(&root.join(ICON), &out.join("icon.svg"))?;
    copy_folder(&root.join(REGISTRY), &out.join("r"))?;
    for framework in FRAMEWORKS {
        let code = out.join("code").join(framework);
        let examples = root.join("gallery").join(framework).join("src/docs");
        let core = root.join("registry").join(framework).join("core");
        copy_folder(&examples, &code.join("docs"))?;
        copy_folder(&core, &code.join("core"))?;
    }
    let page = site_page(&root)?;
    fs::write(out.join("index.html"), page)
        .map_err(|error| format!("Cannot write the site's page: {error}"))?;
    println!("The site is in {}", out.display());
    Ok(())
}
