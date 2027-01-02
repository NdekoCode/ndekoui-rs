use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use ureq::Agent;
use ureq::http::{HeaderName, HeaderValue, Uri};

use crate::flavour::Flavour;
use crate::github::{self, Repository};
use crate::settings::NamedRegistry;

pub const PUBLIC_SITE: &str = "https://rs.ndekocode.dev";
pub const PUBLIC_ADDRESS: &str = "https://rs.ndekocode.dev/r/rs/";
pub const SECURE_SCHEME: &str = "https://";
const PLAIN_SCHEME: &str = "http://";
const RESERVED_NAME: &str = "index";
const INDEX: &str = "index.json";
/// What each file was in the versions published before.
const HISTORY: &str = "index.history.json";
const TIMEOUT: Duration = Duration::from_secs(30);
pub const OWN_INDEX_NAME: &str = "ndekoui";
const USER_AGENT: &str = concat!("ndekoui/", env!("CARGO_PKG_VERSION"));

/// The SHA-256 of the older versions of each file, by target.
pub type History = BTreeMap<String, BTreeSet<String>>;

pub struct Registry {
    source: Source,
}

enum Source {
    Folder(PathBuf),
    Address(Address),
    Github(Box<Repository>),
}

struct Address {
    base: String,
    agent: Agent,
    /// The name the project gives it, when it has one.
    name: Option<String>,
    headers: Vec<(HeaderName, HeaderValue)>,
}

#[derive(Serialize, Deserialize)]
pub struct Index {
    #[serde(default)]
    pub name: String,
    pub homepage: String,
    pub flavour: String,
    pub items: Vec<IndexEntry>,
    /// Given by a server that filtered the items itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pagination: Option<Pagination>,
}

