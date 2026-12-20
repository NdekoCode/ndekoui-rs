use dioxus::prelude::*;
use ndekoui_dioxus::motion::{EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue, use_keyframe_loop};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use self::parts::use_autosize::use_autosize;
use crate::components::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::use_kept_height::use_kept_height;
use crate::components::use_timeouts::use_timeouts;
use crate::components::kbd::{Kbd, KbdGroup};
use crate::components::live_region::LiveRegion;

/// Both layers share these metrics exactly, so the suggestion wraps where
/// the typed text wraps.
const TEXT_BOX: &str =
    "border border-transparent px-2.5 py-2 text-base leading-normal md:text-[13px]";

const FIELD_SHELL: &str = "relative rounded-md bg-card shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 transition-[box-shadow] duration-150 dark:bg-foreground/[0.04] dark:ring-foreground/15 has-[textarea:focus]:ring-[3px] has-[textarea:focus]:ring-ring/25";

const MIRROR: &str = "pointer-events-none absolute inset-0 overflow-hidden break-words whitespace-pre-wrap text-transparent";

const FIELD: &str = "placeholder:text-muted-foreground/75 relative block w-full resize-none bg-transparent outline-none";

const LANDED_TINT: &str =
    "bg-primary/0 starting:bg-primary/20 rounded-[3px] transition-colors duration-700 ease-out";

const WAITING_DOT: &str = "bg-primary ms-1 inline-block size-1.5 rounded-full align-middle";

/// The look the dot has before it breathes, as motion's `initial` writes it.
const WAITING_DOT_FIRST_STYLE: &str = "opacity:0.35";

/// How long typing has to pause before a suggestion is asked for.
const DELAY_MS: u64 = 300;

/// How long the demonstration's suggester takes to answer.
const ANSWER_MS: u64 = 420;

const MAX_HEIGHT: f64 = 240.0;

const ACCEPTED_MESSAGE: &str = "Suggestion accepted";

const AVAILABLE_MESSAGE: &str = "Suggestion available, press Tab to accept";

const DISMISSED_MESSAGE: &str = "Suggestion dismissed";

const KEY_MOTION: &str = "transition-[scale,background-color,color] duration-150";

const PRESSED_KEY: &str = "scale-90 bg-primary/15 text-primary-ink";

const KEY_PRESS_MS: u64 = 220;

const EMAIL_SENTENCES: [&str; 7] = [
    "Hi Maren,",
    "Thanks for sending the revised quote so quickly.",
    "I went through it with the team this morning and the new rates work for us.",
    "Could you send the contract by Friday so we can sign before the end of the month?",
    "Happy to jump on a call if anything needs a closer look.",
    "Best,",
    "Jonas",
];

const MIN_PREFIX: usize = 3;

const CODE_LINES: [&str; 4] = [
    "const paidOrders = orders.filter((order) => order.status === 'paid');",
    "const lateInvoices = invoices.filter((invoice) => invoice.dueAt < today);",
    "export function formatAmount(cents: number) {",
    "const dueSoon = invoices.filter((invoice) => invoice.daysLeft < 7);",
];

const EMAIL_START: &str = "Hi Maren,\n\nThanks for sending the revised";

const EMAIL_TYPED: &str = " quote";

const CODE_START: &str = "const paidOrders = orders.";

const CODE_TYPED: &str = "fil";

/// Long enough for the pause after typing and for the suggestion to come
/// back.
const SUGGESTION_WAIT_MS: f64 = 1500.0;

/// Whether the caret of the field the sent selector finds sits at the end
/// of its text, with nothing selected.
const CARET_AT_END: &str = r#"
const selector = await dioxus.recv();
const field = document.querySelector(selector);
if (!field) {
  return false;
}
const end = field.value.length;
const isCollapsed = field.selectionStart === field.selectionEnd;
const isAtEnd = field.selectionEnd === end;
return isCollapsed && isAtEnd;
"#;

