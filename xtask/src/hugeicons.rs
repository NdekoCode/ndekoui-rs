//! Reads the Hugeicons package ndekoui locks. The tarball is checked against
//! the integrity in ndekoui's `pnpm-lock.yaml`, then read in memory, so
//! nothing from it lands on disk.

use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use flate2::read::GzDecoder;
use serde_json::Value;
use sha2::{Digest, Sha512};

pub const PACKAGE: &str = "@hugeicons/core-free-icons";
const MANIFEST: &str = "package/package.json";
const LICENCE: &str = "package/LICENSE.md";
const MIT_TITLE: &str = "MIT License";
const COPYRIGHT_PREFIX: &str = "Copyright ";
const SCRIPT_FOLDER: &str = "package/dist/esm/";
const SCRIPT_EXTENSION: &str = ".js";
const INDEX: &str = "index";
const INTEGRITY_PREFIX: &str = "resolution: {integrity: ";
const SHA512_PREFIX: &str = "sha512-";

/// The version of the package in ndekoui's lockfile, with its integrity.
pub struct Locked {
    pub version: String,
    integrity: String,
}

/// One element of a glyph, with its attributes as Hugeicons writes them.
pub struct Element {
    pub tag: String,
    pub attributes: Vec<(String, String)>,
}

/// The package, read from its tarball.
pub struct Package {
    /// The copyright line of its MIT licence.
    pub copyright: String,
    exports: HashMap<String, String>,
    scripts: HashMap<String, String>,
}

/// Finds the package in ndekoui's lockfile.
pub fn locked(lock: &str) -> Result<Locked, String> {
    let key_prefix = format!("  '{PACKAGE}@");
    let mut found: Option<Locked> = None;
    let mut lines = lock.lines();

    while let Some(line) = lines.next() {
        let Some(key) = line.strip_prefix(&key_prefix) else {
            continue;
        };
        let Some(version) = key.strip_suffix("':") else {
            continue;
        };
        let next = lines.next().unwrap_or_default();
        let Some(integrity) = integrity_of(next) else {
            continue;
        };
        if found.is_some() {
            return Err(format!("ndekoui's lockfile resolves {PACKAGE} twice"));
        }
        found = Some(Locked {
            version: version.to_string(),
            integrity: integrity.to_string(),
        });
    }
    found.ok_or_else(|| format!("ndekoui's lockfile has no resolution for {PACKAGE}"))
}

fn integrity_of(line: &str) -> Option<&str> {
    let trimmed = line.trim();
    let rest = trimmed.strip_prefix(INTEGRITY_PREFIX)?;
    rest.strip_suffix('}')
}

impl Locked {
    /// Where npm serves the tarball of this version.
    pub fn tarball_url(&self) -> String {
        let version = &self.version;
        format!("https://registry.npmjs.org/{PACKAGE}/-/core-free-icons-{version}.tgz")
    }
}

impl Package {
    pub fn open(tarball: &Path, locked: &Locked) -> Result<Self, String> {
        let shown = tarball.display();
        let bytes = fs::read(tarball).map_err(|error| format!("Cannot read {shown}: {error}"))?;
        check_integrity(&bytes, &locked.integrity)?;
        let mut sources = read_sources(&bytes)?;

        let manifest = sources
            .remove(MANIFEST)
            .ok_or("The tarball has no package/package.json")?;
        let version = manifest_version(&manifest)?;
        if version != locked.version {
            let expected = &locked.version;
            return Err(format!(
                "The tarball holds {PACKAGE} {version}, ndekoui locks {expected}"
            ));
        }

        let licence = sources
            .remove(LICENCE)
            .ok_or("The tarball has no package/LICENSE.md")?;
        let copyright = mit_copyright(&licence)?;

        let scripts = scripts_by_stem(sources);
        let index = scripts
            .get(INDEX)
            .ok_or("The tarball has no dist/esm/index.js")?;
        let exports = parse_index(index)?;
        Ok(Self {
            copyright,
            exports,
            scripts,
        })
    }

    /// The elements of the glyph that the package exports as `name`.
    pub fn glyph(&self, name: &str) -> Result<Vec<Element>, String> {
        let stem = self
            .exports
            .get(name)
            .ok_or_else(|| format!("{PACKAGE} does not export {name}"))?;
        let source = self
            .scripts
            .get(stem)
            .ok_or_else(|| format!("{PACKAGE} has no dist/esm/{stem}.js"))?;
        parse_glyph(stem, source)
    }
}

fn check_integrity(bytes: &[u8], integrity: &str) -> Result<(), String> {
    let expected = integrity
        .strip_prefix(SHA512_PREFIX)
        .ok_or_else(|| format!("Unknown integrity in ndekoui's lockfile: {integrity}"))?;
    let digest = Sha512::digest(bytes);
    let actual = STANDARD.encode(digest);
    if actual == expected {
        return Ok(());
    }
    Err(format!(
        "The tarball is not the one ndekoui locks: sha512-{actual}, expected {integrity}"
    ))
}

fn is_wanted(path: &str) -> bool {
    let is_manifest = path == MANIFEST;
    let is_licence = path == LICENCE;
    let is_in_scripts = path.starts_with(SCRIPT_FOLDER);
    let is_script = path.ends_with(SCRIPT_EXTENSION);
    let is_wanted_script = is_in_scripts && is_script;
    is_manifest || is_licence || is_wanted_script
}

