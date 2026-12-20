use std::collections::HashMap;
use std::path::Path;

use crate::npm::Locked;

pub const PACKAGE: &str = "@hugeicons/core-free-icons";
const SCRIPT_FOLDER: &str = "package/dist/esm/";
const SCRIPT_EXTENSION: &str = ".js";
const INDEX: &str = "index";

pub struct Element {
    pub tag: String,
    pub attributes: Vec<(String, String)>,
}

pub struct Package {
    exports: HashMap<String, String>,
    scripts: HashMap<String, String>,
}

impl Package {
    pub fn open(tarball: &Path, locked: &Locked) -> Result<Self, String> {
        let files = locked.open(tarball, is_script)?;
        let scripts = scripts_by_stem(files);
        let index = scripts
            .get(INDEX)
            .ok_or("The tarball has no dist/esm/index.js")?;
        let exports = parse_index(index)?;
        Ok(Self { exports, scripts })
    }

    pub fn glyph(&self, name: &str) -> Result<Vec<Element>, String> {
        let stem = self
            .exports
            .get(name)
            .ok_or_else(|| format!("{PACKAGE} does not export {name}"))?;
        let source = self
            .scripts
            .get(stem)
            .ok_or_else(|| format!("{PACKAGE} has no dist/esm/{stem}.js"))?;
        parse_glyph(stem, source)
    }
}

fn is_script(path: &str) -> bool {
    let is_in_scripts = path.starts_with(SCRIPT_FOLDER);
    let is_script_file = path.ends_with(SCRIPT_EXTENSION);
    is_in_scripts && is_script_file
}

fn scripts_by_stem(sources: HashMap<String, String>) -> HashMap<String, String> {
    let mut scripts = HashMap::new();
    for (path, source) in sources {
        let Some(file) = path.strip_prefix(SCRIPT_FOLDER) else {
            continue;
        };
        let Some(stem) = file.strip_suffix(SCRIPT_EXTENSION) else {
            continue;
        };
        scripts.insert(stem.to_string(), source);
    }
    scripts
}

fn parse_index(index: &str) -> Result<HashMap<String, String>, String> {
    let mut exports = HashMap::new();
    for line in index.lines() {
        let is_export = line.starts_with("export ");
        if !is_export {
            continue;
        }
        let (names, stem) =
            parse_index_line(line).ok_or_else(|| format!("Unexpected line in index.js: {line}"))?;
        for name in names {
            let previous = exports.insert(name, stem.clone());
            if previous.is_some() {
                return Err(format!("index.js exports a name twice: {line}"));
            }
        }
    }
    Ok(exports)
}

fn parse_index_line(line: &str) -> Option<(Vec<String>, String)> {
    let rest = line.strip_prefix("export { ")?;
    let (list, source) = rest.split_once(" } from './")?;
    let stem = source.strip_suffix(".js';")?;
    let mut names = Vec::new();
    for item in list.split(", ") {
        let name = item.strip_prefix("default as ")?;
        names.push(name.to_string());
    }
    Some((names, stem.to_string()))
}

fn parse_glyph(stem: &str, source: &str) -> Result<Vec<Element>, String> {
    let opening = format!("const {stem} = [");
    let mut lines = source.lines();
    let first = lines.next();
    if first != Some(opening.as_str()) {
        return Err(format!(
            "dist/esm/{stem}.js does not start with `{opening}`"
        ));
    }

    let mut elements = Vec::new();
    for line in lines {
        if line == "];" {
            return Ok(elements);
        }
        let element = parse_element(line)
            .ok_or_else(|| format!("Unexpected line in dist/esm/{stem}.js: {line}"))?;
        elements.push(element);
    }
    Err(format!("dist/esm/{stem}.js has no closing `];`"))
}

fn parse_element(line: &str) -> Option<Element> {
    let trimmed = line.trim();
    let without_comma = trimmed.strip_suffix(',').unwrap_or(trimmed);
    let opened = without_comma.strip_prefix("[\"")?;
    let inner = opened.strip_suffix(" }]")?;
    let (tag, attributes_text) = inner.split_once("\", { ")?;
    let attributes = parse_attributes(attributes_text)?;
    Some(Element {
        tag: tag.to_string(),
        attributes,
    })
}

fn parse_attributes(text: &str) -> Option<Vec<(String, String)>> {
    let mut attributes = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let (key, after_key) = rest.split_once(": \"")?;
        let (value, after_value) = after_key.split_once('"')?;
        let is_plain_key = key
            .chars()
            .all(|character| character.is_ascii_alphanumeric());
        let has_escape = value.contains('\\');
        if !is_plain_key || has_escape {
            return None;
        }
        attributes.push((key.to_string(), value.to_string()));
        rest = after_value.strip_prefix(", ").unwrap_or(after_value);
    }
    Some(attributes)
}