/// Puts the caret after the last character once the page shows the new
/// text.
const CARET_TO_END: &str = r#"
const selector = await dioxus.recv();
requestAnimationFrame(() => {
  const field = document.querySelector(selector);
  if (!field) {
    return;
  }
  const end = field.value.length;
  field.setSelectionRange(end, end);
});
"#;

/// Scrolls the mirror with the field the sent selector finds.
const SYNC_MIRROR: &str = r#"
const selector = await dioxus.recv();
const field = document.querySelector(selector);
const mirror = field?.previousElementSibling;
if (mirror) {
  mirror.scrollTop = field.scrollTop;
}
"#;

#[derive(Clone, Copy, PartialEq)]
enum AcceptKind {
    All,
    Word,
}

#[derive(Clone, Copy, PartialEq)]
enum HintKey {
    Tab,
    Word,
    Escape,
}

/// What a field suggests: the next words of an email, or a line of code.
#[derive(Clone, Copy, PartialEq)]
enum Suggester {
    Email,
    Code,
}

impl Suggester {
    fn suggestion_for(self, text: &str) -> String {
        match self {
            Suggester::Email => suggest_email(text),
            Suggester::Code => suggest_code(text),
        }
    }
}

/// The text just accepted, as byte offsets in the value.
#[derive(Clone, Copy, PartialEq)]
struct Landed {
    from: usize,
    to: usize,
    id: u64,
}

#[derive(Clone, Copy)]
struct GhostActions {
    accept: Callback<()>,
    accept_word: Callback<()>,
    dismiss: Callback<()>,
    suggest: Callback<()>,
}

/// Accepts or dismisses a suggestion from outside the field, for screens
/// with no Tab key or a demonstration.
#[derive(Clone, Copy, PartialEq)]
struct GhostHandle {
    actions: CopyValue<Option<GhostActions>>,
}

impl GhostHandle {
    fn accept(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.accept.call(());
    }

    fn accept_word(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.accept_word.call(());
    }

    fn dismiss(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.dismiss.call(());
    }

    /// Asks for a suggestion for the text as it is now, after a change made
    /// from outside the field.
    fn suggest(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.suggest.call(());
    }
}

/// A handle for a ghost textarea, kept for the life of the component.
fn use_ghost_handle() -> GhostHandle {
    let actions = use_hook(|| CopyValue::new(None));
    GhostHandle { actions }
}

/// What was typed after `previous`, when `next` only adds to it.
fn appended_part<'a>(previous: &str, next: &'a str) -> Option<&'a str> {
    next.strip_prefix(previous)
}

/// What is left of the suggestion when the typed text matches its start.
fn kept_rest_of(suggestion: &str, previous: &str, next: &str) -> Option<String> {
    let typed = appended_part(previous, next)?;
    if typed.is_empty() {
        return None;
    }
    let rest = suggestion.strip_prefix(typed)?;
    Some(rest.to_string())
}

/// What is left of `suggestion` once `part` is taken from its start.
fn rest_after(suggestion: &str, part: &str) -> String {
    let rest = suggestion.strip_prefix(part);
    rest.unwrap_or_default().to_string()
}

/// The next word of a suggestion with the spaces before it, for Ctrl or
/// Cmd plus Right.
fn first_word_of(suggestion: &str) -> String {
    let trimmed = suggestion.trim_start();
    let start = suggestion.len() - trimmed.len();
    let word_length = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
    if word_length == 0 {
        return suggestion.to_string();
    }
    let end = start + word_length;
    suggestion[..end].to_string()
}

async fn is_caret_at_end(selector: String) -> bool {
    let script = document::eval(CARET_AT_END);
    let sent = script.send(selector);
    if sent.is_err() {
        return false;
    }
    let answer = script.join::<bool>().await;
    answer.unwrap_or(false)
}

fn caret_to_end(selector: String) {
    let script = document::eval(CARET_TO_END);
    let _ = script.send(selector);
}

fn sync_mirror(selector: String) {
    let script = document::eval(SYNC_MIRROR);
    let _ = script.send(selector);
}