#[derive(Serialize, Deserialize)]
pub struct Pagination {
    pub total: usize,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct IndexEntry {
    pub name: String,
    #[serde(rename = "type")]
    pub item_type: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dependencies: Vec<Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<ItemFile>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub name: String,
    #[serde(rename = "type")]
    pub item_type: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub flavour: String,
    #[serde(default)]
    pub dependencies: Vec<Value>,
    pub registry_dependencies: Vec<String>,
    pub files: Vec<ItemFile>,
    #[serde(default)]
    pub categories: Vec<String>,
    /// Where the item comes from, when it is not ndekoui's.
    #[serde(skip)]
    pub origin: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ItemFile {
    pub path: String,
    #[serde(rename = "type")]
    pub file_type: String,
    pub target: String,
    pub sha256: String,
    /// Left out in an index.
    #[serde(default)]
    pub content: String,
}

impl Registry {
    pub fn open(location: &str) -> Result<Self, String> {
        let is_secure = location.starts_with(SECURE_SCHEME);
        let is_plain = location.starts_with(PLAIN_SCHEME);
        let is_address = is_secure || is_plain;
        if is_address {
            return Self::remote(location, None, &[]);
        }
        if let Some(repository) = location.strip_prefix(github::PREFIX) {
            return Self::github(repository);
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

    pub fn named(name: &str, registry: &NamedRegistry) -> Result<Self, String> {
        let headers = registry
            .headers()
            .map_err(|error| format!("@{name}: {error}"))?;
        let address = registry.address.as_str();
        let is_github = address.starts_with(github::PREFIX);
        let has_headers = !headers.is_empty();
        if is_github && has_headers {
            return Err(format!(
                "@{name} is on GitHub, which takes no headers: set GH_TOKEN for a private repository"
            ));
        }
        if is_github {
            return Self::open(address);
        }
        Self::remote(address, Some(name), &headers).map_err(|error| format!("@{name}: {error}"))
    }

    pub fn github(repository: &str) -> Result<Self, String> {
        let repository = Repository::open(repository, TIMEOUT, USER_AGENT)?;
        let source = Source::Github(Box::new(repository));
        Ok(Self { source })
    }

    fn remote(
        address: &str,
        name: Option<&str>,
        headers: &[(String, String)],
    ) -> Result<Self, String> {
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
        let has_password = uri
            .authority()
            .is_some_and(|authority| authority.as_str().contains('@'));
        if has_password {
            return Err(format!(
                "The address of {host} holds a user or a password. Put them in the registry's headers, in Cargo.toml"
            ));
        }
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
        // NOTE: the headers may hold a token, and a redirect would take it to another address.
        let has_headers = !headers.is_empty();
        if has_headers {
            config = config.max_redirects(0);
        }
        let settings = config.build();
        let agent = Agent::new_with_config(settings);
        let source = Source::Address(Address {
            base,
            agent,
            name: name.map(str::to_string),
            headers: http_headers(headers)?,
        });
        Ok(Self { source })
    }

    pub fn location(&self) -> String {
        match &self.source {
            Source::Folder(root) => root.display().to_string(),
            Source::Address(address) => address.base.clone(),
            Source::Github(repository) => repository.location(),
        }
    }

    pub fn option_value(&self) -> Option<String> {
        match &self.source {
            Source::Folder(root) => {
                let resolved = fs::canonicalize(root);
                let shown = resolved.unwrap_or_else(|_| root.clone());
                Some(shown.display().to_string())
            }
            Source::Address(address) => {
                let is_public = address.base == PUBLIC_ADDRESS;
                if is_public {
                    return None;
                }
                if let Some(name) = &address.name {
                    return Some(format!("@{name}"));
                }
                Some(address.base.clone())
            }
            Source::Github(repository) => Some(repository.option_value()),
        }
    }

    pub fn is_public(&self) -> bool {
        match &self.source {
            Source::Address(address) => address.base == PUBLIC_ADDRESS,
            _ => false,
        }
    }

    /// Whether it is ndekoui's registry, or a copy of it. A folder of items without an index is taken as one.
    pub fn is_own(&self, flavour: Flavour) -> Result<bool, String> {
        if self.is_public() {
            return Ok(true);
        }
        if let Source::Github(repository) = &self.source {
            return Ok(repository.source().name == OWN_INDEX_NAME);
        }
        let relative = format!("{}/{INDEX}", flavour.name());
        let place = self.place(&relative);
        let Some(text) = self.read(&relative)? else {
            return Ok(true);
        };
        let index: Index = parse_json(&place, &text)?;
        let is_unnamed = index.name.is_empty();
        let is_named_own = index.name == OWN_INDEX_NAME;
        Ok(is_unnamed || is_named_own)
    }

    pub fn index(&self, flavour: Flavour) -> Result<Index, String> {
        self.index_at(flavour, "")
    }

    /// Asks the server to filter. One that does not know how gives the whole index, without `pagination`.
    pub fn index_for(&self, flavour: Flavour, words: &str, limit: usize) -> Result<Index, String> {
        let is_address = matches!(self.source, Source::Address(_));
        let can_filter = is_address && !self.is_public();
        if !can_filter {
            return self.index(flavour);
        }
        let encoded = percent_encoded(words);
        let question = format!("?q={encoded}&limit={limit}");
        self.index_at(flavour, &question)
    }

    fn index_at(&self, flavour: Flavour, question: &str) -> Result<Index, String> {
        let relative = format!("{}/{INDEX}{question}", flavour.name());
        let place = self.place(&relative);
        let mut found = None;
        if let Source::Github(repository) = &self.source {
            let source = repository.source();
            let has_flavour = source.flavours().contains(&flavour);
            if has_flavour {
                return Ok(source.index(flavour));
            }
        } else {
            found = self.read(&relative)?;
        }
        let Some(text) = found else {
            return Err(format!(
                "The registry has no {} index: {place} is missing",
                flavour.title()
            ));
        };
        let index: Index = parse_json(&place, &text)?;
        check_flavour(&place, &index.flavour, flavour)?;
        Ok(index)
    }

    /// None when the registry does not tell.
    pub fn history(&self, flavour: Flavour) -> Result<Option<History>, String> {
        let relative = format!("{}/{HISTORY}", flavour.name());
        let place = self.place(&relative);
        let Some(text) = self.read(&relative)? else {
            return Ok(None);
        };
        let history = parse_json(&place, &text)?;
        Ok(Some(history))
    }

    pub fn named_item(&self, flavour: Flavour, name: &str) -> Result<Item, String> {
        check_name(name)?;
        self.item(flavour, name)
    }

    fn item(&self, flavour: Flavour, name: &str) -> Result<Item, String> {
        if let Source::Github(repository) = &self.source {
            let Some(item) = repository.source().find(flavour, name) else {
                return Err(format!(
                    "{} has no {} item named `{name}`",
                    repository.location(),
                    flavour.title()
                ));
            };
            return repository.built(item);
        }
        let relative = format!("{}/{name}.json", flavour.name());
        let place = self.place(&relative);
        let Some(text) = self.read(&relative)? else {
            return Err(format!(
                "The {} registry has no item named `{name}`: {place} is missing. `ndekoui list` shows the names.",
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

    fn place(&self, relative: &str) -> String {
        match &self.source {
            Source::Folder(root) => {
                let path = root.join(relative);
                path.display().to_string()
            }
            Source::Address(address) => format!("{}{relative}", address.base),
            Source::Github(repository) => format!("{}, {relative}", repository.location()),
        }
    }

    pub fn read(&self, relative: &str) -> Result<Option<String>, String> {
        match &self.source {
            Source::Folder(root) => {
                let path = root.join(relative);
                read_file(&path)
            }
            Source::Address(address) => address.read(relative),
            Source::Github(_) => Ok(None),
        }
    }
}

pub fn read_file(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("Cannot read {}: {error}", path.display())),
    }
}

impl Address {
    fn read(&self, relative: &str) -> Result<Option<String>, String> {
        let address = format!("{}{relative}", self.base);
        let mut request = self.agent.get(&address);
        for (name, value) in &self.headers {
            request = request.header(name, value);
        }
        let mut response = match request.call() {
            Ok(response) => response,
            Err(ureq::Error::StatusCode(404)) => return Ok(None),
            Err(ureq::Error::StatusCode(status @ (401 | 403))) => {
                return Err(format!(
                    "{address} refuses the request, with the HTTP status {status}. A private registry needs its headers in Cargo.toml."
                ));
            }
            Err(ureq::Error::StatusCode(status)) => {
                return Err(format!("{address} answered with the HTTP status {status}"));
            }
            Err(error) => return Err(format!("Cannot read {address}: {error}")),
        };
        let status = response.status();
        if status.is_redirection() {
            return Err(format!(
                "{address} answered with the HTTP status {status}. A registry with headers must answer at its own address, without a redirect."
            ));
        }
        let body = response.body_mut();
        let text = body
            .read_to_string()
            .map_err(|error| format!("Cannot read {address}: {error}"))?;
        Ok(Some(text))
    }
}

fn http_headers(written: &[(String, String)]) -> Result<Vec<(HeaderName, HeaderValue)>, String> {
    let mut headers = Vec::new();
    for (name, value) in written {
        let header: HeaderName = name
            .parse()
            .map_err(|_| format!("`{name}` is not a header name"))?;
        let mut content: HeaderValue = value
            .parse()
            .map_err(|_| format!("The value of the header `{name}` cannot be sent"))?;
        content.set_sensitive(true);
        headers.push((header, content));
    }
    Ok(headers)
}

fn percent_encoded(text: &str) -> String {
    let mut encoded = String::new();
    for byte in text.bytes() {
        let is_plain = byte.is_ascii_alphanumeric();
        if is_plain {
            encoded.push(char::from(byte));
            continue;
        }
        let escaped = format!("%{byte:02X}");
        encoded.push_str(&escaped);
    }
    encoded
}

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

pub fn check_name(name: &str) -> Result<(), String> {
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

pub fn parse_json<T: DeserializeOwned>(place: &str, text: &str) -> Result<T, String> {
    serde_json::from_str(text).map_err(|error| format!("{place} is not a registry file: {error}"))
}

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
