//! `cargo xtask sync-icons` writes the icons of both flavour crates from
//! ndekoui's `registry/ndeko/lib/icons.tsx`, at the commit `parity.json`
//! follows, and from the Hugeicons package ndekoui locks:
//!
//! - `crates/leptos/src/icons/generated.rs`;
//! - `crates/dioxus/src/icons/generated.rs`.
//!
//! Every icon keeps ndekoui's name. Its glyph is drawn the way Hugeicons'
//! React component draws it with a stroke width: each element gets
//! `stroke="currentColor"` and the icon's stroke width, in place when the
//! glyph sets them and after its other attributes otherwise.
//!
//! With `--check`, nothing is written, and the task fails when a file differs.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::hugeicons::{self, Element, Package};
use crate::npm;
use crate::upstream::Upstream;
use crate::workspace::{self, is_unchanged};

const ICON_FILE: &str = "registry/ndeko/lib/icons.tsx";
const LOCK_FILE: &str = "pnpm-lock.yaml";
const GLYPH_IMPORT_START: &str = "import {";
const GLYPH_IMPORT_END: &str = "} from '@hugeicons/core-free-icons';";
const EXPORT_START: &str = "export const ";
const ICON_FACTORY: &str = "/* @__PURE__ */ createIcon(";
const LEPTOS_TARGET: &str = "crates/leptos/src/icons/generated.rs";
const DIOXUS_TARGET: &str = "crates/dioxus/src/icons/generated.rs";
const CURRENT_COLOR: &str = "currentColor";
const DROPPED_KEY: &str = "key";
const SVG_TAGS: [&str; 7] = [
    "path", "circle", "ellipse", "rect", "line", "polyline", "polygon",
];

/// The attribute React writes for each key Hugeicons uses.
const ATTRIBUTE_NAMES: [(&str, &str); 17] = [
    ("d", "d"),
    ("cx", "cx"),
    ("cy", "cy"),
    ("r", "r"),
    ("rx", "rx"),
    ("ry", "ry"),
    ("x", "x"),
    ("y", "y"),
    ("width", "width"),
    ("height", "height"),
    ("fill", "fill"),
    ("fillRule", "fill-rule"),
    ("clipRule", "clip-rule"),
    ("stroke", "stroke"),
    ("strokeWidth", "stroke-width"),
    ("strokeLinecap", "stroke-linecap"),
    ("strokeLinejoin", "stroke-linejoin"),
];

const LEPTOS_IMPORTS: &str = "
use leptos::prelude::*;

use super::{IconProps, draw};
";

const DIOXUS_IMPORTS: &str = "
use dioxus::prelude::*;

use super::{IconProps, draw};
";

/// An icon of ndekoui and the Hugeicons glyph it draws.
struct NamedIcon {
    name: String,
    glyph: String,
}

enum Value {
    Text(String),
    StrokeWidth,
}

struct Attribute {
    name: &'static str,
    value: Value,
}

struct DrawnElement {
    tag: String,
    attributes: Vec<Attribute>,
}

struct Glyph {
    function: String,
    elements: Vec<DrawnElement>,
}

struct Settings {
    workspace: PathBuf,
    ndekoui: PathBuf,
    hugeicons: Option<PathBuf>,
    check: bool,
}

impl Settings {
    fn parse(options: &[String]) -> Result<Self, String> {
        let workspace = workspace::root()?;
        let mut ndekoui = workspace::default_ndekoui(&workspace)?;
        let mut hugeicons = None;
        let mut check = false;

        let mut remaining = options.iter();
        while let Some(option) = remaining.next() {
            match option.as_str() {
                "--check" => check = true,
                "--ndekoui" => {
                    let path = remaining.next().ok_or("--ndekoui needs a path")?;
                    ndekoui = PathBuf::from(path);
                }
                "--hugeicons" => {
                    let path = remaining.next().ok_or("--hugeicons needs a path")?;
                    hugeicons = Some(PathBuf::from(path));
                }
                _ => return Err(format!("Unknown option for sync-icons: {option}")),
            }
        }

        Ok(Self {
            workspace,
            ndekoui,
            hugeicons,
            check,
        })
    }
}