fn hint_of(suggestion: &str) -> String {
    let trimmed = suggestion.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    format!(
        "Suggestion: {trimmed}. Tab accepts it, Control or Command with Right accepts one word, Escape dismisses it."
    )
}

fn monospace_of(is_monospace: bool) -> &'static str {
    if is_monospace {
        return "font-mono";
    }
    ""
}

fn spell_check_of(is_monospace: bool) -> &'static str {
    if is_monospace {
        return "false";
    }
    "true"
}

/// The nearest character boundary at or before `index`.
fn boundary_of(text: &str, index: usize) -> usize {
    let mut boundary = index.min(text.len());
    while !text.is_char_boundary(boundary) {
        boundary -= 1;
    }
    boundary
}

/// The text between two byte offsets, as `slice` clamps them.
fn piece_of(text: &str, from: usize, to: usize) -> String {
    let start = boundary_of(text, from);
    let end = boundary_of(text, to);
    let end = end.max(start);
    text[start..end].to_string()
}

fn pulse_timing() -> LoopTiming {
    LoopTiming {
        duration: 1.1,
        ease: EASE_IN_OUT,
        delay: 0.0,
    }
}

fn pulse_of(should_reduce_motion: bool) -> KeyframeLoop {
    if should_reduce_motion {
        let values = [LoopValue::Opacity(vec![0.35, 0.9, 0.35])];
        return KeyframeLoop::new(&values, pulse_timing());
    }
    let values = [
        LoopValue::Opacity(vec![0.35, 1.0, 0.35]),
        LoopValue::Scale(vec![0.85, 1.0, 0.85]),
    ];
    KeyframeLoop::new(&values, pulse_timing())
}

/// The dot that breathes while a suggestion is on its way.
#[component]
fn WaitingDot() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let looped = use_keyframe_loop(&pulse_of(should_reduce_motion()));
    rsx! {
        span {
            class: WAITING_DOT,
            style: WAITING_DOT_FIRST_STYLE,
            "data-ndekoui-loop": looped.mark(),
            onmounted: move |event| looped.on_mounted(event),
        }
    }
}

/// The text just accepted lights for a moment behind its letters, then
/// the tint leaves.
#[component]
fn MirrorText(value: String, landed: Option<Landed>) -> Element {
    let Some(current) = landed else {
        return rsx! {
            span { "{value}" }
        };
    };
    let before = piece_of(&value, 0, current.from);
    let part = piece_of(&value, current.from, current.to);
    let after = piece_of(&value, current.to, usize::MAX);
    rsx! {
        span { "{before}" }
        for tint in landed.iter() {
            span { key: "{tint.id}", class: LANDED_TINT, "{part}" }
        }
        span { "{after}" }
    }
}

