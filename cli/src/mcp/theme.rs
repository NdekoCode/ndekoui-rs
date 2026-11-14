//! `get_theme`: the theme every piece depends on, read from its stylesheet:
//! the colour tokens of each mode, the theme variables, and the utilities and
//! keyframes it adds.

use std::mem;

use rmcp::model::CallToolResult;
use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize, Serializer};

use super::{Sources, json_answer};
use crate::flavour::Flavour;

const THEME_ITEM: &str = "theme";
const STYLESHEET_EXTENSION: &str = ".css";
const LIGHT_SELECTOR: &str = ":root";
const DARK_SELECTOR: &str = ".dark";
const THEME_RULE: &str = "@theme";
/// `@theme inline` and the other variants of `@theme`.
const THEME_VARIANT_PREFIX: &str = "@theme ";
const UTILITY_PREFIX: &str = "@utility ";
const KEYFRAMES_PREFIX: &str = "@keyframes ";
const CUSTOM_PROPERTY_PREFIX: &str = "--";
const COLOUR_PREFIX: &str = "color-";
const RADIUS_PREFIX: &str = "radius-";
const EASING_PREFIX: &str = "ease-";
const ANIMATION_PREFIX: &str = "animate-";
const HAIRLINE_PREFIX: &str = "hairline-";
/// Stands for a character that cannot pair with the next one into a comment
/// mark.
const NO_MARK: char = ' ';

/// What each utility of the theme means, from the materials and hairline
/// rules of the design system.
const UTILITY_MEANINGS: [(&str, &str); 7] = [
    (
        "hairline-ring",
        "a one device pixel ring, the outline of cards, fields and menus",
    ),
    ("hairline-border", "a one device pixel border on every side"),
    (
        "chip-3d",
        "an assigned value or a label; set the hue with --chip",
    ),
    ("keycap-3d", "a key, or an icon tile in a list row"),
    (
        "gem-plate",
        "a kind (issue type, workspace without a logo) holding a white glyph; set the hue with --gem",
    ),
    (
        "surface-raised",
        "a floating layer: menu, popover, select, dialog",
    ),
    (
        "surface-brand",
        "the one lifted object of a block, such as a timer card or a featured plan",
    ),
];
const HAIRLINE_SIDE_MEANING: &str =
    "a one device pixel line on one side or between children, for separators";

const RULES: [&str; 3] = [
    "Colours are full values mapped through @theme inline, so bg-primary, text-primary-ink and color-mix(in oklab, var(--primary) ...) all work.",
    "--primary is a fill (the one primary action, checked controls, indicators); brand text uses text-primary-ink, which passes AA on both themes.",
    "Every primitive, component, block, template and motion piece lists theme as a registry dependency, so cargo ndekoui installs it with the first one.",
];

#[derive(Deserialize, JsonSchema)]
pub struct ThemeArguments {
    /// The framework of the items: leptos or dioxus. Defaults to the framework of the project the server runs in.
    framework: Option<Flavour>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ThemeAnswer<'a> {
    framework: Flavour,
    name: &'a str,
    description: &'a str,
    install: String,
    tokens: Vec<Token<'a>>,
    tailwind_colours: Vec<&'a str>,
    radius: Variables<'a>,
    easing: Variables<'a>,
    animations: Variables<'a>,
    other_theme_variables: Variables<'a>,
    utilities: Vec<Utility<'a>>,
    keyframes: &'a [String],
    rules: [&'static str; 3],
}

/// A colour token with its value in each mode.
#[derive(Serialize)]
struct Token<'a> {
    name: &'a str,
    light: &'a str,
    dark: Option<&'a str>,
}

#[derive(Serialize)]
struct Utility<'a> {
    name: &'a str,
    meaning: &'static str,
}

/// Theme variables in the stylesheet's order, written as one JSON object
/// keyed by their names without the leading dashes.
#[derive(Default)]
struct Variables<'a>(Vec<(&'a str, &'a str)>);

/// The theme variables other than colours, by scale.
#[derive(Default)]
struct Scales<'a> {
    radius: Variables<'a>,
    easing: Variables<'a>,
    animations: Variables<'a>,
    other: Variables<'a>,
}

/// What the summary reads from the stylesheet, in the order it declares it.
#[derive(Default)]
struct Stylesheet {
    light: Vec<Declaration>,
    dark: Vec<Declaration>,
    theme: Vec<Declaration>,
    utilities: Vec<String>,
    keyframes: Vec<String>,
}

