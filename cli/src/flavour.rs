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
    Gpui,
}

impl Flavour {
    pub const ALL: [Flavour; 3] = [Flavour::Leptos, Flavour::Dioxus, Flavour::Gpui];

    pub fn name(self) -> &'static str {
        match self {
            Flavour::Leptos => "leptos",
            Flavour::Dioxus => "dioxus",
            Flavour::Gpui => "gpui",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Flavour::Leptos => "Leptos",
            Flavour::Dioxus => "Dioxus",
            Flavour::Gpui => "GPUI",
        }
    }

    pub fn crate_name(self) -> &'static str {
        match self {
            Flavour::Leptos => "ndekoui-leptos",
            Flavour::Dioxus => "ndekoui-dioxus",
            Flavour::Gpui => "ndekoui-gpui",
        }
    }

    /// The crates of crates.io that the items may add beside ndekoui's own.
    pub fn outside_crates(self) -> &'static [&'static str] {
        match self {
            Flavour::Leptos | Flavour::Dioxus => &[],
            Flavour::Gpui => &["gpui", "gpui-base", "gpui_platform"],
        }
    }
}
