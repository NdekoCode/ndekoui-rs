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

/// The version of a package in ndekoui's lockfile, with its integrity.
pub struct Locked {
    pub package: &'static str,
    pub version: String,
    integrity: String,
}

/// The files of a package's tarball, with the copyright line of its MIT
/// licence.
pub struct Tarball {
    pub copyright: String,
    pub files: HashMap<String, String>,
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

/// Finds a package in ndekoui's lockfile.
pub fn locked(lock: &str, package: &'static str) -> Result<Locked, String> {
    let key_prefix = format!("  '{package}@");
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
            return Err(format!("ndekoui's lockfile resolves {package} twice"));
        }
        found = Some(Locked {
            package,
            version: version.to_string(),
            integrity: integrity.to_string(),
        });
    }
    found.ok_or_else(|| format!("ndekoui's lockfile has no resolution for {package}"))
}

fn integrity_of(line: &str) -> Option<&str> {
    let trimmed = line.trim();
    let rest = trimmed.strip_prefix(INTEGRITY_PREFIX)?;
    rest.strip_suffix('}')
}

impl Locked {
    /// Where npm serves the tarball of this version. A scoped package names
    /// its tarball without its scope.
    pub fn tarball_url(&self) -> String {
        let package = self.package;
        let mut segments = package.rsplit('/');
        let file_stem = segments.next().unwrap_or(package);
        let version = &self.version;
        format!("https://registry.npmjs.org/{package}/-/{file_stem}-{version}.tgz")
    }

    /// Reads the tarball, checked against the lockfile, and keeps the files
    /// `is_wanted` accepts.
    pub fn open(&self, tarball: &Path, is_wanted: fn(&str) -> bool) -> Result<Tarball, String> {
        let shown = tarball.display();
        let bytes = fs::read(tarball).map_err(|error| format!("Cannot read {shown}: {error}"))?;
        check_integrity(&bytes, &self.integrity)?;
        let mut files = read_files(&bytes, is_wanted)?;

        let package = self.package;
        let manifest = files
            .remove(MANIFEST)
            .ok_or("The tarball has no package/package.json")?;
        let version = manifest_version(&manifest, package)?;
        if version != self.version {
            let expected = &self.version;
            return Err(format!(
                "The tarball holds {package} {version}, ndekoui locks {expected}"
            ));
        }

        let licence = files
            .remove(LICENCE)
            .ok_or("The tarball has no package/LICENSE.md")?;
        let copyright = mit_copyright(&licence, package)?;
        Ok(Tarball { copyright, files })
    }
}

impl Package {
    pub fn open(tarball: &Path, locked: &Locked) -> Result<Self, String> {
        let Tarball { copyright, files } = locked.open(tarball, is_script)?;
        let scripts = scripts_by_stem(files);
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

fn is_script(path: &str) -> bool {
    let is_in_scripts = path.starts_with(SCRIPT_FOLDER);
    let is_script_file = path.ends_with(SCRIPT_EXTENSION);
    is_in_scripts && is_script_file
}

/// The copyright line of the package's licence, which must stay MIT for its
/// data to ship in ndekoui-rs.
fn mit_copyright(licence: &str, package: &str) -> Result<String, String> {
    let mut lines = licence.lines();
    let title = lines.next().map(str::trim);
    if title != Some(MIT_TITLE) {
        return Err(format!(
            "{package} is no longer under the MIT licence. Stop and check its new licence."
        ));
    }
    let copyright = lines.find(|line| line.starts_with(COPYRIGHT_PREFIX));
    let copyright = copyright.ok_or("The licence of the package has no copyright line")?;
    Ok(copyright.trim().to_string())
}

/// The manifest, the licence and the files `is_wanted` accepts.
fn read_files(
    bytes: &[u8],
    is_wanted: fn(&str) -> bool,
) -> Result<HashMap<String, String>, String> {
    let decoder = GzDecoder::new(bytes);
    let mut archive = tar::Archive::new(decoder);
    let entries = archive
        .entries()
        .map_err(|error| format!("Cannot read the tarball: {error}"))?;
    let mut files = HashMap::new();

    for entry in entries {
        let mut entry = entry.map_err(|error| format!("Cannot read the tarball: {error}"))?;
        let path = entry
            .path()
            .map_err(|error| format!("A tarball entry has no path: {error}"))?;
        let path = path.to_string_lossy().into_owned();
        let is_manifest = path == MANIFEST;
        let is_licence = path == LICENCE;
        let is_kept = is_manifest || is_licence || is_wanted(&path);
        if !is_kept {
            continue;
        }
        let mut text = String::new();
        entry
            .read_to_string(&mut text)
            .map_err(|error| format!("Cannot read {path}: {error}"))?;
        files.insert(path, text);
    }
    Ok(files)
}

fn manifest_version(manifest: &str, package: &str) -> Result<String, String> {
    let parsed: Value = serde_json::from_str(manifest)
        .map_err(|error| format!("package.json is not valid JSON: {error}"))?;
    let name = parsed["name"].as_str();
    if name != Some(package) {
        return Err(format!("The tarball is not {package}"));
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
