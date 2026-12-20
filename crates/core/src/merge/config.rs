use super::validators::Validator;

#[derive(Clone, Copy)]
pub enum Definition {
    Class(&'static str),
    Value(Validator),
    Prefix(&'static str, &'static [Definition]),
}

pub struct Config {
    pub class_groups: &'static [(&'static str, &'static [Definition])],
    pub conflicting_class_groups: &'static [(&'static str, &'static [&'static str])],
    pub conflicting_class_group_modifiers: &'static [(&'static str, &'static [&'static str])],
    pub postfix_lookup_class_groups: &'static [&'static str],
    pub order_sensitive_modifiers: &'static [&'static str],
}