/// A textarea that shows a faint completion after the caret: Tab takes it,
/// Ctrl or Cmd with Right takes one word and Escape dismisses it.
#[component]
fn GhostTextarea(
    id: String,
    value: String,
    on_value_change: EventHandler<String>,
    suggester: Suggester,
    #[props(default)] monospace: bool,
    /// Enter never adds a line, for a field of one line such as code.
    #[props(default)]
    single_line: bool,
    rows: u32,
    placeholder: &'static str,
    /// Shows the suggestion without focus, for a demonstration.
    shows_unfocused: bool,
    on_suggestion_accept: EventHandler<AcceptKind>,
    on_suggestion_dismiss: EventHandler<()>,
    handle: GhostHandle,
) -> Element {
    let mut suggestion = use_signal(String::new);
    let mut is_waiting = use_signal(|| false);
    let mut is_focused = use_signal(|| false);
    let mut announcement = use_signal(String::new);
    let mut landed = use_signal(|| None::<Landed>);
    let mut next_landed_id = use_hook(|| CopyValue::new(0u64));
    // Each pause or request takes the number it was started under; a
    // later one, or a cancel, moves it on so the earlier one does nothing.
    let mut request = use_hook(|| CopyValue::new(0u64));
    // The value of the last render, for handlers called between renders.
    let mut latest = use_hook(|| CopyValue::new(String::new()));
    latest.set(value.clone());
    let mut is_mounted = use_signal(|| false);
    let starting_text = use_hook(|| value.clone());
    let hint_id = use_id();
    let timeouts = use_timeouts();
    let autosize = use_autosize(&value, MAX_HEIGHT);
    let has_suggestion = !suggestion.read().is_empty();
    let is_showing = is_focused() || shows_unfocused;
    let shows_suggestion = has_suggestion && is_showing;
    let shows_waiting = is_waiting() && is_showing;
    let hint = hint_of(&suggestion.read());

    let mut cancel_pending = move || {
        request.with_mut(|number| *number += 1);
        is_waiting.set(false);
    };
    let ask = move |text: String| {
        let asked = request.cloned();
        let selector = autosize.selector();
        spawn(async move {
            let is_at_end = is_caret_at_end(selector).await;
            let is_current = request.try_peek().is_ok_and(|number| *number == asked);
            let should_ask = is_at_end && is_current;
            if !should_ask {
                return;
            }
            is_waiting.set(true);
            let answer = move || {
                let is_current = request.try_peek().is_ok_and(|number| *number == asked);
                if !is_current {
                    return;
                }
                is_waiting.set(false);
                let next = suggester.suggestion_for(&text);
                let has_text = !next.trim().is_empty();
                suggestion.set(next);
                if has_text {
                    announcement.set(AVAILABLE_MESSAGE.to_string());
                }
            };
            timeouts.schedule(answer, ANSWER_MS);
        });
    };
    let mut ask_after_pause = move |text: String| {
        cancel_pending();
        if text.trim().is_empty() {
            return;
        }
        let asked = request.cloned();
        let after_pause = move || {
            let is_current = request.try_peek().is_ok_and(|number| *number == asked);
            if !is_current {
                return;
            }
            ask(text);
        };
        timeouts.schedule(after_pause, DELAY_MS);
    };
    let change_value = move |event: FormEvent| {
        let next = event.value();
        let previous = latest.cloned();
        let kept_rest = kept_rest_of(&suggestion.peek(), &previous, &next);
        landed.set(None);
        latest.set(next.clone());
        on_value_change.call(next.clone());
        let Some(rest) = kept_rest else {
            suggestion.set(String::new());
            ask_after_pause(next);
            return;
        };
        let is_used_up = rest.is_empty();
        suggestion.set(rest);
        if is_used_up {
            ask_after_pause(next);
        }
    };
    let mut accept = move |part: String| {
        let current = latest.cloned();
        let next = format!("{current}{part}");
        let rest = rest_after(&suggestion.peek(), &part);
        next_landed_id.with_mut(|id| *id += 1);
        let id = next_landed_id.cloned();
        let from = current.len();
        let to = next.len();
        landed.set(Some(Landed { from, to, id }));
        latest.set(next.clone());
        on_value_change.call(next.clone());
        let is_used_up = rest.is_empty();
        suggestion.set(rest);
        announcement.set(ACCEPTED_MESSAGE.to_string());
        caret_to_end(autosize.selector());
        if is_used_up {
            ask_after_pause(next);
        }
    };
    let mut accept_all = move || {
        let whole = suggestion.peek().clone();
        if whole.is_empty() {
            return;
        }
        accept(whole);
        on_suggestion_accept.call(AcceptKind::All);
    };
    let mut accept_word = move || {
        let whole = suggestion.peek().clone();
        if whole.is_empty() {
            return;
        }
        accept(first_word_of(&whole));
        on_suggestion_accept.call(AcceptKind::Word);
    };
    let mut suggest_now = move || {
        landed.set(None);
        suggestion.set(String::new());
        ask_after_pause(latest.cloned());
    };
    let mut dismiss = move || {
        cancel_pending();
        suggestion.set(String::new());
        announcement.set(DISMISSED_MESSAGE.to_string());
        on_suggestion_dismiss.call(());
    };
    let accept_callback = use_callback(move |()| accept_all());
    let accept_word_callback = use_callback(move |()| accept_word());
    let dismiss_callback = use_callback(move |()| dismiss());
    let suggest_callback = use_callback(move |()| suggest_now());
    let mut kept = handle.actions;
    kept.set(Some(GhostActions {
        accept: accept_callback,
        accept_word: accept_word_callback,
        dismiss: dismiss_callback,
        suggest: suggest_callback,
    }));

    let handle_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let is_enter = key == Key::Enter;
        let blocks_new_line = is_enter && single_line;
        if blocks_new_line {
            event.prevent_default();
            return;
        }
        let has_suggestion_now = !suggestion.peek().is_empty();
        if !has_suggestion_now {
            return;
        }
        let modifiers = event.modifiers();
        let is_tab = key == Key::Tab && !modifiers.shift();
        if is_tab {
            event.prevent_default();
            accept_all();
            return;
        }
        let has_word_modifier = modifiers.ctrl() || modifiers.meta();
        let is_word_key = key == Key::ArrowRight && has_word_modifier;
        if is_word_key {
            event.prevent_default();
            accept_word();
            return;
        }
        if key == Key::Escape {
            event.prevent_default();
            dismiss();
        }
    };
    let handle_focus = move |_: FocusEvent| {
        is_focused.set(true);
        let has_suggestion_now = !suggestion.peek().is_empty();
        let has_pending = has_suggestion_now || *is_waiting.peek();
        if !has_pending {
            ask_after_pause(latest.cloned());
        }
    };
    let handle_blur = move |_: FocusEvent| {
        is_focused.set(false);
        cancel_pending();
    };
    let follow_scroll = move |_: ScrollEvent| sync_mirror(autosize.selector());
    let handle_select = move |_: SelectionEvent| {
        let selector = autosize.selector();
        spawn(async move {
            let is_at_end = is_caret_at_end(selector).await;
            if is_at_end {
                return;
            }
            let has_suggestion_now = !suggestion.peek().is_empty();
            if has_suggestion_now {
                suggestion.set(String::new());
            }
            if *is_waiting.peek() {
                cancel_pending();
            }
        });
    };
    let font = monospace_of(monospace);
    let mirror_class = cn(&[TEXT_BOX, MIRROR, font]);
    let field_class = cn(&[TEXT_BOX, FIELD, font]);
    let spell_check = spell_check_of(monospace);
    let shown_value = is_mounted().then_some(value.clone());
    let shown_suggestion = suggestion();

    rsx! {
        div { class: FIELD_SHELL,
            div { "aria-hidden": "true", class: mirror_class,
                MirrorText { value: value.clone(), landed: landed() }
                if shows_suggestion {
                    span { class: "text-muted-foreground/60", "{shown_suggestion}" }
                }
                if shows_waiting {
                    WaitingDot {}
                }
            }
            textarea {
                value: shown_value,
                oninput: change_value,
                onkeydown: handle_keys,
                onfocus: handle_focus,
                onblur: handle_blur,
                onscroll: follow_scroll,
                onselect: handle_select,
                onmounted: move |_: MountedEvent| {
                    is_mounted.set(true);
                    autosize.on_mounted();
                },
                "data-ndekoui-autosize": autosize.mark(),
                "aria-describedby": hint_id.clone(),
                spellcheck: spell_check,
                class: field_class,
                id,
                rows,
                placeholder,
                {starting_text}
            }
            span { id: hint_id, class: "sr-only", "{hint}" }
            LiveRegion { message: announcement() }
        }
    }
}

