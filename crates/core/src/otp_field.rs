//! Base UI 1.9.0's OTP field without a DOM: how typed and pasted text
//! becomes the code, which slot holds the tab stop, what each key does, and
//! the state each part shows as attributes.
//!
//! Each flavour's part reads the slot's text, hands it to these rules, and
//! writes back the code and the focus they give.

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

/// The characters the slots take, as Base UI's `validationType`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OtpValidation {
    /// Digits only.
    #[default]
    Numeric,
    /// Latin letters only.
    Alpha,
    /// Latin letters and digits.
    Alphanumeric,
    /// Any character but whitespace.
    Any,
}

impl OtpValidation {
    /// The `pattern` of each slot, none for `Any`.
    pub fn slot_pattern(self) -> Option<&'static str> {
        match self {
            Self::Numeric => Some(NUMERIC_SLOT),
            Self::Alpha => Some(ALPHA_SLOT),
            Self::Alphanumeric => Some(ALPHANUMERIC_SLOT),
            Self::Any => None,
        }
    }

    /// The `pattern` of the hidden input that holds the whole code of
    /// `length` characters, none for `Any`.
    pub fn code_pattern(self, length: usize) -> Option<String> {
        let class = match self {
            Self::Numeric => r"\d",
            Self::Alpha => "[a-zA-Z]",
            Self::Alphanumeric => "[a-zA-Z0-9]",
            Self::Any => return None,
        };
        Some(format!("{class}{{{length}}}"))
    }

    /// The `inputmode` the slots ask the keyboard for, none for `Any`.
    pub fn input_mode(self) -> Option<&'static str> {
        match self {
            Self::Numeric => Some(NUMERIC_MODE),
            Self::Alpha => Some(TEXT_MODE),
            Self::Alphanumeric => Some(TEXT_MODE),
            Self::Any => None,
        }
    }

    /// Whether a slot takes `character`.
    fn keeps(self, character: char) -> bool {
        match self {
            Self::Numeric => character.is_ascii_digit(),
            Self::Alpha => character.is_ascii_alphabetic(),
            Self::Alphanumeric => character.is_ascii_alphanumeric(),
            Self::Any => true,
        }
    }
}

/// Why the code changes, as Base UI's change reasons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OtpReason {
    /// Text typed in a slot, or filled in by the browser.
    Typed,
    /// Text pasted in a slot.
    Pasted,
    /// A slot emptied by its text being deleted.
    Cleared,
    /// A key the field handles: Backspace or Delete.
    Key,
}

/// A caller's own clean-up of the typed text, such as upper-casing it, run
/// before the field keeps only the characters its validation takes.
pub type Normalize<'a> = Option<&'a dyn Fn(&str) -> String>;

/// `value` as a code: without whitespace and the characters `validation`
/// refuses, cleaned up by `normalize`, and cut to `length` characters, with
/// whether any character was dropped on the way.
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

/// `value` as a code, as `normalized_with_details` makes it.
pub fn normalized(
    value: &str,
    length: usize,
    validation: OtpValidation,
    normalize: Normalize,
) -> String {
    let (code, _) = normalized_with_details(value, length, validation, normalize);
    code
}

/// `current` with `typed` written over it from slot `index` on, so a paste
/// or several typed characters fill the next slots.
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

/// `current` without the character of slot `index`, unchanged when the
/// slot is empty.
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

/// The character of slot `index`, empty when the slot is.
pub fn slot_value(code: &str, index: usize) -> String {
    let character = code.chars().nth(index);
    character.map(String::from).unwrap_or_default()
}

/// The id of slot `index`: the field's id for the first, which its label
/// points at, then the id with the slot's number.
pub fn slot_id(id: &str, index: usize) -> String {
    let is_first = index == 0;
    if is_first {
        return id.to_string();
    }
    let number = index + 1;
    format!("{id}-{number}")
}

/// The id of the hidden input that holds the code, none when it has a
/// `name`, as Base UI gives it.
pub fn hidden_input_id(id: &str, has_name: bool) -> Option<String> {
    if has_name {
        return None;
    }
    Some(format!("{id}-hidden-input"))
}

/// The slot that holds the tab stop: the focused one while the field has
/// the focus, else the first empty one, or the last.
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

