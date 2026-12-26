use super::css::{CUSTOM_SCOPE, scoped, stylesheet_of};
use super::generator::{GeneratorChoice, generate_theme};
use super::presets::{Preset, default_preset, preset_of};
use super::share::{choice_from_search, search_of};

#[derive(Clone, Copy, PartialEq)]
pub enum Palette {
    Preset(&'static Preset),
    Custom(GeneratorChoice),
}

impl Default for Palette {
    fn default() -> Self {
        Self::Preset(default_preset())
    }
}

impl Palette {
    pub fn from_stored(stored: &str) -> Self {
        let choice = choice_from_search(stored);
        if let Some(choice) = choice {
            return Self::Custom(choice);
        }
        let preset = preset_of(stored).unwrap_or_else(default_preset);
        Self::Preset(preset)
    }

    pub fn stored(self) -> String {
        match self {
            Self::Preset(preset) => preset.name.to_string(),
            Self::Custom(choice) => search_of(choice),
        }
    }

    pub fn scope(self) -> &'static str {
        match self {
            Self::Preset(preset) => preset.name,
            Self::Custom(_) => CUSTOM_SCOPE,
        }
    }

    pub fn preset(self) -> Option<&'static Preset> {
        match self {
            Self::Preset(preset) => Some(preset),
            Self::Custom(_) => None,
        }
    }

    pub fn choice(self) -> Option<GeneratorChoice> {
        match self {
            Self::Preset(_) => None,
            Self::Custom(choice) => Some(choice),
        }
    }

    pub fn custom_rules(self) -> String {
        let Some(choice) = self.choice() else {
            return String::new();
        };
        let theme = generate_theme(choice);
        let stylesheet = stylesheet_of(&theme, choice);
        scoped(&stylesheet, CUSTOM_SCOPE)
    }
}
