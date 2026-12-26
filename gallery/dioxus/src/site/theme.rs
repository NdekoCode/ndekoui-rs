use dioxus::document::Eval;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

use super::page_events::use_page_events;

const THEME_ENGINE: &str = include_str!("theme.js");

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct TransitionOrigin {
    pub x: f64,
    pub y: f64,
}

#[derive(Serialize)]
struct ThemeChoice {
    theme: Theme,
    origin: Option<TransitionOrigin>,
}

#[derive(Clone, Copy)]
pub struct PageTheme {
    shown: Signal<Option<Theme>>,
    engine: Eval,
}

impl PageTheme {
    pub fn current(self) -> Option<Theme> {
        self.shown.cloned()
    }

    pub fn choose(self, theme: Theme, origin: Option<TransitionOrigin>) {
        let choice = ThemeChoice { theme, origin };
        let _ = self.engine.send(choice);
    }
}

pub fn use_theme_provider() {
    let mut shown = use_signal(|| None);
    let follow_page = move |theme: Theme| shown.set(Some(theme));
    let engine = use_page_events(THEME_ENGINE, follow_page);
    use_context_provider(|| PageTheme { shown, engine });
}

pub fn use_page_theme() -> PageTheme {
    use_context::<PageTheme>()
}
