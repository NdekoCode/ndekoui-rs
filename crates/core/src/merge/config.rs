//! The shape of tailwind-merge's config, as `generated.rs` writes it.

use super::validators::Validator;

/// One entry of a class group.
#[derive(Clone, Copy)]
pub enum Definition {
    /// A class, or what follows the prefixes around it. An empty string
    /// stands for the prefix itself, as `@container` does.
    Class(&'static str),
    /// Any value the validator accepts, after the prefixes around it.
    Value(Validator),
    /// The entries that follow this prefix and a `-`.
    Prefix(&'static str, &'static [Definition]),
}

pub struct Config {
    /// The class groups, in tailwind-merge's order: a later group takes a
    /// class two groups list, and an earlier validator is tried first.
    pub class_groups: &'static [(&'static str, &'static [Definition])],
    /// The groups a class of each group overrides: `p` overrides `px`.
    pub conflicting_class_groups: &'static [(&'static str, &'static [&'static str])],
    /// The groups a class overrides when it has a postfix: `text-lg/7` sets
    /// the line height too.
    pub conflicting_class_group_modifiers: &'static [(&'static str, &'static [&'static str])],
    /// The groups whose classes are looked up again with their postfix.
    pub postfix_lookup_class_groups: &'static [&'static str],
    /// The variants whose place matters, such as `before`.
    pub order_sensitive_modifiers: &'static [&'static str],
}
