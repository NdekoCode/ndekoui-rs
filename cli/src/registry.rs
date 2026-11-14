//! The registry: one folder per flavour, each with a JSON file per item and
//! an `index.json`, as `cargo xtask build-registry` writes them. It is read
//! from an address that serves those files, or from a folder on this machine.

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use ureq::Agent;
use ureq::http::Uri;

use crate::flavour::Flavour;

/// Where the public registry serves the items of each flavour. An item names
/// the items it needs by this address, and any registry serves them from its
/// own flavour folder.
pub const PUBLIC_ADDRESS: &str = "https://ui.ndekocode.dev/r/rs/";
const SECURE_SCHEME: &str = "https://";
const PLAIN_SCHEME: &str = "http://";
const RESERVED_NAME: &str = "index";
const INDEX: &str = "index.json";
const TIMEOUT: Duration = Duration::from_secs(30);
const USER_AGENT: &str = concat!("cargo-ndekoui/", env!("CARGO_PKG_VERSION"));

pub struct Registry {
    source: Source,
}

enum Source {
    /// A folder on this machine, such as `dist/r/rs` in ndekoui-rs.
    Folder(PathBuf),
    /// An address that serves the same files, ending with `/`.
    Address { base: String, agent: Agent },
}

/// The items of one flavour, in the registry's order.
#[derive(Deserialize)]
pub struct Index {
    /// The site that shows the items, such as `https://ui.ndekocode.dev`.
    pub homepage: String,
    pub flavour: String,
    pub items: Vec<IndexEntry>,
}

#[derive(Deserialize)]
pub struct IndexEntry {
    pub name: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    /// The site's categories, the root one first (`components`, `accordion`).
    #[serde(default)]
    pub categories: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub name: String,
    #[serde(rename = "type")]
    pub item_type: String,
    #[serde(default)]
    pub description: String,
    pub flavour: String,
    /// The crates the item's code uses, as the registry writes them.
    #[serde(default)]
    pub dependencies: Vec<Value>,
    pub registry_dependencies: Vec<String>,
    pub files: Vec<ItemFile>,
}

#[derive(Deserialize)]
pub struct ItemFile {
    /// The file's place in the repository that built the registry.
    pub path: String,
    /// What the file is, such as `registry:theme` or `registry:ui`.
    #[serde(rename = "type")]
    pub file_type: String,
    pub target: String,
    pub sha256: String,
    pub content: String,
}

impl Registry {
    /// An address when `location` starts with `https://` or `http://`, and a
    /// folder otherwise.
    pub fn open(location: &str) -> Result<Self, String> {
        let is_secure = location.starts_with(SECURE_SCHEME);
        let is_plain = location.starts_with(PLAIN_SCHEME);
        let is_address = is_secure || is_plain;
        if is_address {
            return Self::remote(location);
        }
        Self::local(Path::new(location))
    }

    fn local(root: &Path) -> Result<Self, String> {
        let is_folder = root.is_dir();
        if !is_folder {
            return Err(format!("No registry folder at {}", root.display()));
        }
        let source = Source::Folder(root.to_path_buf());
        Ok(Self { source })
    }

    /// The SHA-256 of each file only proves what the registry sent, so the
    /// registry itself is read over https. Plain http is for a registry served
    /// on this machine, such as a copy being checked.
    fn remote(address: &str) -> Result<Self, String> {
        let has_extras = address.contains(['?', '#']);
        if has_extras {
            return Err(format!(
                "{address} is not a registry address: it has a `?` or `#` part"
            ));
        }
        let uri: Uri = address
            .parse()
            .map_err(|error| format!("{address} is not a registry address: {error}"))?;
        let Some(host) = uri.host() else {
            return Err(format!(
                "{address} is not a registry address: it names no host"
            ));
        };
        let is_secure = address.starts_with(SECURE_SCHEME);
        let is_on_this_machine = is_loopback(host);
        let is_allowed = is_secure || is_on_this_machine;
        if !is_allowed {
            return Err(format!(
                "{address} uses http. A registry is read over https, or over http from this machine only (localhost, 127.0.0.1 or [::1])."
            ));
        }

        let mut base = address.to_string();
        let ends_with_slash = base.ends_with('/');
        if !ends_with_slash {
            base.push('/');
        }

        let mut config = Agent::config_builder();
        config = config.timeout_global(Some(TIMEOUT));
        config = config.user_agent(USER_AGENT);
        config = config.https_only(is_secure);
        if is_on_this_machine {
            config = config.proxy(None);
        }
        let settings = config.build();
        let agent = Agent::new_with_config(settings);
        let source = Source::Address { base, agent };
        Ok(Self { source })
    }

