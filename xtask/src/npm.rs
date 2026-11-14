//! Reads an npm package ndekoui locks. The tarball is checked against the
//! integrity in ndekoui's `pnpm-lock.yaml`, then read in memory, so nothing
//! from it lands on disk.

use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use flate2::read::GzDecoder;
use serde_json::Value;
use sha2::{Digest, Sha512};

const MANIFEST: &str = "package/package.json";
const LICENCE: &str = "package/LICENSE.md";
const MIT_TITLE: &str = "MIT License";
const COPYRIGHT_PREFIX: &str = "Copyright ";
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

/// Finds a package in ndekoui's lockfile.
pub fn locked(lock: &str, package: &'static str) -> Result<Locked, String> {
    let quoted_prefix = format!("  '{package}@");
    let plain_prefix = format!("  {package}@");
    let mut found: Option<Locked> = None;
    let mut lines = lock.lines();

    while let Some(line) = lines.next() {
        let Some(version) = version_in_key(line, &quoted_prefix, &plain_prefix) else {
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

/// The version in the key of a package: `  '@scope/name@1.0.0':` when the
/// name needs quotes, `  name@1.0.0:` otherwise.
fn version_in_key<'a>(line: &'a str, quoted_prefix: &str, plain_prefix: &str) -> Option<&'a str> {
    if let Some(key) = line.strip_prefix(quoted_prefix) {
        return key.strip_suffix("':");
    }
    let key = line.strip_prefix(plain_prefix)?;
    key.strip_suffix(':')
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