pub fn run(options: &[String]) -> Result<(), String> {
    let settings = Settings::parse(options)?;
    let upstream = Upstream::from_parity(&settings.workspace, settings.ndekoui)?;
    let lock = read_text(&upstream, LOCK_FILE)?;
    let locked = npm::locked(&lock, hugeicons::PACKAGE)?;
    let Some(tarball) = settings.hugeicons else {
        let url = locked.tarball_url();
        return Err(format!(
            "Pass the tarball ndekoui locks with --hugeicons <path>. Download it from {url}"
        ));
    };
    let package = Package::open(&tarball, &locked)?;

    let icon_file = read_text(&upstream, ICON_FILE)?;
    let icons = named_icons(&icon_file)?;
    let glyphs = drawn_glyphs(&icons, &package)?;
    let header = header(&locked.version, &package.copyright);
    let leptos = render_leptos(&header, &icons, &glyphs);
    let dioxus = render_dioxus(&header, &icons, &glyphs);
    let files = [(LEPTOS_TARGET, leptos), (DIOXUS_TARGET, dioxus)];

    if settings.check {
        return check(&settings.workspace, &files);
    }
    let changed = write(&settings.workspace, &files)?;
    let icon_count = icons.len();
    let glyph_count = glyphs.len();
    let commit = upstream.commit();
    let package_name = hugeicons::PACKAGE;
    let version = &locked.version;
    println!(
        "{icon_count} icons, {glyph_count} glyphs from ndekoui {commit} and {package_name} {version}, {changed} files changed"
    );
    Ok(())
}

fn read_text(upstream: &Upstream, path: &str) -> Result<String, String> {
    let bytes = upstream.read(path)?;
    String::from_utf8(bytes).map_err(|error| format!("{path} is not UTF-8: {error}"))
}

fn is_identifier(text: &str) -> bool {
    let has_characters = !text.is_empty();
    let is_clean = text
        .chars()
        .all(|character| character.is_ascii_alphanumeric());
    has_characters && is_clean
}

/// The icons of `icons.tsx`, in its order.
fn named_icons(text: &str) -> Result<Vec<NamedIcon>, String> {
    let aliases = glyph_aliases(text)?;
    let words: Vec<&str> = text.split_whitespace().collect();
    let compact = words.join(" ");
    let mut icons = Vec::new();
    let mut names = HashSet::new();

    for (index, statement) in compact.split(EXPORT_START).enumerate() {
        let is_preamble = index == 0;
        if is_preamble {
            continue;
        }
        let icon = parse_export(statement, &aliases)?;
        let is_new = names.insert(icon.name.clone());
        if !is_new {
            return Err(format!("icons.tsx exports {} twice", icon.name));
        }
        icons.push(icon);
    }
    Ok(icons)
}

/// Maps each alias of the Hugeicons import to the glyph it names.
fn glyph_aliases(text: &str) -> Result<HashMap<String, String>, String> {
    let (before_end, _) = text
        .split_once(GLYPH_IMPORT_END)
        .ok_or("icons.tsx does not import from @hugeicons/core-free-icons")?;
    let (_, list) = before_end
        .rsplit_once(GLYPH_IMPORT_START)
        .ok_or("The Hugeicons import of icons.tsx has no `import {`")?;
    let mut aliases = HashMap::new();

    for item in list.split(',') {
        let entry = item.trim();
        if entry.is_empty() {
            continue;
        }
        let (glyph, alias) = entry
            .split_once(" as ")
            .ok_or_else(|| format!("Unexpected Hugeicons import: {entry}"))?;
        let previous = aliases.insert(alias.to_string(), glyph.to_string());
        if previous.is_some() {
            return Err(format!("icons.tsx imports the alias {alias} twice"));
        }
    }
    Ok(aliases)
}

/// Reads `Name = /* @__PURE__ */ createIcon(Alias, 'Name');`.
fn parse_export(statement: &str, aliases: &HashMap<String, String>) -> Result<NamedIcon, String> {
    let trimmed = statement.trim();
    let unexpected = || format!("Unexpected export in icons.tsx: export const {trimmed}");
    let (name, value) = trimmed.split_once(" = ").ok_or_else(unexpected)?;
    let call = value.strip_prefix(ICON_FACTORY).ok_or_else(unexpected)?;
    let arguments = call.strip_suffix(");").ok_or_else(unexpected)?;
    let (alias, label) = arguments.split_once(',').ok_or_else(unexpected)?;
    let alias = alias.trim();
    let label = label.trim();
    let expected_label = format!("'{name}'");

    let is_valid_name = is_identifier(name);
    let has_own_label = label == expected_label;
    if !is_valid_name || !has_own_label {
        return Err(unexpected());
    }
    let glyph = aliases
        .get(alias)
        .ok_or_else(|| format!("{name} draws {alias}, which icons.tsx does not import"))?;
    Ok(NamedIcon {
        name: name.to_string(),
        glyph: glyph.clone(),
    })
}

