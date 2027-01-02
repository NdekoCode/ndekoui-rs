//! Tailwind class strings and inline CSS, written as `Look` code.

mod color;
mod context;
mod coverage;
mod declaration;
mod grid;
mod length;
mod paint;
mod scope;
mod text;
mod utility;
mod variant;
mod words;

pub use coverage::coverage;

use context::{Context, Definition, variables_in};
use declaration::declaration;
use scope::{Scope, Written};
use text::split_outside;
use utility::Reading;
use variant::{Level, Variant};

const START: &str = "Look::new()";

pub struct Translated {
    /// One Rust expression of type `Look`.
    pub code: String,
    /// The classes, or the declarations, that have no code. They are left out of `code`.
    pub unknown: Vec<String>,
}

/// A class cut into its states and what it does there.
struct Class<'a> {
    whole: &'a str,
    levels: Vec<Level>,
    utility: &'a str,
}

/// The variables that a utility of the theme reads without naming them.
const HIDDEN_READS: [(&str, &str); 4] = [
    ("chip-3d", "chip"),
    ("gem-plate", "gem"),
    ("mesh-fill", "mesh"),
    ("grain-wash", "wash"),
];

/// The variables only read by the element that writes them: they are resolved, never published.
const OWN_VARIABLES: [&str; 5] = ["ring-color", "chip", "gem", "mesh", "wash"];

/// `flex gap-2 hover:bg-foreground/5` becomes
/// `Look::new().flex().gap_2().hover(|look| look.bg(theme().foreground.opacity(0.05)))`.
/// A word with a Rust format argument in it is unknown: the caller splits those out first.
pub fn look_of(classes: &str) -> Translated {
    let mut unknown = Vec::new();
    let mut plain = Vec::new();
    let mut important = Vec::new();
    for whole in classes.split_whitespace() {
        let is_important = whole.starts_with('!') || whole.ends_with('!');
        let class = match read_class(whole) {
            Ok(Some(class)) => class,
            Ok(None) => continue,
            Err(()) => {
                unknown.push(whole.to_string());
                continue;
            }
        };
        if is_important {
            important.push(class);
        } else {
            plain.push(class);
        }
    }
    plain.append(&mut important);

    let definitions: Vec<Definition> = plain.iter().filter_map(definition).collect();
    let mut written = Vec::new();
    for class in &plain {
        let is_own = is_own_definition(class, &plain);
        if is_own {
            continue;
        }
        for levels in readings(class, &plain) {
            let path: Vec<String> = levels.iter().map(|level| level.open.clone()).collect();
            let context = Context {
                definitions: &definitions,
                path: &path,
            };
            let ops = match utility::read(class.utility, &context) {
                Reading::Ops(ops) => ops,
                Reading::Nothing => continue,
                Reading::Unknown => {
                    unknown.push(class.whole.to_string());
                    break;
                }
            };
            written.push(Written {
                class: class.whole,
                levels,
                ops,
            });
        }
    }
    let scope = folded(written, &mut unknown);
    Translated {
        code: scope.chain(START, &[]),
        unknown,
    }
}

/// A class that would write nothing, or a wrong place, is left out and told.
fn folded(written: Vec<Written>, unknown: &mut Vec<String>) -> Scope {
    let failed: Vec<bool> = written
        .iter()
        .map(|one| one.is_disturbed(&written) || one.is_incomplete(&written))
        .collect();
    let mut scope = Scope::default();
    for (one, has_failed) in written.into_iter().zip(failed) {
        if has_failed {
            unknown.push(one.class.to_string());
            continue;
        }
        let state = scope.at(&one.levels);
        for op in one.ops {
            state.add(op);
        }
    }
    scope
}

