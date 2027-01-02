use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::Path;

use toml_edit::{DocumentMut, Item as TomlItem};

/// The name of ndekoui's own registry. A project cannot give it another address.
pub const OWN_NAME: &str = "ndeko";
const SECTION: &str = "[package.metadata.ndekoui.registries]";
const SECTION_KEYS: [&str; 4] = ["package", "metadata", "ndekoui", "registries"];
const URL: &str = "url";
const HEADERS: &str = "headers";
const VARIABLE_OPENING: &str = "${";
const VARIABLE_CLOSING: char = '}';

/// A registry that the project's Cargo.toml names.
#[derive(Clone)]
pub struct NamedRegistry {
    pub address: String,
    /// As written: `${NAME}` is read from the environment when the registry is opened.
    headers: Vec<(String, String)>,
}

impl NamedRegistry {
    pub fn public(address: String) -> Self {
        Self {
            address,
            headers: Vec::new(),
        }
    }

    /// The headers to send. An error names the variable, never a value.
    pub fn headers(&self) -> Result<Vec<(String, String)>, String> {
        let mut filled = Vec::new();
        for (name, written) in &self.headers {
            let value = with_variables(name, written)?;
            filled.push((name.clone(), value));
        }
        Ok(filled)
    }
}

pub fn read(manifest: &Path) -> Result<BTreeMap<String, NamedRegistry>, String> {
    let shown = manifest.display();
    let text =
        fs::read_to_string(manifest).map_err(|error| format!("Cannot read {shown}: {error}"))?;
    let document: DocumentMut = text
        .parse()
        .map_err(|error| format!("{shown} is not valid TOML: {error}"))?;
    parse(&document).map_err(|error| format!("{error}, in {SECTION} of {shown}"))
}

fn parse(document: &DocumentMut) -> Result<BTreeMap<String, NamedRegistry>, String> {
    let mut named = BTreeMap::new();
    let mut section = document.as_item();
    for key in SECTION_KEYS {
        let Some(next) = section.get(key) else {
            return Ok(named);
        };
        section = next;
    }
    let Some(table) = section.as_table_like() else {
        return Err(String::from("`registries` is not a table"));
    };
    for (name, entry) in table.iter() {
        check_registry_name(name)?;
        let is_own = name == OWN_NAME;
        if is_own {
            return Err(format!("`{name}` is ndekoui's own registry"));
        }
        let registry = registry_of(name, entry)?;
        named.insert(name.to_string(), registry);
    }
    Ok(named)
}

pub fn check_registry_name(name: &str) -> Result<(), String> {
    let has_characters = !name.is_empty();
    let is_clean = name.chars().all(is_name_character);
    let is_usable = has_characters && is_clean;
    if is_usable {
        return Ok(());
    }
    Err(format!(
        "`{name}` is not a registry name: names use lowercase letters, digits and dashes, without the @"
    ))
}

fn is_name_character(character: char) -> bool {
    let is_letter = character.is_ascii_lowercase();
    let is_digit = character.is_ascii_digit();
    let is_dash = character == '-';
    is_letter || is_digit || is_dash
}

fn registry_of(name: &str, entry: &TomlItem) -> Result<NamedRegistry, String> {
    if let Some(address) = entry.as_str() {
        return Ok(NamedRegistry {
            address: address.to_string(),
            headers: Vec::new(),
        });
    }
    let Some(table) = entry.as_table_like() else {
        return Err(format!(
            "`{name}` is neither an address nor a table with a `{URL}`"
        ));
    };
    for (key, _) in table.iter() {
        let is_known = key == URL || key == HEADERS;
        if !is_known {
            return Err(format!("`{name}` has the unknown key `{key}`"));
        }
    }
    let url = table.get(URL);
    let Some(address) = url.and_then(TomlItem::as_str) else {
        return Err(format!("`{name}` has no `{URL}`"));
    };
    let mut headers = Vec::new();
    if let Some(section) = table.get(HEADERS) {
        let Some(written) = section.as_table_like() else {
            return Err(format!("The `{HEADERS}` of `{name}` are not a table"));
        };
        for (header, value) in written.iter() {
            let Some(text) = value.as_str() else {
                return Err(format!("The header `{header}` of `{name}` is not a text"));
            };
            headers.push((header.to_string(), text.to_string()));
        }
    }
    Ok(NamedRegistry {
        address: address.to_string(),
        headers,
    })
}

fn with_variables(header: &str, written: &str) -> Result<String, String> {
    let mut filled = String::new();
    let mut rest = written;
    while let Some(start) = rest.find(VARIABLE_OPENING) {
        let (before, opened) = rest.split_at(start);
        filled.push_str(before);
        let inside = &opened[VARIABLE_OPENING.len()..];
        let Some(end) = inside.find(VARIABLE_CLOSING) else {
            return Err(format!(
                "The header `{header}` opens a `${{` it never closes"
            ));
        };
        let variable = &inside[..end];
        let value = variable_value(header, variable)?;
        filled.push_str(&value);
        rest = &inside[end + VARIABLE_CLOSING.len_utf8()..];
    }
    filled.push_str(rest);
    Ok(filled)
}

fn variable_value(header: &str, variable: &str) -> Result<String, String> {
    let value = env::var(variable).unwrap_or_default();
    let is_set = !value.is_empty();
    if is_set {
        return Ok(value);
    }
    Err(format!(
        "The header `{header}` needs the environment variable {variable}, which is not set"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(text: &str) -> Result<BTreeMap<String, NamedRegistry>, String> {
        let document: DocumentMut = text.parse().unwrap();
        parse(&document)
    }

    #[test]
    fn reads_an_address_alone_and_one_with_headers() {
        let named = parsed(
            "[package.metadata.ndekoui.registries]
acme = \"https://acme.dev/r\"
internal = { url = \"https://in.acme.dev/r\", headers = { X-Key = \"a${CARGO_PKG_NAME}b\" } }
",
        )
        .unwrap();

        assert_eq!(named["acme"].address, "https://acme.dev/r");
        assert!(named["acme"].headers().unwrap().is_empty());
        let headers = named["internal"].headers().unwrap();
        assert_eq!(headers, [("X-Key".to_string(), "andekouib".to_string())]);
    }

    #[test]
    fn names_the_missing_variable() {
        let named = parsed(
            "[package.metadata.ndekoui.registries.internal]
url = \"https://in.acme.dev/r\"
headers = { Authorization = \"Bearer ${NDEKOUI_TEST_UNSET}\" }
",
        )
        .unwrap();
        let message = named["internal"].headers().unwrap_err();
        assert!(message.contains("NDEKOUI_TEST_UNSET"), "{message}");
    }

    #[test]
    fn refuses_to_move_the_own_registry() {
        let result = parsed(
            "[package.metadata.ndekoui.registries]
ndeko = \"https://elsewhere.dev/r\"
",
        );
        assert!(result.is_err());
    }

    #[test]
    fn a_project_without_the_section_has_none() {
        let named = parsed("[package]\nname = \"desk\"\n").unwrap();
        assert!(named.is_empty());
    }
}