/// The copyright line of the package's licence, which must stay MIT for its
/// data to ship in ndekoui-rs.
fn mit_copyright(licence: &str) -> Result<String, String> {
    let mut lines = licence.lines();
    let title = lines.next().map(str::trim);
    if title != Some(MIT_TITLE) {
        return Err(format!(
            "{PACKAGE} is no longer under the MIT licence. Stop and check its new licence."
        ));
    }
    let copyright = lines.find(|line| line.starts_with(COPYRIGHT_PREFIX));
    let copyright = copyright.ok_or("The licence of the package has no copyright line")?;
    Ok(copyright.trim().to_string())
}

fn read_sources(bytes: &[u8]) -> Result<HashMap<String, String>, String> {
    let decoder = GzDecoder::new(bytes);
    let mut archive = tar::Archive::new(decoder);
    let entries = archive
        .entries()
        .map_err(|error| format!("Cannot read the tarball: {error}"))?;
    let mut sources = HashMap::new();

    for entry in entries {
        let mut entry = entry.map_err(|error| format!("Cannot read the tarball: {error}"))?;
        let path = entry
            .path()
            .map_err(|error| format!("A tarball entry has no path: {error}"))?;
        let path = path.to_string_lossy().into_owned();
        if !is_wanted(&path) {
            continue;
        }
        let mut text = String::new();
        entry
            .read_to_string(&mut text)
            .map_err(|error| format!("Cannot read {path}: {error}"))?;
        sources.insert(path, text);
    }
    Ok(sources)
}

fn manifest_version(manifest: &str) -> Result<String, String> {
    let parsed: Value = serde_json::from_str(manifest)
        .map_err(|error| format!("package.json is not valid JSON: {error}"))?;
    let name = parsed["name"].as_str();
    if name != Some(PACKAGE) {
        return Err(format!("The tarball is not {PACKAGE}"));
    }
    let version = parsed["version"]
        .as_str()
        .ok_or("package.json has no version")?;
    Ok(version.to_string())
}

fn scripts_by_stem(sources: HashMap<String, String>) -> HashMap<String, String> {
    let mut scripts = HashMap::new();
    for (path, source) in sources {
        let Some(file) = path.strip_prefix(SCRIPT_FOLDER) else {
            continue;
        };
        let Some(stem) = file.strip_suffix(SCRIPT_EXTENSION) else {
            continue;
        };
        scripts.insert(stem.to_string(), source);
    }
    scripts
}

/// Maps each name `index.js` exports to the file that holds its glyph.
fn parse_index(index: &str) -> Result<HashMap<String, String>, String> {
    let mut exports = HashMap::new();
    for line in index.lines() {
        let is_export = line.starts_with("export ");
        if !is_export {
            continue;
        }
        let (names, stem) =
            parse_index_line(line).ok_or_else(|| format!("Unexpected line in index.js: {line}"))?;
        for name in names {
            let previous = exports.insert(name, stem.clone());
            if previous.is_some() {
                return Err(format!("index.js exports a name twice: {line}"));
            }
        }
    }
    Ok(exports)
}

/// Reads `export { default as A, default as B } from './File.js';`.
fn parse_index_line(line: &str) -> Option<(Vec<String>, String)> {
    let rest = line.strip_prefix("export { ")?;
    let (list, source) = rest.split_once(" } from './")?;
    let stem = source.strip_suffix(".js';")?;
    let mut names = Vec::new();
    for item in list.split(", ") {
        let name = item.strip_prefix("default as ")?;
        names.push(name.to_string());
    }
    Some((names, stem.to_string()))
}

/// Reads a glyph file: `const Name = [`, one element per line, then `];`.
fn parse_glyph(stem: &str, source: &str) -> Result<Vec<Element>, String> {
    let opening = format!("const {stem} = [");
    let mut lines = source.lines();
    let first = lines.next();
    if first != Some(opening.as_str()) {
        return Err(format!(
            "dist/esm/{stem}.js does not start with `{opening}`"
        ));
    }

    let mut elements = Vec::new();
    for line in lines {
        if line == "];" {
            return Ok(elements);
        }
        let element = parse_element(line)
            .ok_or_else(|| format!("Unexpected line in dist/esm/{stem}.js: {line}"))?;
        elements.push(element);
    }
    Err(format!("dist/esm/{stem}.js has no closing `];`"))
}

/// Reads `["path", { d: "M5 14L8.5 17.5", strokeWidth: "1.5", key: "0" }],`.
fn parse_element(line: &str) -> Option<Element> {
    let trimmed = line.trim();
    let without_comma = trimmed.strip_suffix(',').unwrap_or(trimmed);
    let opened = without_comma.strip_prefix("[\"")?;
    let inner = opened.strip_suffix(" }]")?;
    let (tag, attributes_text) = inner.split_once("\", { ")?;
    let attributes = parse_attributes(attributes_text)?;
    Some(Element {
        tag: tag.to_string(),
        attributes,
    })
}

fn parse_attributes(text: &str) -> Option<Vec<(String, String)>> {
    let mut attributes = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let (key, after_key) = rest.split_once(": \"")?;
        let (value, after_value) = after_key.split_once('"')?;
        let is_plain_key = key
            .chars()
            .all(|character| character.is_ascii_alphanumeric());
        let has_escape = value.contains('\\');
        if !is_plain_key || has_escape {
            return None;
        }
        attributes.push((key.to_string(), value.to_string()));
        rest = after_value.strip_prefix(", ").unwrap_or(after_value);
    }
    Some(attributes)
}