    /// The folder or the address, as the messages show it.
    pub fn location(&self) -> String {
        match &self.source {
            Source::Folder(root) => root.display().to_string(),
            Source::Address { base, .. } => base.clone(),
        }
    }

    /// The `--registry` value that reads this registry from any folder, or
    /// `None` for the public registry, which the commands read by default.
    pub fn option_value(&self) -> Option<String> {
        match &self.source {
            Source::Folder(root) => {
                let resolved = fs::canonicalize(root);
                let shown = resolved.unwrap_or_else(|_| root.clone());
                Some(shown.display().to_string())
            }
            Source::Address { base, .. } => {
                let is_public = base == PUBLIC_ADDRESS;
                if is_public {
                    return None;
                }
                Some(base.clone())
            }
        }
    }

    pub fn index(&self, flavour: Flavour) -> Result<Index, String> {
        let relative = format!("{}/{INDEX}", flavour.name());
        let place = self.place(&relative);
        let Some(text) = self.read(&relative)? else {
            return Err(format!(
                "The registry has no {} index: {place} is missing",
                flavour.title()
            ));
        };
        let index: Index = parse_json(&place, &text)?;
        check_flavour(&place, &index.flavour, flavour)?;
        Ok(index)
    }

    /// The named items, each after the items it needs, each once.
    pub fn items_with_needs(
        &self,
        flavour: Flavour,
        names: &[String],
    ) -> Result<Vec<Item>, String> {
        let mut seen = BTreeSet::new();
        let mut items = Vec::new();
        for name in names {
            check_name(name)?;
            self.gather(flavour, name, &mut seen, &mut items)?;
        }
        Ok(items)
    }

    fn gather(
        &self,
        flavour: Flavour,
        name: &str,
        seen: &mut BTreeSet<String>,
        items: &mut Vec<Item>,
    ) -> Result<(), String> {
        let is_new = seen.insert(name.to_string());
        if !is_new {
            return Ok(());
        }
        let item = self.item(flavour, name)?;
        for address in &item.registry_dependencies {
            let needed = needed_name(flavour, &item.name, address)?;
            self.gather(flavour, &needed, seen, items)?;
        }
        items.push(item);
        Ok(())
    }

    /// One item, read on its own. Its name becomes part of a path, so it is
    /// checked first.
    pub fn named_item(&self, flavour: Flavour, name: &str) -> Result<Item, String> {
        check_name(name)?;
        self.item(flavour, name)
    }

    fn item(&self, flavour: Flavour, name: &str) -> Result<Item, String> {
        let relative = format!("{}/{name}.json", flavour.name());
        let place = self.place(&relative);
        let Some(text) = self.read(&relative)? else {
            return Err(format!(
                "The {} registry has no item named `{name}`: {place} is missing. `cargo ndekoui list` shows the names.",
                flavour.title()
            ));
        };
        let item: Item = parse_json(&place, &text)?;
        check_flavour(&place, &item.flavour, flavour)?;
        let is_named = item.name == name;
        if !is_named {
            return Err(format!("{place} holds `{}`, not `{name}`", item.name));
        }
        Ok(item)
    }