fn rest_of_sentence(text: &str) -> String {
    let lowered = text.to_lowercase();
    let mut best = String::new();
    for sentence in EMAIL_SENTENCES {
        let lowered_sentence = sentence.to_lowercase();
        let found = longest_typed_prefix(&lowered, &lowered_sentence, best.len());
        if let Some(length) = found {
            best = sentence[..length].to_string();
        }
    }
    if best.is_empty() {
        return String::new();
    }
    let lowered_best = best.to_lowercase();
    let mut sentences = EMAIL_SENTENCES.iter();
    let sentence = sentences.find(|candidate| candidate.to_lowercase().starts_with(&lowered_best));
    let Some(sentence) = sentence else {
        return String::new();
    };
    sentence[best.len()..].to_string()
}

/// The longest start of `sentence`, longer than `shortest` and at least
/// three letters, that the text ends with.
fn longest_typed_prefix(text: &str, sentence: &str, shortest: usize) -> Option<usize> {
    let last = sentence.len().saturating_sub(1);
    for length in (MIN_PREFIX..=last).rev() {
        if !sentence.is_char_boundary(length) {
            continue;
        }
        let prefix = &sentence[..length];
        let is_typed = text.ends_with(prefix);
        let is_longer = length > shortest;
        let is_better = is_typed && is_longer;
        if is_better {
            return Some(length);
        }
    }
    None
}

