use std::fs;
use std::path::{Path, PathBuf};

use crate::build_registry::sha256_hex;
use crate::site_pages;
use crate::workspace;

const USAGE: &str = "Usage: cargo xtask build-site --leptos <built gallery> --dioxus <built gallery> --gpui <built pages> --out <new folder>";

const PAGE: &str = "gallery/dioxus/index.html";
const PAGE_STYLE: &str = "    <link rel=\"stylesheet\" href=\"/tailwind.css\" />\n";
const LOADER: &str = "gallery/shared/framework.js";
const ICON: &str = "gallery/dioxus/icon.svg";
const SHARE_IMAGE: &str = "gallery/shared/share.jpg";
const ITEM_PUBLIC_FILES: &str = "registry/files/public";
const PUBLIC_FILES: &str = "gallery/dioxus/public";
const REGISTRY: &str = "dist/r";
const GPUI_PAGE: &str = "gpui/gallery/index.html";
const GPUI_EXAMPLES: &str = "gpui/gallery/src/docs";
const FRAMEWORKS: [&str; 2] = ["leptos", "dioxus"];
const LEPTOS_VERSION: &str = "LEPTOS_VERSION";
const DIOXUS_VERSION: &str = "DIOXUS_VERSION";
const GPUI_VERSION: &str = "GPUI_VERSION";
const VERSION_LENGTH: usize = 12;

#[derive(Default)]
struct Options {
    leptos: Option<PathBuf>,
    dioxus: Option<PathBuf>,
    gpui: Option<PathBuf>,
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
            "--gpui" => options.gpui = value,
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

fn paths_in(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let unreadable = |error| format!("Cannot read {}: {error}", folder.display());
    let entries = fs::read_dir(folder).map_err(unreadable)?;
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(unreadable)?;
        paths.push(entry.path());
    }
    paths.sort();
    Ok(paths)
}

fn copy_folder(from: &Path, to: &Path) -> Result<(), String> {
    create_folder(to)?;
    for source in paths_in(from)? {
        let name = source.file_name().unwrap_or_default();
        let target = to.join(name);
        if source.is_dir() {
            copy_folder(&source, &target)?;
        } else {
            copy_file(&source, &target)?;
        }
    }
    Ok(())
}

fn fingerprint_of(folder: &Path) -> Result<String, String> {
    let mut lines = String::new();
    for path in paths_in(folder)? {
        let fingerprint = if path.is_dir() {
            fingerprint_of(&path)?
        } else {
            let bytes = fs::read(&path)
                .map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
            sha256_hex(&bytes)
        };
        let name = path.file_name().unwrap_or_default();
        let line = format!("{} {fingerprint}\n", name.display());
        lines.push_str(&line);
    }
    Ok(sha256_hex(lines.as_bytes()))
}

// NOTE: The names of the files never change, and a program only works with the
// parts cut from it. A folder named after everything it holds keeps a browser
// from mixing two builds, and lets it keep the files for good.
fn copy_build(build: &Path, folder: &Path) -> Result<String, String> {
    let mut version = fingerprint_of(build)?;
    version.truncate(VERSION_LENGTH);
    copy_folder(build, &folder.join(&version))?;
    Ok(version)
}

fn site_page(root: &Path, leptos_version: &str, dioxus_version: &str) -> Result<String, String> {
    let read = |path: &str| {
        fs::read_to_string(root.join(path)).map_err(|error| format!("Cannot read {path}: {error}"))
    };
    let page = read(PAGE)?;
    let loader = read(LOADER)?;
    let has_style = page.contains(PAGE_STYLE);
    if !has_style {
        return Err(format!("{PAGE} no longer has its stylesheet's line"));
    }
    let has_versions = loader.contains(LEPTOS_VERSION) && loader.contains(DIOXUS_VERSION);
    if !has_versions {
        return Err(format!("{LOADER} no longer names each build's version"));
    }
    let loader = loader.replace(LEPTOS_VERSION, leptos_version);
    let loader = loader.replace(DIOXUS_VERSION, dioxus_version);
    let script = format!("    <script>\n{loader}    </script>\n");
    Ok(page.replace(PAGE_STYLE, &script))
}

// NOTE: The page keeps its address, the programs it loads are in the folder of their version.
fn write_gpui_page(root: &Path, folder: &Path, version: &str) -> Result<(), String> {
    let page = fs::read_to_string(root.join(GPUI_PAGE))
        .map_err(|error| format!("Cannot read {GPUI_PAGE}: {error}"))?;
    let page = page.replace(GPUI_VERSION, version);
    let path = folder.join("index.html");
    fs::write(&path, page).map_err(|error| format!("Cannot write {}: {error}", path.display()))
}

pub fn run(arguments: &[String]) -> Result<(), String> {
    let options = options_in(arguments)?;
    let leptos = options.leptos.ok_or(USAGE)?;
    let dioxus = options.dioxus.ok_or(USAGE)?;
    let gpui = options.gpui.ok_or(USAGE)?;
    let out = options.out.ok_or(USAGE)?;
    if out.exists() {
        return Err(format!("{} already exists", out.display()));
    }
    let root = workspace::root()?;
    create_folder(&out)?;
    let leptos_version = copy_build(&leptos, &out.join("leptos"))?;
    let dioxus_version = copy_build(&dioxus, &out.join("dioxus"))?;
    let gpui_folder = out.join("gpui");
    let gpui_version = copy_build(&gpui, &gpui_folder)?;
    write_gpui_page(&root, &gpui_folder, &gpui_version)?;
    // NOTE: The site's own version of a picture replaces the one the items bring.
    copy_folder(&root.join(ITEM_PUBLIC_FILES), &out)?;
    copy_folder(&root.join(PUBLIC_FILES), &out)?;
    copy_file(&root.join(ICON), &out.join("icon.svg"))?;
    copy_file(&root.join(SHARE_IMAGE), &out.join("share.jpg"))?;
    copy_folder(&root.join(REGISTRY), &out.join("r"))?;
    for framework in FRAMEWORKS {
        let code = out.join("code").join(framework);
        let examples = root.join("gallery").join(framework).join("src/docs");
        let core = root.join("registry").join(framework).join("core");
        copy_folder(&examples, &code.join("docs"))?;
        copy_folder(&core, &code.join("core"))?;
    }
    copy_folder(&root.join(GPUI_EXAMPLES), &out.join("code/gpui/docs"))?;
    let page = site_page(&root, &leptos_version, &dioxus_version)?;
    let version_folders = [
        format!("/leptos/{leptos_version}"),
        format!("/dioxus/{dioxus_version}"),
        format!("/gpui/{gpui_version}"),
    ];
    site_pages::write_all(&root, &out, &page, &version_folders)?;
    println!("The site is in {}", out.display());
    Ok(())
}
