use std::collections::BTreeMap;

use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use super::data::{
    ACTIONS, Action, ActionDefinition, ActionKind, CHANNEL_TARGETS, Choice, Condition, FIELDS,
    FieldDefinition, FieldId, PERSON_TARGETS, Rule, TRIGGERS, TargetKind, ValueKind,
};

/// The problems of a rule, each under the id of the row it belongs to.
pub type RuleErrors = BTreeMap<String, &'static str>;

pub const ACTIONS_ERROR_KEY: &str = "actions";

const MONEY_LOCALE: NumberLocale = NumberLocale::EnIe;

const MONEY_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Eur),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const MISSING_VALUE: &str = "…";

/// A row of the rule, known by its id.
pub trait RowItem {
    fn id(&self) -> &str;
}

impl RowItem for Condition {
    fn id(&self) -> &str {
        &self.id
    }
}

impl RowItem for Action {
    fn id(&self) -> &str {
        &self.id
    }
}

pub fn field_of(id: FieldId) -> &'static FieldDefinition {
    let found = FIELDS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&FIELDS[0])
}

pub fn action_definition_of(kind: ActionKind) -> &'static ActionDefinition {
    let found = ACTIONS.iter().find(|candidate| candidate.kind == kind);
    found.unwrap_or(&ACTIONS[0])
}

fn label_in(options: &[Choice], value: &str) -> &'static str {
    let found = options.iter().find(|candidate| candidate.value == value);
    let Some(option) = found else {
        return MISSING_VALUE;
    };
    option.label
}

fn targets_of(target: TargetKind) -> &'static [Choice] {
    match target {
        TargetKind::Person => PERSON_TARGETS,
        TargetKind::Channel => CHANNEL_TARGETS,
    }
}

pub fn target_options_of(kind: ActionKind) -> &'static [Choice] {
    let definition = action_definition_of(kind);
    let Some(target) = definition.target else {
        return &[];
    };
    targets_of(target)
}

fn first_target_of(kind: ActionKind) -> String {
    let options = target_options_of(kind);
    let Some(first) = options.first() else {
        return String::new();
    };
    first.value.to_string()
}

pub fn digits_of(text: &str) -> String {
    let digits = text.chars().filter(char::is_ascii_digit);
    digits.collect()
}

/// The number a field of digits holds; an empty one holds zero, as
/// `Number('')` does.
fn amount_of(value: &str) -> f64 {
    let parsed = value.parse::<f64>();
    parsed.unwrap_or(0.0)
}

/// `amount` as `Intl.NumberFormat('en-IE', { style: 'currency', currency:
/// 'EUR', maximumFractionDigits: 0 })` writes it.
fn money_of(amount: f64) -> String {
    let format = NumberFormat::new(MONEY_LOCALE, &MONEY_FORMAT);
    let Ok(format) = format else {
        return amount.to_string();
    };
    format.format(amount)
}

fn amount_label_of(value: &str) -> String {
    if value.is_empty() {
        return MISSING_VALUE.to_string();
    }
    let amount = amount_of(value);
    money_of(amount)
}

fn value_label_of(condition: &Condition, field: &FieldDefinition) -> String {
    if field.kind == ValueKind::Amount {
        return amount_label_of(&condition.value);
    }
    if field.kind == ValueKind::Choice {
        let label = label_in(field.choices, &condition.value);
        return label.to_string();
    }
    let trimmed = condition.value.trim();
    if trimmed.is_empty() {
        return MISSING_VALUE.to_string();
    }
    format!("“{trimmed}”")
}

pub fn condition_phrase_of(condition: &Condition) -> String {
    let field = field_of(condition.field);
    let operator = label_in(field.operators, condition.operator);
    let value = value_label_of(condition, field);
    format!("{} {operator} {value}", field.noun)
}

pub fn action_phrase_of(action: &Action) -> String {
    let options = target_options_of(action.kind);
    let target = label_in(options, &action.target);
    if action.kind == "ask-approval" {
        return format!("ask {target} to approve");
    }
    if action.kind == "post-channel" {
        return format!("post in {target}");
    }
    if action.kind == "flag-review" {
        return "flag it for review".to_string();
    }
    if action.kind == "decline-payment" {
        return "decline the payment".to_string();
    }
    "require a receipt".to_string()
}