/// The glyphs of `icons`, drawn, in the order the icons first use them.
fn drawn_glyphs(icons: &[NamedIcon], package: &Package) -> Result<Vec<Glyph>, String> {
    let mut glyphs = Vec::new();
    let mut functions: HashMap<String, String> = HashMap::new();

    for icon in icons {
        let function = glyph_function(&icon.glyph);
        let owner = functions.get(&function);
        if owner == Some(&icon.glyph) {
            continue;
        }
        if let Some(other) = owner {
            return Err(format!(
                "{} and {other} would both be drawn by `{function}`",
                icon.glyph
            ));
        }
        functions.insert(function.clone(), icon.glyph.clone());

        let elements = package.glyph(&icon.glyph)?;
        let mut drawn = Vec::new();
        for element in &elements {
            let drawn_element = draw_element(&icon.glyph, element)?;
            drawn.push(drawn_element);
        }
        glyphs.push(Glyph {
            function,
            elements: drawn,
        });
    }
    Ok(glyphs)
}

/// The Rust function name of a glyph: `Tick02Icon` becomes `tick_02_icon`.
fn glyph_function(glyph: &str) -> String {
    let characters: Vec<char> = glyph.chars().collect();
    let mut function = String::new();
    for (index, character) in characters.iter().enumerate() {
        let needs_break = starts_word(&characters, index);
        if needs_break {
            function.push('_');
        }
        function.push(character.to_ascii_lowercase());
    }
    function
}

fn starts_word(characters: &[char], index: usize) -> bool {
    if index == 0 {
        return false;
    }
    let current = characters[index];
    let previous = characters[index - 1];
    let is_digit = current.is_ascii_digit();
    let follows_letter = previous.is_ascii_alphabetic();
    if is_digit {
        return follows_letter;
    }
    let is_upper = current.is_ascii_uppercase();
    if !is_upper {
        return false;
    }
    let follows_lower = previous.is_ascii_lowercase();
    let follows_digit = previous.is_ascii_digit();
    let follows_upper = previous.is_ascii_uppercase();
    let next = characters.get(index + 1);
    let next_is_lower = next.is_some_and(char::is_ascii_lowercase);
    let ends_acronym = follows_upper && next_is_lower;
    follows_lower || follows_digit || ends_acronym
}

fn svg_name(key: &str) -> Option<&'static str> {
    let pair = ATTRIBUTE_NAMES.iter().find(|(known, _)| *known == key);
    pair.map(|(_, name)| *name)
}

fn check_value(glyph: &str, value: &str) -> Result<(), String> {
    let breaks_literal = value.contains(['"', '\\', '{', '}']);
    if breaks_literal {
        return Err(format!(
            "{glyph} has a value the generated code cannot hold: {value}"
        ));
    }
    Ok(())
}

fn drawn_value(name: &str, value: &str) -> Value {
    match name {
        "stroke-width" => Value::StrokeWidth,
        "stroke" => Value::Text(CURRENT_COLOR.to_string()),
        _ => Value::Text(value.to_string()),
    }
}

/// Draws one element the way Hugeicons' React component does.
fn draw_element(glyph: &str, element: &Element) -> Result<DrawnElement, String> {
    let tag = element.tag.as_str();
    let is_known_tag = SVG_TAGS.contains(&tag);
    if !is_known_tag {
        return Err(format!(
            "{glyph} has a <{tag}>, which sync-icons does not draw yet"
        ));
    }

    let mut attributes = Vec::new();
    let mut has_stroke = false;
    let mut has_stroke_width = false;
    for (key, value) in &element.attributes {
        if key == DROPPED_KEY {
            continue;
        }
        let name = svg_name(key)
            .ok_or_else(|| format!("{glyph} sets `{key}`, which sync-icons does not draw yet"))?;
        check_value(glyph, value)?;
        if name == "stroke" {
            has_stroke = true;
        }
        if name == "stroke-width" {
            has_stroke_width = true;
        }
        let drawn = drawn_value(name, value);
        attributes.push(Attribute { name, value: drawn });
    }

    if !has_stroke_width {
        attributes.push(Attribute {
            name: "stroke-width",
            value: Value::StrokeWidth,
        });
    }
    if !has_stroke {
        attributes.push(Attribute {
            name: "stroke",
            value: Value::Text(CURRENT_COLOR.to_string()),
        });
    }
    Ok(DrawnElement {
        tag: tag.to_string(),
        attributes,
    })
}

