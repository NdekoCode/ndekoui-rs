#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Framework {
    Leptos,
    Dioxus,
}

pub const FRAMEWORKS: [Framework; 2] = [Framework::Leptos, Framework::Dioxus];

impl Framework {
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

pub const INSTALL_NOTE: &str =
    "One command for both: it reads your Cargo.toml and adds the Leptos or the Dioxus version.";
