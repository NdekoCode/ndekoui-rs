//! The page's theme, kept as ndekoui's site keeps it with next-themes: the
//! visitor's choice is stored under `theme`, the system's setting applies
//! until they choose, and `<html>` carries the theme as a class. The script
//! in `index.html` sets the first theme before the page shows.
//!
//! `theme.js` reads and changes the page, run through `document::eval` for as
//! long as the gallery runs, so the theme works the same where Dioxus runs
//! Rust outside the webview. It tells the gallery which theme the page shows,
//! at first and after each change, and the gallery sends it the visitor's
//! choices. A change made in another tab, or by the system while the visitor
//! has not chosen, reaches the gallery the same way. A choice plays as
//! `lib/theme-transition.ts` plays it in ndekoui: towards light, the new
//! page opens in a circle from the control that asked; towards dark, the old
//! page closes back into it.

use dioxus::document::Eval;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

use super::page_events::use_page_events;

/// Reads, stores and changes the theme on the page.
const THEME_ENGINE: &str = include_str!("theme.js");

/// A theme, sent and received under its class name.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    /// The class and the stored value for this theme.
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

/// Where the circle of a theme change starts, in pixels from the top left
/// of the window.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct TransitionOrigin {
    pub x: f64,
    pub y: f64,
}

/// A visitor's choice, as the script receives it.
#[derive(Serialize)]
struct ThemeChoice {
    theme: Theme,
    origin: Option<TransitionOrigin>,
}

/// The page's theme, shared with every part that shows or changes it.
#[derive(Clone, Copy)]
pub struct PageTheme {
    shown: Signal<Option<Theme>>,
    engine: Eval,
}

impl PageTheme {
    /// The theme the page shows, or `None` until the script has read it.
    pub fn current(self) -> Option<Theme> {
        self.shown.cloned()
    }

    /// Makes `theme` the visitor's choice: stored for their next visits and
    /// put on the page in a circle from `origin`, or from the middle of the
    /// window without one. `current` follows once the page shows it.
    pub fn choose(self, theme: Theme, origin: Option<TransitionOrigin>) {
        let choice = ThemeChoice { theme, origin };
        let _ = self.engine.send(choice);
    }
}

/// Starts the script that keeps the theme, and shares the page's theme with
/// every part below.
pub fn use_theme_provider() {
    let mut shown = use_signal(|| None);
    let follow_page = move |theme: Theme| shown.set(Some(theme));
    let engine = use_page_events(THEME_ENGINE, follow_page);
    use_context_provider(|| PageTheme { shown, engine });
}

/// The page's theme, as `use_theme_provider` shares it.
pub fn use_page_theme() -> PageTheme {
    use_context::<PageTheme>()
}
