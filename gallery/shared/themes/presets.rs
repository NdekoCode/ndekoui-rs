use super::colours::{ContrastCheck, Hsl, Tokens};
use super::css::scoped;
use super::generator::theme_checks_of;

const HEADER_END: &str = "*/\n\n";

const DARK_BLOCK: &str = "\n.dark {\n";

const BLOCK_END: &str = "\n}\n";

const BASE_THEME: &str = include_str!("../../../registry/theme/ndeko.css");

const SHAPE_TOKENS: [&str; 2] = ["  --radius:", "  --hairline:"];

pub struct Preset {
    pub name: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub item_name: &'static str,
    file: &'static str,
}

impl PartialEq for Preset {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

pub static PRESETS: [Preset; 10] = [
    Preset {
        name: "rust",
        title: "Rust",
        description: "Rust orange on cool grey surfaces. The default.",
        item_name: "theme",
        file: include_str!("../../../registry/theme/theme-rust.css"),
    },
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

pub fn default_preset() -> &'static Preset {
    &PRESETS[0]
}

pub fn preset_of(name: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|preset| preset.name == name)
}

fn colour_lines_of(block: &str) -> String {
    let mut colours = String::new();
    for line in block.lines() {
        let is_shape = SHAPE_TOKENS.iter().any(|token| line.starts_with(token));
        let is_declaration = line.starts_with("  --");
        let is_colour = is_declaration && !is_shape;
        if is_colour {
            colours.push_str(line);
            colours.push('\n');
        }
    }
    colours
}

fn base_rules() -> String {
    let parts = BASE_THEME.split_once(DARK_BLOCK);
    let (light, rest) = parts.unwrap_or((BASE_THEME, ""));
    let dark = rest.split_once(BLOCK_END).map_or(rest, |(dark, _)| dark);
    let light = colour_lines_of(light);
    let dark = colour_lines_of(dark);
    format!("[data-theme] {{\n{light}}}\n.dark[data-theme], .dark [data-theme] {{\n{dark}}}\n")
}

pub fn preset_rules() -> String {
    let mut rules = base_rules();
    for preset in &PRESETS {
        let preset_rules = scoped(preset.stylesheet(), preset.name);
        rules.push_str(&preset_rules);
    }
    rules
}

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
