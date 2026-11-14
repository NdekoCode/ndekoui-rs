//! The two flavours of the registry, one per Rust framework.

use clap::ValueEnum;

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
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
}