fn list_of(phrases: &[String], joiner: &str) -> String {
    let Some((last, leading)) = phrases.split_last() else {
        return String::new();
    };
    if leading.is_empty() {
        return last.clone();
    }
    let head = leading.join(", ");
    format!("{head} {joiner} {last}")
}

fn joiner_of(rule: &Rule) -> &'static str {
    if rule.match_mode == "any" {
        return "or";
    }
    "and"
}

fn trigger_phrase_of(rule: &Rule) -> &'static str {
    let found = TRIGGERS.iter().find(|option| option.value == rule.trigger);
    let Some(trigger) = found else {
        return MISSING_VALUE;
    };
    trigger.phrase
}

fn actions_phrase_of(rule: &Rule) -> String {
    if rule.actions.is_empty() {
        return "nothing happens yet".to_string();
    }
    let phrases = rule.actions.iter().map(action_phrase_of);
    let phrases: Vec<String> = phrases.collect();
    list_of(&phrases, "and")
}

/// The rule read back as one sentence, so the person can check it says what
/// they mean.
pub fn sentence_of(rule: &Rule) -> String {
    let trigger = trigger_phrase_of(rule);
    let actions = actions_phrase_of(rule);
    if rule.conditions.is_empty() {
        return format!("When {trigger}, {actions}.");
    }
    let phrases = rule.conditions.iter().map(condition_phrase_of);
    let phrases: Vec<String> = phrases.collect();
    let joiner = joiner_of(rule);
    let conditions = list_of(&phrases, joiner);
    format!("When {trigger}, if {conditions}, {actions}.")
}

fn condition_error_of(condition: &Condition) -> Option<&'static str> {
    let field = field_of(condition.field);
    if field.kind == ValueKind::Amount {
        let amount = amount_of(&condition.value);
        if amount > 0.0 {
            return None;
        }
        return Some("Enter an amount above €0");
    }
    if field.kind == ValueKind::Text {
        let trimmed = condition.value.trim();
        let has_text = !trimmed.is_empty();
        if has_text {
            return None;
        }
        return Some("Enter part of the merchant name");
    }
    None
}

pub fn errors_of(rule: &Rule) -> RuleErrors {
    let mut errors = RuleErrors::new();
    for condition in &rule.conditions {
        let Some(error) = condition_error_of(condition) else {
            continue;
        };
        errors.insert(condition.id.clone(), error);
    }
    if rule.actions.is_empty() {
        let key = ACTIONS_ERROR_KEY.to_string();
        errors.insert(key, "Add at least one action, or the rule does nothing");
    }
    errors
}

pub fn condition_for_field(id: &str, field_id: FieldId) -> Condition {
    let field = field_of(field_id);
    Condition {
        id: id.to_string(),
        field: field_id,
        operator: field.operators[0].value,
        value: field.default_value.to_string(),
    }
}

pub fn action_for_kind(id: &str, kind: ActionKind) -> Action {
    Action {
        id: id.to_string(),
        kind,
        target: first_target_of(kind),
    }
}

/// The first field the conditions do not test yet, so a new row starts on
/// something useful.
pub fn unused_field_of(conditions: &[Condition]) -> FieldId {
    let is_used = |id: FieldId| conditions.iter().any(|condition| condition.field == id);
    let unused = FIELDS.iter().find(|field| !is_used(field.id));
    let Some(field) = unused else {
        return FIELDS[0].id;
    };
    field.id
}

/// The first kind the rule does not use yet, so a new action row starts on
/// something useful.
pub fn unused_action_kind_of(actions: &[Action]) -> ActionKind {
    let is_used = |kind: ActionKind| actions.iter().any(|action| action.kind == kind);
    let unused = ACTIONS.iter().find(|definition| !is_used(definition.kind));
    let Some(definition) = unused else {
        return ACTIONS[0].kind;
    };
    definition.kind
}

fn replacement_of<T: RowItem + Clone>(item: &T, next: &T) -> T {
    if item.id() == next.id() {
        return next.clone();
    }
    item.clone()
}

pub fn replaced_by_id<T: RowItem + Clone>(items: &[T], next: &T) -> Vec<T> {
    let replaced = items.iter().map(|item| replacement_of(item, next));
    replaced.collect()
}

pub fn without_id<T: RowItem + Clone>(items: &[T], id: &str) -> Vec<T> {
    let kept = items.iter().filter(|item| item.id() != id);
    kept.cloned().collect()
}