    /// The file or address of a registry file, as the messages show it.
    fn place(&self, relative: &str) -> String {
        match &self.source {
            Source::Folder(root) => {
                let path = root.join(relative);
                path.display().to_string()
            }
            Source::Address { base, .. } => format!("{base}{relative}"),
        }
    }

    /// The text of a registry file, or `None` when the registry has no such
    /// file. `relative` is built from a flavour and a checked name.
    fn read(&self, relative: &str) -> Result<Option<String>, String> {
        match &self.source {
            Source::Folder(root) => {
                let path = root.join(relative);
                read_file(&path)
            }
            Source::Address { base, agent } => {
                let address = format!("{base}{relative}");
                read_address(agent, &address)
            }
        }
    }
}

fn read_file(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("Cannot read {}: {error}", path.display())),
    }
}

/// A body is read up to ureq's limit of 10 MB.
fn read_address(agent: &Agent, address: &str) -> Result<Option<String>, String> {
    let answer = agent.get(address).call();
    let mut response = match answer {
        Ok(response) => response,
        Err(ureq::Error::StatusCode(404)) => return Ok(None),
        Err(ureq::Error::StatusCode(status)) => {
            return Err(format!("{address} answered with the HTTP status {status}"));
        }
        Err(error) => return Err(format!("Cannot read {address}: {error}")),
    };
    let body = response.body_mut();
    let text = body
        .read_to_string()
        .map_err(|error| format!("Cannot read {address}: {error}"))?;
    Ok(Some(text))
}

/// `localhost`, or an address of the loopback interface, which the URI gives
/// in brackets for IPv6.
fn is_loopback(host: &str) -> bool {
    let is_localhost = host.eq_ignore_ascii_case("localhost");
    if is_localhost {
        return true;
    }
    let opened = host.trim_start_matches('[');
    let bare = opened.trim_end_matches(']');
    let Ok(ip) = bare.parse::<IpAddr>() else {
        return false;
    };
    ip.is_loopback()
}

/// An item name becomes a file name in the registry, so it keeps to lowercase
/// letters, digits and dashes, and `index` names the index.
fn check_name(name: &str) -> Result<(), String> {
    let is_reserved = name == RESERVED_NAME;
    if is_reserved {
        return Err(format!(
            "`{name}` names the registry's list of items, not an item"
        ));
    }
    let has_characters = !name.is_empty();
    let is_clean = name.chars().all(is_name_character);
    let is_usable = has_characters && is_clean;
    if is_usable {
        return Ok(());
    }
    Err(format!(
        "`{name}` is not an item name: names use lowercase letters, digits and dashes"
    ))
}

fn is_name_character(character: char) -> bool {
    let is_letter = character.is_ascii_lowercase();
    let is_digit = character.is_ascii_digit();
    let is_dash = character == '-';
    is_letter || is_digit || is_dash
}

/// The item that an address of the same flavour points to:
/// `https://ui.ndekocode.dev/r/rs/leptos/theme.json` is `theme` for Leptos.
fn needed_name(flavour: Flavour, owner: &str, address: &str) -> Result<String, String> {
    let prefix = format!("{PUBLIC_ADDRESS}{}/", flavour.name());
    let file = address.strip_prefix(prefix.as_str());
    let name = file.and_then(|file| file.strip_suffix(".json"));
    let Some(name) = name else {
        return Err(format!(
            "`{owner}` needs {address}, which is not an item of the {} registry",
            flavour.title()
        ));
    };
    check_name(name)?;
    Ok(name.to_string())
}

fn parse_json<T: DeserializeOwned>(place: &str, text: &str) -> Result<T, String> {
    serde_json::from_str(text).map_err(|error| format!("{place} is not a registry file: {error}"))
}

/// A file found in a flavour's folder must say it belongs to that flavour.
fn check_flavour(place: &str, written: &str, flavour: Flavour) -> Result<(), String> {
    let is_same = written == flavour.name();
    if is_same {
        return Ok(());
    }
    Err(format!(
        "{place} belongs to the {written} flavour, not to {}",
        flavour.name()
    ))
}