/// The top of each generated file: where it comes from, and the licence of
/// the SVG data it holds.
fn header(version: &str, copyright: &str) -> String {
    let package = hugeicons::PACKAGE;
    format!(
        "\
//! Generated by `cargo xtask sync-icons` from ndekoui's
//! `registry/ndeko/lib/icons.tsx` and the Hugeicons package it locks.
//! Do not edit by hand.
//!
//! SVG data: `{package}` {version}, MIT License, {copyright}.
//! THIRD_PARTY_NOTICES.md holds the full notice.

#![allow(non_snake_case)]
"
    )
}

fn render_leptos(header: &str, icons: &[NamedIcon], glyphs: &[Glyph]) -> String {
    let mut code = String::new();
    code.push_str(header);
    code.push_str(LEPTOS_IMPORTS);
    for icon in icons {
        let item = icon_function(icon, "AnyView");
        code.push_str(&item);
    }
    for glyph in glyphs {
        let item = leptos_glyph(glyph);
        code.push_str(&item);
    }
    code
}

fn render_dioxus(header: &str, icons: &[NamedIcon], glyphs: &[Glyph]) -> String {
    let mut code = String::new();
    code.push_str(header);
    code.push_str(DIOXUS_IMPORTS);
    for icon in icons {
        let item = icon_function(icon, "Element");
        code.push_str(&item);
    }
    for glyph in glyphs {
        let item = dioxus_glyph(glyph);
        code.push_str(&item);
    }
    code
}

fn icon_function(icon: &NamedIcon, output: &str) -> String {
    let name = &icon.name;
    let glyph = &icon.glyph;
    let function = glyph_function(glyph);
    format!(
        "\n/// Draws Hugeicons' `{glyph}`.\npub fn {name}(props: IconProps) -> {output} {{\n    draw(props, {function})\n}}\n"
    )
}

fn leptos_glyph(glyph: &Glyph) -> String {
    let mut body = String::new();
    for element in &glyph.elements {
        let markup = leptos_element(element);
        body.push_str(&markup);
    }
    let function = &glyph.function;
    format!(
        "\nfn {function}(width: Signal<String>) -> impl IntoView {{\n    view! {{\n{body}    }}\n}}\n"
    )
}

fn leptos_element(element: &DrawnElement) -> String {
    let tag = &element.tag;
    let mut lines = vec![format!("        <{tag}")];
    for attribute in &element.attributes {
        let name = attribute.name;
        let line = match &attribute.value {
            Value::Text(text) => format!("            {name}=\"{text}\""),
            Value::StrokeWidth => format!("            {name}=width"),
        };
        lines.push(line);
    }
    lines.push("        />".to_string());
    let joined = lines.join("\n");
    format!("{joined}\n")
}

fn dioxus_glyph(glyph: &Glyph) -> String {
    let mut body = String::new();
    for element in &glyph.elements {
        let markup = dioxus_element(element);
        body.push_str(&markup);
    }
    let function = &glyph.function;
    format!("\nfn {function}(width: &str) -> Element {{\n    rsx! {{\n{body}    }}\n}}\n")
}

fn dioxus_element(element: &DrawnElement) -> String {
    let tag = &element.tag;
    let mut lines = vec![format!("        {tag} {{")];
    for attribute in &element.attributes {
        let name = attribute.name;
        let line = match &attribute.value {
            Value::Text(text) => format!("            \"{name}\": \"{text}\","),
            Value::StrokeWidth => format!("            \"{name}\": \"{{width}}\","),
        };
        lines.push(line);
    }
    lines.push("        }".to_string());
    let joined = lines.join("\n");
    format!("{joined}\n")
}

fn write(workspace: &Path, files: &[(&str, String)]) -> Result<usize, String> {
    let mut changed = 0;
    for (target, content) in files {
        let path = workspace.join(target);
        if is_unchanged(&path, content.as_bytes()) {
            continue;
        }
        let folder = path.parent().ok_or("A target has no folder")?;
        let shown_folder = folder.display();
        fs::create_dir_all(folder)
            .map_err(|error| format!("Cannot create {shown_folder}: {error}"))?;
        let shown = path.display();
        fs::write(&path, content).map_err(|error| format!("Cannot write {shown}: {error}"))?;
        changed += 1;
    }
    Ok(changed)
}

fn check(workspace: &Path, files: &[(&str, String)]) -> Result<(), String> {
    let mut problems = Vec::new();
    for (target, content) in files {
        let path = workspace.join(target);
        if is_unchanged(&path, content.as_bytes()) {
            continue;
        }
        problems.push(format!("{target} is missing or differs from ndekoui"));
    }
    if problems.is_empty() {
        let count = files.len();
        println!("{count} icon files match ndekoui");
        return Ok(());
    }
    let report = problems.join("\n");
    Err(format!(
        "{report}\nRun `cargo xtask sync-icons` to write them."
    ))
}
