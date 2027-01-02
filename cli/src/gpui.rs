use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use crate::install;
use crate::project::Project;
use crate::registry::Item;
use crate::tailwind::THEME_TYPE;
use crate::writes::Writes;

const BINARY_ROOT: &str = "src/main.rs";
const LIBRARY_ROOT: &str = "src/lib.rs";
const BASE_THEME: &str = "theme";
const BASE_PRESET: &str = "rust";
const PRESET_PREFIX: &str = "theme-";
const PRESET_OPENING: &str = "Theme::preset(\"";
const OWN_PREFIX: &str = "@ndeko/";
const QUOTE: char = '"';
const START_CALL: &str = "gpui_base::init(";
const THEME_CALL: &str = "Theme::apply(";
const ROOT_CALL: &str = "Root::new(";
const START_LINE: &str = "gpui_base::init(cx);";
const ROOT_LINE: &str = "cx.new(|cx| gpui_base::Root::new(view, window, cx))";

/// The calls a GPUI app makes in the file that starts it.
pub struct Setup {
    pub target: String,
    /// The preset the file now names, when the command changes it.
    pub preset: Option<String>,
    pub to_add: Vec<Call>,
    path: PathBuf,
}

pub struct Call {
    pub place: &'static str,
    pub line: String,
}

/// `asked` holds the names given to the command, without the items they need.
pub fn plan(project: &Project, items: &[Item], asked: &[String]) -> Result<Setup, String> {
    let target = entry_file(project);
    install::check_inside(&project.root, &target)?;
    let path = project.root.join(&target);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
        Err(error) => return Err(format!("Cannot read {target}: {error}")),
    };

    let wanted = asked_preset(items, asked);
    let has_preset = text.contains(PRESET_OPENING);
    let is_changed = wanted
        .as_deref()
        .is_some_and(|preset| with_preset(&text, preset) != text);
    let has_theme = text.contains(THEME_CALL);
    let is_open = wanted.is_some() || !has_theme;
    let needs_theme = is_open && !has_preset;
    let named = wanted.unwrap_or_else(|| BASE_PRESET.to_string());

    let mut to_add = Vec::new();
    let starts = text.contains(START_CALL);
    if !starts {
        to_add.push(Call {
            place: "when the app starts",
            line: START_LINE.to_string(),
        });
    }
    if needs_theme {
        let theme = "ndekoui_gpui::theme::Theme";
        to_add.push(Call {
            place: "after it, for the colours",
            line: format!("{theme}::apply(cx, {theme}::preset(\"{named}\", is_dark));"),
        });
    }
    let has_root = text.contains(ROOT_CALL);
    if !has_root {
        to_add.push(Call {
            place: "around the window's view",
            line: ROOT_LINE.to_string(),
        });
    }
    Ok(Setup {
        target,
        preset: is_changed.then_some(named),
        to_add,
        path,
    })
}

/// Runs after the `mod` lines are written, which may be in the same file.
pub fn apply(setup: &Setup, writes: &mut Writes) -> Result<(), String> {
    let Some(preset) = &setup.preset else {
        return Ok(());
    };
    let target = &setup.target;
    let text = fs::read_to_string(&setup.path)
        .map_err(|error| format!("Cannot read {target}: {error}"))?;
    let content = with_preset(&text, preset);
    writes.write(&setup.path, target, &content)
}

fn entry_file(project: &Project) -> String {
    let has_binary = project.root.join(BINARY_ROOT).is_file();
    let has_library = project.root.join(LIBRARY_ROOT).is_file();
    let is_library_alone = has_library && !has_binary;
    if is_library_alone {
        return LIBRARY_ROOT.to_string();
    }
    BINARY_ROOT.to_string()
}

fn asked_preset(items: &[Item], asked: &[String]) -> Option<String> {
    let mut preset = None;
    for written in asked {
        let name = written.strip_prefix(OWN_PREFIX).unwrap_or(written);
        let item = items.iter().find(|item| item.name == name);
        let is_theme = item.is_some_and(is_own_theme);
        if is_theme {
            preset = Some(preset_of(name));
        }
    }
    preset
}

fn is_own_theme(item: &Item) -> bool {
    let is_theme = item.item_type == THEME_TYPE;
    let is_own = item.origin.is_none();
    is_theme && is_own
}

pub fn preset_of(theme: &str) -> String {
    let is_base = theme == BASE_THEME;
    if is_base {
        return BASE_PRESET.to_string();
    }
    let preset = theme.strip_prefix(PRESET_PREFIX);
    preset.unwrap_or(theme).to_string()
}

fn with_preset(text: &str, preset: &str) -> String {
    let mut pieces = text.split(PRESET_OPENING);
    let mut content = pieces.next().unwrap_or_default().to_string();
    for piece in pieces {
        content.push_str(PRESET_OPENING);
        let Some(end) = piece.find(QUOTE) else {
            content.push_str(piece);
            continue;
        };
        content.push_str(preset);
        content.push_str(&piece[end..]);
    }
    content
}
