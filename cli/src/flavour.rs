//! The two flavours of the registry, one per Rust framework.

use clap::ValueEnum;
use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize};

/// Written in lowercase, as the registry's folders and the MCP tools name it.
#[derive(Clone, Copy, PartialEq, Eq, ValueEnum, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline)]
pub enum Flavour {
    Leptos,
    Dioxus,
}

impl Flavour {
    pub const ALL: [Flavour; 2] = [Flavour::Leptos, Flavour::Dioxus];

    /// The flavour's folder in the registry, which is also its framework's crate.
    pub fn name(self) -> &'static str {
        match self {
            Flavour::Leptos => "leptos",
            Flavour::Dioxus => "dioxus",
        }
    }

    /// The framework, as a sentence names it.
    pub fn title(self) -> &'static str {
        match self {
            Flavour::Leptos => "Leptos",
            Flavour::Dioxus => "Dioxus",
        }
    }

    /// The crate of ndekoui-rs that the flavour's items use.
    pub fn crate_name(self) -> &'static str {
        match self {
            Flavour::Leptos => "ndekoui-leptos",
            Flavour::Dioxus => "ndekoui-dioxus",
        }
    }
}