fn separator_before(index: usize) -> &'static str {
    let is_after_greeting = index == 1;
    let is_sign_off = index >= EMAIL_SENTENCES.len() - 2;
    if is_after_greeting {
        return "\n\n";
    }
    if is_sign_off {
        return "\n\n";
    }
    " "
}

fn next_sentence(text: &str) -> String {
    let trimmed = text.trim_end();
    let mut sentences = EMAIL_SENTENCES.iter();
    let index = sentences.position(|sentence| trimmed.ends_with(sentence));
    let Some(index) = index else {
        return String::new();
    };
    let next_index = index + 1;
    let Some(sentence) = EMAIL_SENTENCES.get(next_index) else {
        return String::new();
    };
    let has_trailing = trimmed.len() < text.len();
    if has_trailing {
        return sentence.to_string();
    }
    let separator = separator_before(next_index);
    format!("{separator}{sentence}")
}

fn suggest_email(text: &str) -> String {
    let rest = rest_of_sentence(text);
    if !rest.is_empty() {
        return rest;
    }
    next_sentence(text)
}

fn suggest_code(text: &str) -> String {
    let is_long_enough = text.trim().len() >= 2;
    if !is_long_enough {
        return String::new();
    }
    let mut lines = CODE_LINES.iter();
    let line = lines.find(|candidate| {
        let is_prefix = candidate.starts_with(text);
        let is_longer = candidate.len() > text.len();
        is_prefix && is_longer
    });
    let Some(line) = line else {
        return String::new();
    };
    line[text.len()..].to_string()
}

fn key_class_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return PRESSED_KEY;
    }
    ""
}

fn hint_key_of(kind: AcceptKind) -> HintKey {
    if kind == AcceptKind::Word {
        return HintKey::Word;
    }
    HintKey::Tab
}

fn key_classes_of(pressed: Option<HintKey>, key: HintKey) -> String {
    let is_pressed = pressed == Some(key);
    cn(&[KEY_MOTION, key_class_of(is_pressed)])
}

/// The keys of the field, each pressed down as the demonstration uses it.
#[component]
fn KeyHints(pressed: Option<HintKey>) -> Element {
    let tab_class = key_classes_of(pressed, HintKey::Tab);
    let word_class = key_classes_of(pressed, HintKey::Word);
    let escape_class = key_classes_of(pressed, HintKey::Escape);
    rsx! {
        p { class: "text-muted-foreground flex flex-wrap items-center gap-x-3 gap-y-1 text-xs",
            span { class: "inline-flex items-center gap-1",
                Kbd { class: tab_class, "Tab" }
                " accepts"
            }
            span { class: "inline-flex items-center gap-1",
                KbdGroup { "aria-hidden": "true",
                    Kbd { class: word_class.clone(), "Ctrl" }
                    Kbd { class: word_class, "→" }
                }
                span { class: "sr-only", "Control or Command with Right" }
                "one word"
            }
            span { class: "inline-flex items-center gap-1",
                Kbd { class: escape_class, "Esc" }
                " dismisses"
            }
        }
    }
}