struct Declaration {
    name: String,
    value: String,
}

/// Where the reader stands in the stylesheet's text.
#[derive(Clone, Copy, PartialEq)]
enum Context {
    Code,
    Quoted(char),
    Comment,
}

/// Reads a stylesheet one character at a time. Strings and comments may hold
/// braces and semicolons, so the reader tracks them.
struct Reader {
    sheet: Stylesheet,
    /// The preludes of the open blocks, the outermost first.
    blocks: Vec<String>,
    /// The text since the last brace or semicolon.
    pending: String,
    context: Context,
    /// The character before this one, for the two-character comment marks.
    previous: char,
    /// Whether the previous character was a backslash outside a comment.
    is_escaped: bool,
}

pub fn answer(sources: &Sources, arguments: &ThemeArguments) -> Result<CallToolResult, String> {
    let flavour = sources.framework(arguments.framework)?;
    let item = sources.registry.named_item(flavour, THEME_ITEM)?;
    let mut stylesheets = item.files.iter();
    let found = stylesheets.find(|file| file.target.ends_with(STYLESHEET_EXTENSION));
    let Some(stylesheet) = found else {
        return Err(format!(
            "The {} theme item has no stylesheet.",
            flavour.title()
        ));
    };
    let sheet = Stylesheet::read(&stylesheet.content);
    let (tailwind_colours, scales) = split_theme_variables(&sheet.theme);
    let names = [THEME_ITEM];
    let answer = ThemeAnswer {
        framework: flavour,
        name: &item.name,
        description: &item.description,
        install: sources.add_command(flavour, &names),
        tokens: sheet.tokens(),
        tailwind_colours,
        radius: scales.radius,
        easing: scales.easing,
        animations: scales.animations,
        other_theme_variables: scales.other,
        utilities: utilities_of(&sheet.utilities),
        keyframes: &sheet.keyframes,
        rules: RULES,
    };
    json_answer(&answer)
}

/// The Tailwind colours the theme maps, named without `color-`, and its
/// other variables by scale.
fn split_theme_variables(theme: &[Declaration]) -> (Vec<&str>, Scales<'_>) {
    let mut colours = Vec::new();
    let mut scales = Scales::default();
    for declaration in theme {
        let name = declaration.short_name();
        if let Some(colour) = name.strip_prefix(COLOUR_PREFIX) {
            colours.push(colour);
            continue;
        }
        let scale = scales.scale_of(name);
        let value = declaration.value.as_str();
        scale.0.push((name, value));
    }
    (colours, scales)
}

fn utilities_of(names: &[String]) -> Vec<Utility<'_>> {
    let mut utilities = Vec::new();
    for name in names {
        let meaning = meaning_of(name);
        let utility = Utility { name, meaning };
        utilities.push(utility);
    }
    utilities
}

fn meaning_of(utility: &str) -> &'static str {
    for (name, meaning) in UTILITY_MEANINGS {
        if name == utility {
            return meaning;
        }
    }
    let is_hairline = utility.starts_with(HAIRLINE_PREFIX);
    if is_hairline {
        return HAIRLINE_SIDE_MEANING;
    }
    ""
}

fn is_theme_rule(prelude: &str) -> bool {
    let is_plain = prelude == THEME_RULE;
    let is_variant = prelude.starts_with(THEME_VARIANT_PREFIX);
    is_plain || is_variant
}

impl Serialize for Variables<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let entries = self.0.iter().copied();
        serializer.collect_map(entries)
    }
}

impl<'a> Scales<'a> {
    fn scale_of(&mut self, name: &str) -> &mut Variables<'a> {
        if name.starts_with(RADIUS_PREFIX) {
            return &mut self.radius;
        }
        if name.starts_with(EASING_PREFIX) {
            return &mut self.easing;
        }
        if name.starts_with(ANIMATION_PREFIX) {
            return &mut self.animations;
        }
        &mut self.other
    }
}

impl Stylesheet {
    fn read(css: &str) -> Self {
        let mut reader = Reader::new();
        for character in css.chars() {
            reader.take(character);
        }
        reader.sheet
    }