/// `height: 12px; opacity: .5; width: {percent}%` as a `Look`.
/// `{expression}` stands for a Rust value: with a unit or where CSS wants a number it is cast to
/// `f32`, alone in a length or a colour it is passed as it is. `{}` has no name, so it is unknown.
pub fn style_of(declarations: &str) -> Translated {
    let mut unknown = Vec::new();
    let mut pairs = Vec::new();
    for text in split_outside(declarations, ';') {
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        match text.split_once(':') {
            Some((property, value)) => pairs.push((text, property.trim(), value.trim())),
            None => unknown.push(text.to_string()),
        }
    }
    let definitions: Vec<Definition> = pairs
        .iter()
        .filter_map(|(_, property, value)| {
            let name = property.strip_prefix("--")?;
            Some(Definition {
                path: Vec::new(),
                name: name.to_string(),
                value: (*value).to_string(),
            })
        })
        .collect();
    let context = Context {
        definitions: &definitions,
        path: &[],
    };
    let mut written = Vec::new();
    for (text, property, value) in pairs {
        match declaration(property, value, &context) {
            Reading::Ops(ops) => written.push(Written {
                class: text,
                levels: Vec::new(),
                ops,
            }),
            Reading::Nothing => {}
            Reading::Unknown => unknown.push(text.to_string()),
        }
    }
    let scope = folded(written, &mut unknown);
    let mut code = scope.chain(START, &[]);
    let has_arguments = declarations.contains('{');
    if has_arguments {
        code = code.replace(".using(|", ".using(move |");
    }
    Translated { code, unknown }
}

/// None for a class whose state never happens in a desktop window.
fn read_class(whole: &str) -> Result<Option<Class<'_>>, ()> {
    let bare = whole.trim_start_matches('!').trim_end_matches('!');
    let mut pieces = split_outside(bare, ':');
    let utility = pieces.pop().ok_or(())?;
    let utility = utility.trim_start_matches('!');
    let mut levels = Vec::new();
    for piece in pieces {
        match variant::read(piece).ok_or(())? {
            Variant::Always => {}
            Variant::Never => return Ok(None),
            Variant::Levels(more) => levels.extend(more),
        }
    }
    Ok(Some(Class {
        whole,
        levels,
        utility,
    }))
}

/// `[--tone:var(--info)]`: the variable and its value.
fn definition(class: &Class) -> Option<Definition> {
    let inner = class.utility.strip_prefix("[--")?.strip_suffix(']')?;
    let (name, value) = inner.split_once(':')?;
    Some(Definition {
        path: class
            .levels
            .iter()
            .map(|level| level.open.clone())
            .collect(),
        name: name.to_string(),
        value: value.replace('_', " "),
    })
}

fn is_own_definition(class: &Class, classes: &[Class]) -> bool {
    let Some(definition) = definition(class) else {
        return false;
    };
    let is_own = OWN_VARIABLES.contains(&definition.name.as_str());
    is_own
        && classes
            .iter()
            .any(|other| reads(other.utility, &definition.name))
}

fn reads(utility: &str, variable: &str) -> bool {
    let is_definition = utility.starts_with(&format!("[--{variable}:"));
    if is_definition {
        return false;
    }
    let is_hidden_read = HIDDEN_READS.contains(&(utility, variable));
    let color = utility.split_once('-').map(|(_, color)| color);
    let color = color.and_then(|color| color.split('/').next());
    is_hidden_read || color == Some(variable) || variables_in(utility).contains(&variable)
}

/// The states a class is written for: its own, and each state that changes a variable it reads.
fn readings(class: &Class, classes: &[Class]) -> Vec<Vec<Level>> {
    let mut readings = vec![class.levels.clone()];
    for other in classes {
        let Some(definition) = definition(other) else {
            continue;
        };
        let is_seen = other
            .levels
            .iter()
            .all(|level| class.levels.contains(level));
        if is_seen || !reads(class.utility, &definition.name) {
            continue;
        }
        let mut levels = other.levels.clone();
        let own = class
            .levels
            .iter()
            .filter(|level| !other.levels.contains(level));
        levels.extend(own.cloned());
        if !readings.contains(&levels) {
            readings.push(levels);
        }
    }
    readings
}
