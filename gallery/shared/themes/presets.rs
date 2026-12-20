//! The colour presets of the registry, in ndekoui's order. Their colours are
//! read from the very stylesheets that `cargo ndekoui add` copies.

use super::colours::{ContrastCheck, Hsl, Tokens};
use super::generator::theme_checks_of;

/// What ends the comment at the top of a preset's stylesheet.
const HEADER_END: &str = "*/\n\n";

const DARK_BLOCK: &str = "\n.dark {\n";

pub struct Preset {
    pub name: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    /// The name of its item, which the install command takes.
    pub item_name: &'static str,
    file: &'static str,
}

impl PartialEq for Preset {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

/// ndekoui's page says indigo is its default theme. Here the default is
/// Rust's orange, so indigo is a preset like the others.
pub static PRESETS: [Preset; 9] = [
    Preset {
        name: "indigo",
        title: "Indigo",
        description: "Indigo on cool grey surfaces.",
        item_name: "theme-indigo",
        file: include_str!("../../../registry/theme/theme-indigo.css"),
    },
    Preset {
        name: "ocean",
        title: "Ocean",
        description: "Azure blue on the default surfaces.",
        item_name: "theme-ocean",
        file: include_str!("../../../registry/theme/theme-ocean.css"),
    },
    Preset {
        name: "lagoon",
        title: "Lagoon",
        description: "Deep teal on the default surfaces.",
        item_name: "theme-lagoon",
        file: include_str!("../../../registry/theme/theme-lagoon.css"),
    },
    Preset {
        name: "forest",
        title: "Forest",
        description: "Deep green on the default surfaces.",
        item_name: "theme-forest",
        file: include_str!("../../../registry/theme/theme-forest.css"),
    },
    Preset {
        name: "ember",
        title: "Ember",
        description: "Burnt orange on the default surfaces.",
        item_name: "theme-ember",
        file: include_str!("../../../registry/theme/theme-ember.css"),
    },
    Preset {
        name: "rose",
        title: "Rose",
        description: "Crimson rose on the default surfaces.",
        item_name: "theme-rose",
        file: include_str!("../../../registry/theme/theme-rose.css"),
    },
    Preset {
        name: "plum",
        title: "Plum",
        description: "Orchid purple on the default surfaces.",
        item_name: "theme-plum",
        file: include_str!("../../../registry/theme/theme-plum.css"),
    },
    Preset {
        name: "graphite",
        title: "Graphite",
        description: "Monochrome: black and white on pure grey surfaces.",
        item_name: "theme-graphite",
        file: include_str!("../../../registry/theme/theme-graphite.css"),
    },
    Preset {
        name: "sand",
        title: "Sand",
        description: "Umber on warm cream surfaces.",
        item_name: "theme-sand",
        file: include_str!("../../../registry/theme/theme-sand.css"),
    },
];

/// The preset the page opens on: the one closest to the default theme.
pub fn default_preset() -> &'static Preset {
    let ember = preset_of("ember");
    ember.unwrap_or(&PRESETS[0])
}

pub fn preset_of(name: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|preset| preset.name == name)
}

/// The colours a block declares.
fn tokens_in(block: &'static str) -> Tokens {
    let mut tokens = Tokens::new();
    for line in block.lines() {
        let Some(declaration) = line.strip_prefix("  --") else {
            continue;
        };
        let Some((name, value)) = declaration.split_once(": ") else {
            continue;
        };
        let value = value.trim_end_matches(';');
        let Some(color) = Hsl::parse(value) else {
            continue;
        };
        tokens.insert(name, color);
    }
    tokens
}

impl Preset {
    /// The stylesheet without the comment at its top.
    pub fn stylesheet(&self) -> &'static str {
        let parts = self.file.split_once(HEADER_END);
        parts.map_or(self.file, |(_, stylesheet)| stylesheet)
    }

    pub fn checks(&self) -> Vec<ContrastCheck> {
        let parts = self.stylesheet().split_once(DARK_BLOCK);
        let (light, dark) = parts.unwrap_or((self.stylesheet(), ""));
        let light_tokens = tokens_in(light);
        let dark_tokens = tokens_in(dark);
        theme_checks_of(&light_tokens, &dark_tokens)
    }
}
