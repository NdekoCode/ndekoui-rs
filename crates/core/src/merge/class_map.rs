//! tailwind-merge's class map: a tree of the parts of class names, split at
//! each `-`, built once from the config. It gives the group of a class.

use std::borrow::Cow;
use std::collections::HashMap;

use super::config::Definition;
use super::validators::Validator;

const PART_SEPARATOR: char = '-';
/// Two dots, because tailwind-merge's plugins prefix their groups with one.
const ARBITRARY_PROPERTY_PREFIX: &str = "arbitrary..";

#[derive(Default)]
struct Part {
    next: HashMap<&'static str, Part>,
    validators: Vec<(Validator, &'static str)>,
    group: Option<&'static str>,
}

pub struct ClassMap {
    root: Part,
}

impl ClassMap {
    pub fn new(class_groups: &'static [(&'static str, &'static [Definition])]) -> Self {
        let mut root = Part::default();
        for &(group, definitions) in class_groups {
            add_definitions(&mut root, definitions, group);
        }
        Self { root }
    }

    /// The group of a class without its variants, or `None` when Tailwind
    /// does not know it.
    pub fn group_id(&self, class_name: &str) -> Option<Cow<'static, str>> {
        let opens_bracket = class_name.starts_with('[');
        let closes_bracket = class_name.ends_with(']');
        let is_arbitrary_property = opens_bracket && closes_bracket;
        if is_arbitrary_property {
            let group = arbitrary_property_group(class_name)?;
            return Some(Cow::Owned(group));
        }
        let parts: Vec<&str> = class_name.split(PART_SEPARATOR).collect();
        // `-inset-1` splits into an empty part first; the minus is skipped.
        let starts_empty = parts[0].is_empty();
        let has_more_parts = parts.len() > 1;
        let is_negative = starts_empty && has_more_parts;
        let start = usize::from(is_negative);
        let group = group_in(&self.root, &parts, start)?;
        Some(Cow::Borrowed(group))
    }
}

/// `[mask-type:luminance]` belongs to the group of its property.
fn arbitrary_property_group(class_name: &str) -> Option<String> {
    let opened = class_name.strip_prefix('[')?;
    let content = opened.strip_suffix(']')?;
    let (property, _) = content.split_once(':')?;
    if property.is_empty() {
        return None;
    }
    let group = format!("{ARBITRARY_PROPERTY_PREFIX}{property}");
    Some(group)
}

/// Walks the parts from `start`. A deeper match wins; otherwise the
/// validators of this part try the rest of the name, in order.
fn group_in(part: &Part, parts: &[&str], start: usize) -> Option<&'static str> {
    let Some(&current) = parts.get(start) else {
        return part.group;
    };
    if let Some(next) = part.next.get(current) {
        let found = group_in(next, parts, start + 1);
        if found.is_some() {
            return found;
        }
    }
    if part.validators.is_empty() {
        return None;
    }
    let rest_parts = &parts[start..];
    let rest = rest_parts.join("-");
    for &(validator, group) in &part.validators {
        let accepts = validator.accepts(&rest);
        if accepts {
            return Some(group);
        }
    }
    None
}

fn add_definitions(part: &mut Part, definitions: &'static [Definition], group: &'static str) {
    for definition in definitions {
        match *definition {
            Definition::Class(path) => add_class(part, path, group),
            Definition::Value(validator) => part.validators.push((validator, group)),
            Definition::Prefix(prefix, nested) => {
                let target = part_at(part, prefix);
                add_definitions(target, nested, group);
            }
        }
    }
}

fn add_class(part: &mut Part, path: &'static str, group: &'static str) {
    if path.is_empty() {
        part.group = Some(group);
        return;
    }
    let target = part_at(part, path);
    target.group = Some(group);
}

fn part_at<'a>(part: &'a mut Part, path: &'static str) -> &'a mut Part {
    let mut current = part;
    for segment in path.split(PART_SEPARATOR) {
        let entry = current.next.entry(segment);
        current = entry.or_default();
    }
    current
}
