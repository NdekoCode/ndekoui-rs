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

    pub fn name(self) -> &'static str {
        match self {
            Flavour::Leptos => "leptos",
            Flavour::Dioxus => "dioxus",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Flavour::Leptos => "Leptos",
            Flavour::Dioxus => "Dioxus",
        }
    }

    pub fn crate_name(self) -> &'static str {
        match self {
            Flavour::Leptos => "ndekoui-leptos",
            Flavour::Dioxus => "ndekoui-dioxus",
        }
    }
}