    /// The light tokens, each with its dark value when the dark mode sets it.
    fn tokens(&self) -> Vec<Token<'_>> {
        let mut tokens = Vec::new();
        for declaration in &self.light {
            let dark = self.dark_value(&declaration.name);
            let token = Token {
                name: &declaration.name,
                light: &declaration.value,
                dark,
            };
            tokens.push(token);
        }
        tokens
    }

    fn dark_value(&self, name: &str) -> Option<&str> {
        let found = self.dark.iter().find(|dark| dark.name == name);
        found.map(|dark| dark.value.as_str())
    }
}

impl Declaration {
    fn short_name(&self) -> &str {
        let name = self.name.as_str();
        let short = name.strip_prefix(CUSTOM_PROPERTY_PREFIX);
        short.unwrap_or(name)
    }
}

impl Reader {
    fn new() -> Self {
        Self {
            sheet: Stylesheet::default(),
            blocks: Vec::new(),
            pending: String::new(),
            context: Context::Code,
            previous: NO_MARK,
            is_escaped: false,
        }
    }

    fn take(&mut self, character: char) {
        let previous = mem::replace(&mut self.previous, character);
        match self.context {
            Context::Comment => self.take_in_comment(character, previous),
            Context::Quoted(quote) => self.take_in_quotes(character, quote),
            Context::Code => self.take_in_code(character, previous),
        }
    }

    /// `*/` closes the comment. Its slash cannot open another one with a
    /// star that follows.
    fn take_in_comment(&mut self, character: char, previous: char) {
        let closes = previous == '*' && character == '/';
        if closes {
            self.context = Context::Code;
            self.previous = NO_MARK;
        }
    }

    fn take_in_quotes(&mut self, character: char, quote: char) {
        self.pending.push(character);
        if self.is_escaped {
            self.is_escaped = false;
            return;
        }
        if character == '\\' {
            self.is_escaped = true;
            return;
        }
        if character == quote {
            self.context = Context::Code;
        }
    }

    /// `/*` opens a comment. Its star cannot close it with a slash that
    /// follows, and an escaped character pairs with nothing.
    fn take_in_code(&mut self, character: char, previous: char) {
        if self.is_escaped {
            self.is_escaped = false;
            self.previous = NO_MARK;
            self.pending.push(character);
            return;
        }
        let opens_comment = previous == '/' && character == '*';
        if opens_comment {
            self.pending.pop();
            self.context = Context::Comment;
            self.previous = NO_MARK;
            return;
        }
        match character {
            '\\' => {
                self.is_escaped = true;
                self.pending.push(character);
            }
            '"' | '\'' => {
                self.context = Context::Quoted(character);
                self.pending.push(character);
            }
            '{' => self.open_block(),
            '}' => self.close_block(),
            ';' => self.end_declaration(),
            _ => self.pending.push(character),
        }
    }

    fn open_block(&mut self) {
        let text = mem::take(&mut self.pending);
        let prelude = text.trim().to_string();
        let is_top_level = self.blocks.is_empty();
        let utility = prelude.strip_prefix(UTILITY_PREFIX);
        if let Some(name) = utility
            && is_top_level
        {
            let trimmed = name.trim();
            self.sheet.utilities.push(trimmed.to_string());
        }
        let keyframes = prelude.strip_prefix(KEYFRAMES_PREFIX);
        if let Some(name) = keyframes {
            let trimmed = name.trim();
            self.sheet.keyframes.push(trimmed.to_string());
        }
        self.blocks.push(prelude);
    }

    fn close_block(&mut self) {
        self.end_declaration();
        self.blocks.pop();
    }

    /// Keeps a custom property declared right inside `:root`, `.dark` or
    /// `@theme`. A `:root` inside a media query only tunes a value for some
    /// screens, so it is left out.
    fn end_declaration(&mut self) {
        let text = mem::take(&mut self.pending);
        let Some((name, value)) = text.split_once(':') else {
            return;
        };
        let name = name.trim();
        let is_custom_property = name.starts_with(CUSTOM_PROPERTY_PREFIX);
        if !is_custom_property {
            return;
        }
        let [block] = self.blocks.as_slice() else {
            return;
        };
        let is_light = block == LIGHT_SELECTOR;
        let is_dark = block == DARK_SELECTOR;
        let is_theme = is_theme_rule(block);
        let declaration = Declaration {
            name: name.to_string(),
            value: value.trim().to_string(),
        };
        if is_light {
            self.sheet.light.push(declaration);
        } else if is_dark {
            self.sheet.dark.push(declaration);
        } else if is_theme {
            self.sheet.theme.push(declaration);
        }
    }
}
