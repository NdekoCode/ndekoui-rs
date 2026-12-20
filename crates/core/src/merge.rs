mod class_map;
mod config;
mod generated;
mod modifiers;
mod parse;
mod validators;

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use class_map::ClassMap;
use config::Config;
use parse::ParsedClass;
use validators::is_js_whitespace;

const IMPORTANT_MODIFIER: char = '!';

pub fn cn(parts: &[&str]) -> String {
    let joined = join_parts(parts);
    let merger = merger();
    merger.merge(&joined)
}

fn join_parts(parts: &[&str]) -> String {
    let mut joined = String::new();
    for part in parts {
        if part.is_empty() {
            continue;
        }
        if !joined.is_empty() {
            joined.push(' ');
        }
        joined.push_str(part);
    }
    joined
}

fn merger() -> &'static Merger {
    static MERGER: OnceLock<Merger> = OnceLock::new();
    MERGER.get_or_init(|| Merger::new(&generated::CONFIG))
}

struct Merger {
    class_map: ClassMap,
    conflicting_class_groups: HashMap<&'static str, &'static [&'static str]>,
    conflicting_class_group_modifiers: HashMap<&'static str, &'static [&'static str]>,
    postfix_lookup_class_groups: HashSet<&'static str>,
    order_sensitive_modifiers: HashSet<&'static str>,
}

impl Merger {
    fn new(config: &'static Config) -> Self {
        let class_map = ClassMap::new(config.class_groups);
        let conflicts = config.conflicting_class_groups.iter();
        let modifier_conflicts = config.conflicting_class_group_modifiers.iter();
        let postfix_lookups = config.postfix_lookup_class_groups.iter();
        let order_sensitive = config.order_sensitive_modifiers.iter();
        Self {
            class_map,
            conflicting_class_groups: conflicts.copied().collect(),
            conflicting_class_group_modifiers: modifier_conflicts.copied().collect(),
            postfix_lookup_class_groups: postfix_lookups.copied().collect(),
            order_sensitive_modifiers: order_sensitive.copied().collect(),
        }
    }

    fn merge(&self, class_list: &str) -> String {
        let class_names = split_class_names(class_list);
        let mut taken = HashSet::new();
        let mut kept = Vec::new();
        for class_name in class_names.into_iter().rev() {
            let stays = self.keeps(class_name, &mut taken);
            if stays {
                kept.push(class_name);
            }
        }
        kept.reverse();
        kept.join(" ")
    }

    fn keeps(&self, class_name: &str, taken: &mut HashSet<String>) -> bool {
        let parsed = parse::parse_class_name(class_name);
        let Some((group, has_postfix_modifier)) = self.group_of(&parsed) else {
            return true;
        };
        let modifier_id = self.modifier_id(&parsed);
        let class_id = format!("{modifier_id}{group}");
        let is_new = taken.insert(class_id);
        if !is_new {
            return false;
        }
        let conflicts = self.conflicting_groups(&group, has_postfix_modifier);
        for conflict in conflicts {
            let conflict_id = format!("{modifier_id}{conflict}");
            taken.insert(conflict_id);
        }
        true
    }

    fn group_of(&self, parsed: &ParsedClass) -> Option<(Cow<'static, str>, bool)> {
        let base = parsed.base_class_name;
        let Some(position) = parsed.postfix_position else {
            let group = self.class_map.group_id(base)?;
            return Some((group, false));
        };
        let end = position.min(base.len());
        let without_postfix = base.get(..end).unwrap_or(base);
        let Some(group) = self.class_map.group_id(without_postfix) else {
            let whole_group = self.class_map.group_id(base)?;
            return Some((whole_group, false));
        };
        let looks_up_postfix = self.postfix_lookup_class_groups.contains(group.as_ref());
        if !looks_up_postfix {
            return Some((group, true));
        }
        let Some(with_postfix) = self.class_map.group_id(base) else {
            return Some((group, true));
        };
        let is_other_group = with_postfix != group;
        if is_other_group {
            return Some((with_postfix, false));
        }
        Some((group, true))
    }

    fn modifier_id(&self, parsed: &ParsedClass) -> String {
        let sorted = modifiers::sort(&parsed.modifiers, &self.order_sensitive_modifiers);
        let mut id = sorted.join(":");
        if parsed.has_important_modifier {
            id.push(IMPORTANT_MODIFIER);
        }
        id
    }

    fn conflicting_groups(&self, group: &str, has_postfix_modifier: bool) -> Vec<&'static str> {
        let base = self.conflicting_class_groups.get(group);
        let base_groups = base.copied().unwrap_or_default();
        let mut groups = base_groups.to_vec();
        if has_postfix_modifier {
            let modifier = self.conflicting_class_group_modifiers.get(group);
            let modifier_groups = modifier.copied().unwrap_or_default();
            groups.extend_from_slice(modifier_groups);
        }
        groups
    }
}

fn split_class_names(class_list: &str) -> Vec<&str> {
    let trimmed = class_list.trim_matches(is_js_whitespace);
    let pieces = trimmed.split(is_js_whitespace);
    let mut names = Vec::new();
    for piece in pieces {
        if piece.is_empty() {
            continue;
        }
        names.push(piece);
    }
    if names.is_empty() {
        names.push("");
    }
    names
}