/// The slot that takes the focus when the user focuses slot `index`: the
/// first empty slot when `index` lies beyond it, as Base UI moves it.
pub fn focus_target(index: usize, code_count: usize, length: usize) -> Option<usize> {
    let lies_beyond = index > code_count;
    if !lies_beyond {
        return None;
    }
    let last = length.saturating_sub(1);
    Some(code_count.min(last))
}

/// Whether setting the code to `next` completes it: typed or pasted text
/// that fills every slot, unless typing leaves a full code as it was.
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

/// What the slot does with text typed or pasted in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OtpCommit {
    /// Nothing changes.
    Keep,
    /// The slot was emptied: the code loses the slot's character.
    Clear {
        /// The code without it.
        code: String,
    },
    /// Every typed character was refused: the slot shows its character
    /// again, selected.
    Restore,
    /// The code takes the text, and the slot `focus` takes the focus once
    /// the code shows.
    Write {
        /// The new code.
        code: String,
        /// The slot that takes the focus.
        focus: usize,
    },
}

/// The rules of the field a slot works with.
#[derive(Clone, Copy)]
pub struct OtpRules<'a> {
    /// The number of slots.
    pub length: usize,
    /// The characters the slots take.
    pub validation: OtpValidation,
    /// The caller's clean-up of the text.
    pub normalize: Normalize<'a>,
}

/// What slot `index` makes of the text `raw` typed or, with `is_paste`,
/// pasted in it while the code is `code`, with whether a character was
/// refused, as Base UI's `commitValue`.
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

/// What typing leaves when no character remains: a cleared slot, or the
/// slot's own character back. A paste of nothing changes nothing.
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

/// A key pressed in a slot, with what the slot knows when it lands.
#[derive(Clone, Copy, Debug)]
pub struct OtpKeyPress<'a> {
    /// The key's `key`.
    pub key: &'a str,
    /// Whether Control or Meta is held without Alt, which sends the arrows
    /// and Backspace to the ends.
    pub to_the_end: bool,
    /// Whether the text runs right to left.
    pub rtl: bool,
    /// The slot's position.
    pub index: usize,
    /// The number of slots.
    pub length: usize,
    /// The code.
    pub code: &'a str,
    /// Whether the slot's text is selected whole.
    pub selects_all: bool,
    /// Whether the field shows its code without letting the user change it.
    pub read_only: bool,
}

/// What a slot does with a key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OtpKey {
    /// Not a key the slot handles: the browser goes on.
    Ignore,
    /// The key stops, and nothing else happens.
    Stop,
    /// The key stops, and slot `.0` takes the focus.
    Focus(usize),
    /// The key stops, the code becomes `code`, and slot `focus` takes the
    /// focus once the code shows.
    Edit {
        /// The new code.
        code: String,
        /// The slot that takes the focus.
        focus: usize,
    },
}

/// What a slot does with a `keydown`, as Base UI's `OTPField.Input`.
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

/// The slot an arrow, Home or End sends the focus to.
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

/// The keys that move back and on, as the text runs.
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

/// What Backspace, Delete or a typed character does to the code.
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

/// Typing a slot's own character over it moves on to the next slot.
fn retyped(press: OtpKeyPress) -> OtpKey {
    let last = press.length.saturating_sub(1);
    let has_next = press.index < last;
    if has_next {
        let next = press.index + 1;
        return OtpKey::Focus(next);
    }
    OtpKey::Stop
}

/// What the field and its slots show as attributes, Base UI's state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OtpState {
    /// Whether every slot has its character.
    pub complete: bool,
    /// Whether the field ignores the user.
    pub disabled: bool,
    /// Whether the field, or for a slot the slot, has a character.
    pub filled: bool,
    /// Whether a slot has the focus.
    pub focused: bool,
    /// Whether the field shows its code without letting the user change it.
    pub read_only: bool,
    /// Whether a form needs the code.
    pub required: bool,
}

impl OtpState {
    /// The state slot `index` of `code` shows: the field's, filled when the
    /// slot has its character.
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

/// `text` with only the characters `validation` takes.
fn kept_by(text: &str, validation: OtpValidation) -> String {
    let kept = text
        .chars()
        .filter(|character| validation.keeps(*character));
    kept.collect()
}

/// Whether JavaScript's `\s` matches `character`.
fn is_whitespace(character: char) -> bool {
    let is_byte_order_mark = character == '\u{feff}';
    let is_next_line = character == '\u{85}';
    let is_unicode_space = character.is_whitespace() && !is_next_line;
    is_unicode_space || is_byte_order_mark
}
