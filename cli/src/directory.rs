//! ndekoui's list of registries: a name in it works in every project.

use serde::Deserialize;

use crate::github;
use crate::registry::{Registry, SECURE_SCHEME, parse_json};
use crate::settings::NamedRegistry;

const FILE: &str = "registries.json";

#[derive(Deserialize)]
struct Listed {
    name: String,
    registry: String,
}

/// The registry that ndekoui lists under a name. `own` is ndekoui's registry, or a copy of it.
pub fn find(own: &Registry, name: &str) -> Result<Option<NamedRegistry>, String> {
    let Some(text) = own.read(FILE)? else {
        return Ok(None);
    };
    let listed: Vec<Listed> = parse_json(FILE, &text)?;
    let mut entries = listed.into_iter();
    let Some(entry) = entries.find(|entry| entry.name == name) else {
        return Ok(None);
    };
    let is_secure = entry.registry.starts_with(SECURE_SCHEME);
    let is_github = entry.registry.starts_with(github::PREFIX);
    let is_allowed = is_secure || is_github;
    if !is_allowed {
        return Err(format!(
            "ndekoui's directory gives @{name} the address {}, which is not an https one",
            entry.registry
        ));
    }
    Ok(Some(NamedRegistry::public(entry.registry)))
}