/// A faint completion after the caret in a textarea or a line of code: Tab
/// takes it, Ctrl or Cmd with Right takes one word and Escape dismisses it.
#[component]
pub fn Prompt05() -> Element {
    let mut email = use_signal(|| EMAIL_START.to_string());
    let mut code = use_signal(|| CODE_START.to_string());
    let mut pressed = use_signal(|| None::<HintKey>);
    let email_handle = use_ghost_handle();
    let code_handle = use_ghost_handle();
    let timeouts = use_timeouts();
    let email_id = use_id();
    let code_id = use_id();
    let mut press_hint = move |key: HintKey| {
        pressed.set(Some(key));
        timeouts.schedule(move || pressed.set(None), KEY_PRESS_MS);
    };
    let email_typing = TypingOptions {
        start_after: 900.0,
        character_ms: 70.0,
    };
    let code_typing = TypingOptions {
        start_after: 700.0,
        character_ms: 90.0,
    };
    let mut steps = typing_steps(
        EMAIL_TYPED,
        move |typed: String| email.set(format!("{EMAIL_START}{typed}")),
        email_typing,
    );
    steps.extend([
        AutoplayStep::new(80.0, move || email_handle.suggest()),
        AutoplayStep::new(SUGGESTION_WAIT_MS, move || email_handle.accept_word()),
        AutoplayStep::new(520.0, move || email_handle.accept_word()),
        AutoplayStep::new(700.0, move || email_handle.accept()),
        AutoplayStep::new(SUGGESTION_WAIT_MS, move || email_handle.accept()),
        AutoplayStep::new(300.0, move || email_handle.dismiss()),
    ]);
    steps.extend(typing_steps(
        CODE_TYPED,
        move |typed: String| code.set(format!("{CODE_START}{typed}")),
        code_typing,
    ));
    steps.extend([
        AutoplayStep::new(80.0, move || code_handle.suggest()),
        AutoplayStep::new(SUGGESTION_WAIT_MS, move || code_handle.accept()),
    ]);
    let options = AutoplayOptions::new().loop_after(2600.0).on_reset(move || {
        email.set(EMAIL_START.to_string());
        code.set(CODE_START.to_string());
    });
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    let is_autoplaying = autoplay.is_autoplaying();

    rsx! {
        div {
            class: "w-full max-w-[32rem]",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event: MountedEvent| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            div { class: "flex flex-col gap-5",
                div { class: "flex flex-col gap-1.5",
                    label {
                        r#for: email_id.clone(),
                        class: "text-[13px] font-medium",
                        "Reply to Maren"
                    }
                    GhostTextarea {
                        id: email_id.clone(),
                        value: email(),
                        on_value_change: move |text: String| email.set(text),
                        suggester: Suggester::Email,
                        rows: 5,
                        placeholder: "Write your reply",
                        shows_unfocused: is_autoplaying,
                        handle: email_handle,
                        on_suggestion_accept: move |kind: AcceptKind| press_hint(hint_key_of(kind)),
                        on_suggestion_dismiss: move |()| press_hint(HintKey::Escape),
                    }
                }
                div { class: "flex flex-col gap-1.5",
                    label {
                        r#for: code_id.clone(),
                        class: "text-[13px] font-medium",
                        "orders.ts, line 18"
                    }
                    GhostTextarea {
                        id: code_id.clone(),
                        value: code(),
                        on_value_change: move |text: String| code.set(text),
                        suggester: Suggester::Code,
                        monospace: true,
                        single_line: true,
                        rows: 1,
                        placeholder: "Type a line of code",
                        shows_unfocused: is_autoplaying,
                        handle: code_handle,
                        on_suggestion_accept: move |kind: AcceptKind| press_hint(hint_key_of(kind)),
                        on_suggestion_dismiss: move |()| press_hint(HintKey::Escape),
                    }
                }
                KeyHints { pressed: pressed() }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
