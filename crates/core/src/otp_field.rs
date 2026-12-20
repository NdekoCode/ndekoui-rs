const PRESENT: &str = "";

const NUMERIC_SLOT: &str = r"\d{1}";
const ALPHA_SLOT: &str = "[a-zA-Z]{1}";
const ALPHANUMERIC_SLOT: &str = "[a-zA-Z0-9]{1}";
const NUMERIC_MODE: &str = "numeric";
const TEXT_MODE: &str = "text";

const ARROW_LEFT: &str = "ArrowLeft";
const ARROW_RIGHT: &str = "ArrowRight";
const ARROW_UP: &str = "ArrowUp";
const ARROW_DOWN: &str = "ArrowDown";
const HOME: &str = "Home";
const END: &str = "End";
const BACKSPACE: &str = "Backspace";
const DELETE: &str = "Delete";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OtpValidation {
    #[default]
    Numeric,
    Alpha,
    Alphanumeric,
    Any,
}

impl OtpValidation {
    pub fn slot_pattern(self) -> Option<&'static str> {
        match self {
            Self::Numeric => Some(NUMERIC_SLOT),
            Self::Alpha => Some(ALPHA_SLOT),
            Self::Alphanumeric => Some(ALPHANUMERIC_SLOT),
            Self::Any => None,
        }
    }

    pub fn code_pattern(self, length: usize) -> Option<String> {
        let class = match self {
            Self::Numeric => r"\d",
            Self::Alpha => "[a-zA-Z]",
            Self::Alphanumeric => "[a-zA-Z0-9]",
            Self::Any => return None,
        };
        Some(format!("{class}{{{length}}}"))
    }

    pub fn input_mode(self) -> Option<&'static str> {
        match self {
            Self::Numeric => Some(NUMERIC_MODE),
            Self::Alpha => Some(TEXT_MODE),
            Self::Alphanumeric => Some(TEXT_MODE),
            Self::Any => None,
        }
    }

    fn keeps(self, character: char) -> bool {
        match self {
            Self::Numeric => character.is_ascii_digit(),
            Self::Alpha => character.is_ascii_alphabetic(),
            Self::Alphanumeric => character.is_ascii_alphanumeric(),
            Self::Any => true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OtpReason {
    Typed,
    Pasted,
    Cleared,
    Key,
}

pub type Normalize<'a> = Option<&'a dyn Fn(&str) -> String>;

pub fn normalized_with_details(
    value: &str,
    length: usize,
    validation: OtpValidation,
    normalize: Normalize,
) -> (String, bool) {
    let visible = value.chars().filter(|character| !is_whitespace(*character));
    let stripped: String = visible.collect();
    let mut kept = kept_by(&stripped, validation);
    let stripped_count = stripped.chars().count();
    let kept_count = kept.chars().count();
    let mut rejected = stripped_count > kept_count;
    if let Some(normalize) = normalize {
        let cleaned = normalize(&kept);
        let cleaned_count = cleaned.chars().count();
        let lost_to_normalize = kept_count > cleaned_count;
        kept = kept_by(&cleaned, validation);
        let refused_count = kept.chars().count();
        let lost_to_validation = cleaned_count > refused_count;
        rejected = rejected || lost_to_normalize || lost_to_validation;
    }
    let total = kept.chars().count();
    let is_too_long = total > length;
    let first_characters = kept.chars().take(length);
    let code: String = first_characters.collect();
    let dropped_any = rejected || is_too_long;
    (code, dropped_any)
}

pub fn normalized(
    value: &str,
    length: usize,
    validation: OtpValidation,
    normalize: Normalize,
) -> String {
    let (code, _) = normalized_with_details(value, length, validation, normalize);
    code
}

pub fn replaced(
    current: &str,
    index: usize,
    typed: &str,
    length: usize,
    validation: OtpValidation,
    normalize: Normalize,
) -> String {
    let written = normalized(typed, length, validation, normalize);
    let written_count = written.chars().count();
    let prefix: String = current.chars().take(index).collect();
    let suffix_start = index + written_count;
    let suffix: String = current.chars().skip(suffix_start).collect();
    let joined = format!("{prefix}{written}{suffix}");
    normalized(&joined, length, validation, normalize)
}

pub fn removed(current: &str, index: usize) -> String {
    let count = current.chars().count();
    let is_outside = index >= count;
    if is_outside {
        return current.to_string();
    }
    let kept = current
        .chars()
        .enumerate()
        .filter(|(position, _)| *position != index);
    kept.map(|(_, character)| character).collect()
}

pub fn slot_value(code: &str, index: usize) -> String {
    let character = code.chars().nth(index);
    character.map(String::from).unwrap_or_default()
}

pub fn slot_id(id: &str, index: usize) -> String {
    let is_first = index == 0;
    if is_first {
        return id.to_string();
    }
    let number = index + 1;
    format!("{id}-{number}")
}

pub fn hidden_input_id(id: &str, has_name: bool) -> Option<String> {
    if has_name {
        return None;
    }
    Some(format!("{id}-hidden-input"))
}

pub fn active_index(
    is_focused: bool,
    focused_index: usize,
    code_count: usize,
    length: usize,
) -> usize {
    let last = length.saturating_sub(1);
    if is_focused {
        return focused_index.min(last);
    }
    code_count.min(last)
}

pub fn focus_target(index: usize, code_count: usize, length: usize) -> Option<usize> {
    let lies_beyond = index > code_count;
    if !lies_beyond {
        return None;
    }
    let last = length.saturating_sub(1);
    Some(code_count.min(last))
}

pub fn completes(next: &str, current: &str, length: usize, reason: OtpReason) -> bool {
    let can_complete = matches!(reason, OtpReason::Typed | OtpReason::Pasted);
    let next_count = next.chars().count();
    let current_count = current.chars().count();
    let fills = next_count == length;
    let was_full = current_count == length;
    let is_paste = reason == OtpReason::Pasted;
    let is_new_completion = !was_full || is_paste;
    can_complete && fills && is_new_completion
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OtpCommit {
    Keep,
    Clear { code: String },
    Restore,
    Write { code: String, focus: usize },
}

#[derive(Clone, Copy)]
pub struct OtpRules<'a> {
    pub length: usize,
    pub validation: OtpValidation,
    pub normalize: Normalize<'a>,
}

pub fn commit(
    raw: &str,
    is_paste: bool,
    code: &str,
    index: usize,
    rules: OtpRules,
) -> (OtpCommit, bool) {
    let (written, rejected) =
        normalized_with_details(raw, rules.length, rules.validation, rules.normalize);
    let is_empty = written.is_empty();
    if is_empty {
        let outcome = empty_commit(raw, is_paste, code, index);
        return (outcome, rejected);
    }
    let next = replaced(
        code,
        index,
        &written,
        rules.length,
        rules.validation,
        rules.normalize,
    );
    let written_count = written.chars().count();
    let last = rules.length.saturating_sub(1);
    let focus = (index + written_count).min(last);
    let outcome = OtpCommit::Write { code: next, focus };
    (outcome, rejected)
}

fn empty_commit(raw: &str, is_paste: bool, code: &str, index: usize) -> OtpCommit {
    if is_paste {
        return OtpCommit::Keep;
    }
    let is_cleared = raw.is_empty();
    if is_cleared {
        let next = removed(code, index);
        return OtpCommit::Clear { code: next };
    }
    let current = slot_value(code, index);
    let has_character = !current.is_empty();
    if has_character {
        return OtpCommit::Restore;
    }
    OtpCommit::Keep
}

#[derive(Clone, Copy, Debug)]
pub struct OtpKeyPress<'a> {
    pub key: &'a str,
    pub to_the_end: bool,
    pub rtl: bool,
    pub index: usize,
    pub length: usize,
    pub code: &'a str,
    pub selects_all: bool,
    pub read_only: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OtpKey {
    Ignore,
    Stop,
    Focus(usize),
    Edit { code: String, focus: usize },
}

pub fn key_down(press: OtpKeyPress) -> OtpKey {
    let moved = moved_focus(press);
    if let Some(target) = moved {
        return OtpKey::Focus(target);
    }
    if press.read_only {
        return OtpKey::Ignore;
    }
    edit_of(press)
}

fn moved_focus(press: OtpKeyPress) -> Option<usize> {
    let last = press.length.saturating_sub(1);
    let code_count = press.code.chars().count();
    let end_target = code_count.min(last);
    let (previous_key, next_key) = arrows_of(press.rtl);
    let key = press.key;
    if key == previous_key {
        let one_back = press.index.saturating_sub(1);
        return Some(pick(press.to_the_end, 0, one_back));
    }
    if key == next_key {
        let one_on = (press.index + 1).min(last);
        return Some(pick(press.to_the_end, end_target, one_on));
    }
    let goes_home = key == HOME || key == ARROW_UP;
    if goes_home {
        return Some(0);
    }
    let goes_end = key == END || key == ARROW_DOWN;
    if goes_end {
        return Some(end_target);
    }
    None
}

fn arrows_of(rtl: bool) -> (&'static str, &'static str) {
    if rtl {
        return (ARROW_RIGHT, ARROW_LEFT);
    }
    (ARROW_LEFT, ARROW_RIGHT)
}

fn pick(to_the_end: bool, end: usize, step: usize) -> usize {
    if to_the_end {
        return end;
    }
    step
}

fn edit_of(press: OtpKeyPress) -> OtpKey {
    let key = press.key;
    let is_backspace = key == BACKSPACE;
    let clears_all = is_backspace && press.to_the_end;
    if clears_all {
        return OtpKey::Edit {
            code: String::new(),
            focus: 0,
        };
    }
    if key == DELETE {
        let code = removed(press.code, press.index);
        return OtpKey::Edit {
            code,
            focus: press.index,
        };
    }
    let current = slot_value(press.code, press.index);
    let is_one_character = key.encode_utf16().count() == 1;
    let retypes = is_one_character && press.selects_all && current == key;
    if retypes {
        return retyped(press);
    }
    if is_backspace {
        let target = press.index.saturating_sub(1);
        let is_empty = current.is_empty();
        let deleted = pick(is_empty, target, press.index);
        let code = removed(press.code, deleted);
        return OtpKey::Edit {
            code,
            focus: target,
        };
    }
    OtpKey::Ignore
}

fn retyped(press: OtpKeyPress) -> OtpKey {
    let last = press.length.saturating_sub(1);
    let has_next = press.index < last;
    if has_next {
        let next = press.index + 1;
        return OtpKey::Focus(next);
    }
    OtpKey::Stop
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OtpState {
    pub complete: bool,
    pub disabled: bool,
    pub filled: bool,
    pub focused: bool,
    pub read_only: bool,
    pub required: bool,
}

impl OtpState {
    pub fn of_slot(self, code: &str, index: usize) -> Self {
        let current = slot_value(code, index);
        let filled = !current.is_empty();
        Self { filled, ..self }
    }

    pub fn data_complete(self) -> Option<&'static str> {
        present_if(self.complete)
    }

    pub fn data_disabled(self) -> Option<&'static str> {
        present_if(self.disabled)
    }

    pub fn data_filled(self) -> Option<&'static str> {
        present_if(self.filled)
    }

    pub fn data_focused(self) -> Option<&'static str> {
        present_if(self.focused)
    }

    pub fn data_readonly(self) -> Option<&'static str> {
        present_if(self.read_only)
    }

    pub fn data_required(self) -> Option<&'static str> {
        present_if(self.required)
    }
}

fn present_if(is_present: bool) -> Option<&'static str> {
    if is_present {
        return Some(PRESENT);
    }
    None
}

fn kept_by(text: &str, validation: OtpValidation) -> String {
    let kept = text
        .chars()
        .filter(|character| validation.keeps(*character));
    kept.collect()
}

fn is_whitespace(character: char) -> bool {
    let is_byte_order_mark = character == '\u{feff}';
    let is_next_line = character == '\u{85}';
    let is_unicode_space = character.is_whitespace() && !is_next_line;
    is_unicode_space || is_byte_order_mark
}
