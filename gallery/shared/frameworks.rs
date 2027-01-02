use crate::registry::gpui_item_named;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Framework {
    Leptos,
    Dioxus,
    Gpui,
}

pub const FRAMEWORKS: [Framework; 3] = [Framework::Leptos, Framework::Dioxus, Framework::Gpui];

impl Framework {
    pub fn slug(self) -> &'static str {
        match self {
            Self::Leptos => "leptos",
            Self::Dioxus => "dioxus",
            Self::Gpui => "gpui",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Leptos => "Leptos",
            Self::Dioxus => "Dioxus",
            Self::Gpui => "GPUI",
        }
    }

    pub fn mark(self) -> &'static str {
        match self {
            Self::Leptos => "/images/frameworks/leptos.svg",
            Self::Dioxus => "/images/frameworks/dioxus.png",
            Self::Gpui => "/images/frameworks/gpui.svg",
        }
    }
}

pub fn framework_named(slug: &str) -> Option<Framework> {
    let mut frameworks = FRAMEWORKS.into_iter();
    frameworks.find(|framework| framework.slug() == slug)
}

pub const NOT_IN_GPUI: &str =
    "This one has no GPUI version yet: its code is under Leptos and Dioxus.";

const NOTE_FOR_ALL: &str = "One command for all three: it reads your Cargo.toml and adds the Leptos, the Dioxus or the GPUI version.";

const NOTE_FOR_BOTH: &str =
    "One command for both: it reads your Cargo.toml and adds the Leptos or the Dioxus version.";

pub fn install_note_of(item_name: &str) -> &'static str {
    let is_in_gpui = gpui_item_named(item_name).is_some();
    if is_in_gpui {
        return NOTE_FOR_ALL;
    }
    NOTE_FOR_BOTH
}
