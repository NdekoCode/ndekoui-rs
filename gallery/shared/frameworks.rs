//! The two frameworks of the library, as the site names and draws them.
//! Both galleries read this file.

/// A framework an item is written for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Framework {
    Leptos,
    Dioxus,
}

pub const FRAMEWORKS: [Framework; 2] = [Framework::Leptos, Framework::Dioxus];

impl Framework {
    /// Its folder in the registry, and the value the site stores.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Leptos => "leptos",
            Self::Dioxus => "dioxus",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Leptos => "Leptos",
            Self::Dioxus => "Dioxus",
        }
    }

    /// The address of its mark.
    pub fn mark(self) -> &'static str {
        match self {
            Self::Leptos => "/images/frameworks/leptos.svg",
            Self::Dioxus => "/images/frameworks/dioxus.png",
        }
    }
}

pub fn framework_named(slug: &str) -> Option<Framework> {
    let mut frameworks = FRAMEWORKS.into_iter();
    frameworks.find(|framework| framework.slug() == slug)
}

/// What the site says under an install command.
pub const INSTALL_NOTE: &str =
    "One command for both: it reads your Cargo.toml and adds the Leptos or the Dioxus version.";
