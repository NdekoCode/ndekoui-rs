//! What a value can read: the variables written in the same class string, then the theme.

use super::length::Expr;
use super::text::{call, matching, split_outside};

/// A variable written by a class such as `dark:[--ring-color:white]`.
#[derive(Clone, Debug)]
pub struct Definition {
    pub path: Vec<String>,
    pub name: String,
    pub value: String,
}

/// The variables a class can see from the state it is written for.
pub struct Context<'a> {
    pub definitions: &'a [Definition],
    pub path: &'a [String],
}

const COLORS: [&str; 45] = [
    "background",
    "foreground",
    "card",
    "card-foreground",
    "popover",
    "popover-foreground",
    "primary",
    "primary-foreground",
    "primary-ink",
    "secondary",
    "secondary-foreground",
    "muted",
    "muted-foreground",
    "accent",
    "accent-foreground",
    "destructive",
    "destructive-foreground",
    "destructive-ink",
    "success",
    "success-foreground",
    "warning",
    "warning-foreground",
    "info",
    "info-foreground",
    "border",
    "input",
    "ring",
    "sidebar",
    "sidebar-foreground",
    "sidebar-primary",
    "sidebar-primary-foreground",
    "sidebar-accent",
    "sidebar-accent-foreground",
    "sidebar-border",
    "sidebar-ring",
    "chart-1",
    "chart-2",
    "chart-3",
    "chart-4",
    "chart-5",
    "series-1",
    "series-2",
    "series-3",
    "series-4",
    "series-5",
];

const LENGTHS: [(&str, &str); 6] = [
    ("hairline", "theme().hairline"),
    ("radius-sm", "theme().radius_sm"),
    ("radius-md", "theme().radius_md"),
    ("radius-lg", "theme().radius_lg"),
    ("radius-xl", "theme().radius_xl"),
    ("radius-2xl", "theme().radius_2xl"),
];

/// The theme's field for a colour name, or None when the theme has no such colour.
pub fn theme_color(name: &str) -> Option<String> {
    let name = name.strip_prefix("color-").unwrap_or(name);
    if !COLORS.contains(&name) {
        return None;
    }
    let field = name.replace('-', "_");
    Some(format!("theme().{field}"))
}

impl Context<'_> {
    pub fn theme_length(&self, name: &str) -> Option<Expr> {
        let name = if name == "radius" { "radius-lg" } else { name };
        let found = LENGTHS.iter().find(|(known, _)| *known == name);
        found.map(|(_, code)| Expr::now(*code))
    }

    /// The text a class of this string gave to the variable, in the closest state.
    pub fn defined(&self, name: &str) -> Option<&str> {
        let visible = self.definitions.iter().filter(|definition| {
            let is_named = definition.name == name;
            let is_seen = definition
                .path
                .iter()
                .all(|variant| self.path.contains(variant));
            is_named && is_seen
        });
        let closest = visible.max_by_key(|definition| definition.path.len())?;
        Some(&closest.value)
    }

    /// Puts the variables of this string in place of `var(--name)`.
    pub fn resolved(&self, text: &str) -> String {
        let mut rest = text;
        let mut result = String::new();
        while let Some(start) = rest.find("var(--") {
            let open = start + "var".len();
            let Some(close) = matching(rest, open) else {
                break;
            };
            result.push_str(&rest[..start]);
            let whole = &rest[start..=close];
            result.push_str(&self.replacement(whole));
            rest = &rest[close + 1..];
        }
        result.push_str(rest);
        result
    }

    fn replacement(&self, whole: &str) -> String {
        let Some((_, arguments)) = call(whole) else {
            return whole.to_string();
        };
        let name = variable_name(arguments);
        match self.defined(name) {
            Some(value) => {
                let is_itself = value.contains(&format!("var(--{name}"));
                if is_itself {
                    return value.to_string();
                }
                self.resolved(value)
            }
            None => whole.to_string(),
        }
    }
}

/// `--tone, red` gives `tone`.
pub fn variable_name(arguments: &str) -> &str {
    let pieces = split_outside(arguments, ',');
    let first = pieces.first().copied().unwrap_or_default().trim();
    first.strip_prefix("--").unwrap_or(first)
}

/// Every variable a text reads, whether it is written `var(--x)` or `(--x)`.
pub fn variables_in(text: &str) -> Vec<&str> {
    let mut names = Vec::new();
    for (start, _) in text.match_indices("(--") {
        let after = &text[start + "(--".len()..];
        let end = after
            .find(|character: char| !character.is_ascii_alphanumeric() && character != '-')
            .unwrap_or(after.len());
        names.push(&after[..end]);
    }
    names
}
