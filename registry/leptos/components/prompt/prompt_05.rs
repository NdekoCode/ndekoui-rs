use leptos::ev;
use leptos::html::{Div, Textarea};
use leptos::prelude::*;
use leptos::web_sys::HtmlTextAreaElement;
use ndekoui_leptos::motion::{EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue, use_keyframe_loop};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use super::parts::use_autosize::use_autosize;
use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::live_region::LiveRegion;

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
#[derive(Clone, Copy)]
struct GhostHandle {
    actions: StoredValue<Option<GhostActions>>,
}

impl Default for GhostHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl GhostHandle {
    fn accept(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.accept.run(());
    }

    fn accept_word(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.accept_word.run(());
    }

    fn dismiss(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.dismiss.run(());
    }

    /// Asks for a suggestion for the text as it is now, after a change made
    /// from outside the field.
    fn suggest(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.suggest.run(());
    }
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

fn utf16_length_of(text: &str) -> u32 {
    let units = text.encode_utf16().count();
    u32::try_from(units).unwrap_or(u32::MAX)
}

fn is_caret_at_end(field: &HtmlTextAreaElement) -> bool {
    let end = utf16_length_of(&field.value());
    let start = field.selection_start().ok().flatten();
    let finish = field.selection_end().ok().flatten();
    let is_collapsed = start == finish;
    let is_at_end = finish == Some(end);
    is_collapsed && is_at_end
}

fn caret_to_end(field: &HtmlTextAreaElement) {
    let end = utf16_length_of(&field.value());
    let _ = field.set_selection_range(end, end);
}

/// The hint read with the field, or nothing, so the server prints no text.
fn hint_of(suggestion: &str) -> Option<String> {
    let trimmed = suggestion.trim();
    if trimmed.is_empty() {
        return None;
    }
    let hint = format!(
        "Suggestion: {trimmed}. Tab accepts it, Control or Command with Right accepts one word, Escape dismisses it."
    );
    Some(hint)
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
fn WaitingDot() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let pulse = Signal::derive(move || pulse_of(should_reduce_motion.get()));
    let looped = use_keyframe_loop(pulse);
    view! { <span class=WAITING_DOT style=WAITING_DOT_FIRST_STYLE node_ref=looped></span> }
}

/// The id of the text just accepted, as the key of its tint.
fn ids_of(landed: &Option<Landed>) -> Vec<u64> {
    let ids = landed.iter().map(|current| current.id);
    ids.collect()
}

/// What is left of `suggestion` once `part` is taken from its start.
fn rest_after(suggestion: &str, part: &str) -> String {
    let rest = suggestion.strip_prefix(part);
    rest.unwrap_or_default().to_string()
}

/// The text just accepted lights for a moment behind its letters, then
/// the tint leaves.
#[component]
fn MirrorText(value: Signal<String>, landed: RwSignal<Option<Landed>>) -> impl IntoView {
    let has_landed = move || landed.with(Option::is_some);
    let landed_ids = move || landed.with(ids_of);
    let piece = move |which: fn(Landed) -> (usize, usize)| {
        let text = value.get();
        let Some(landed) = landed.get() else {
            return String::new();
        };
        let (from, to) = which(landed);
        piece_of(&text, from, to)
    };
    let before = move || piece(|landed| (0, landed.from));
    let part = move || piece(|landed| (landed.from, landed.to));
    let after = move || piece(|landed| (landed.to, usize::MAX));
    let plain = move || view! { <span>{move || value.get()}</span> };
    view! {
        <Show when=has_landed fallback=plain>
            <span>{before}</span>
            <For
                each=landed_ids
                key=|id| *id
                children=move |_| view! { <span class=LANDED_TINT>{part}</span> }
            />
            <span>{after}</span>
        </Show>
    }
}

/// A textarea that shows a faint completion after the caret: Tab takes it,
/// Ctrl or Cmd with Right takes one word and Escape dismisses it.
#[component]
fn GhostTextarea(
    id: String,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] on_value_change: Callback<String>,
    /// What would follow the text; an empty string means nothing to suggest.
    suggest: fn(&str) -> String,
    #[prop(optional)] monospace: bool,
    /// Enter never adds a line, for a field of one line such as code.
    #[prop(optional)]
    single_line: bool,
    rows: u32,
    placeholder: &'static str,
    /// Shows the suggestion without focus, for a demonstration.
    #[prop(into)]
    shows_unfocused: Signal<bool>,
    #[prop(into)] on_suggestion_accept: Callback<AcceptKind>,
    #[prop(into)] on_suggestion_dismiss: Callback<()>,
    handle: GhostHandle,
) -> impl IntoView {
    let suggestion = RwSignal::new(String::new());
    let is_waiting = RwSignal::new(false);
    let is_focused = RwSignal::new(false);
    let announcement = RwSignal::new(String::new());
    let landed = RwSignal::new(None::<Landed>);
    let next_landed_id = StoredValue::new(0u64);
    // Each pause or request takes the number it was started under; a
    // later one, or a cancel, moves it on so the earlier one does nothing.
    let request = StoredValue::new(0u64);
    let field = NodeRef::<Textarea>::new();
    let mirror = NodeRef::<Div>::new();
    let shell = NodeRef::<Div>::new();
    let hint_id = use_id();
    let timeouts = use_timeouts();
    let has_suggestion = move || suggestion.with(|text| !text.is_empty());
    let has_suggestion_now = move || suggestion.with_untracked(|text| !text.is_empty());
    let is_showing = move || is_focused.get() || shows_unfocused.get();
    let shows_suggestion = move || has_suggestion() && is_showing();
    let shows_waiting = move || is_waiting.get() && is_showing();
    let hint = move || suggestion.with(|text| hint_of(text));
    use_autosize(shell, value, MAX_HEIGHT);

    let cancel_pending = move || {
        request.update_value(|number| *number += 1);
        is_waiting.set(false);
    };
    let ask = move |text: String| {
        let Some(element) = field.get_untracked() else {
            return;
        };
        if !is_caret_at_end(&element) {
            return;
        }
        let asked = request.get_value();
        is_waiting.set(true);
        let answer = move || {
            let is_current = request.try_get_value() == Some(asked);
            if !is_current {
                return;
            }
            is_waiting.set(false);
            let next = suggest(&text);
            let has_text = !next.trim().is_empty();
            suggestion.set(next);
            if has_text {
                announcement.set(AVAILABLE_MESSAGE.to_string());
            }
        };
        timeouts.schedule(answer, ANSWER_MS);
    };
    let ask_after_pause = move |text: String| {
        cancel_pending();
        if text.trim().is_empty() {
            return;
        }
        let asked = request.get_value();
        let after_pause = move || {
            let is_current = request.try_get_value() == Some(asked);
            if !is_current {
                return;
            }
            ask(text);
        };
        timeouts.schedule(after_pause, DELAY_MS);
    };
    let change_value = move |event: ev::Event| {
        let next = event_target_value(&event);
        let previous = value.get_untracked();
        let kept_rest =
            suggestion.with_untracked(|current| kept_rest_of(current, &previous, &next));
        landed.set(None);
        on_value_change.run(next.clone());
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
    let accept = move |part: String| {
        let current = value.get_untracked();
        let next = format!("{current}{part}");
        let rest = suggestion.with_untracked(|text| rest_after(text, &part));
        next_landed_id.update_value(|id| *id += 1);
        let id = next_landed_id.get_value();
        let from = current.len();
        let to = next.len();
        landed.set(Some(Landed { from, to, id }));
        on_value_change.run(next.clone());
        let is_used_up = rest.is_empty();
        suggestion.set(rest);
        announcement.set(ACCEPTED_MESSAGE.to_string());
        request_animation_frame(move || {
            let Some(element) = field.get_untracked() else {
                return;
            };
            caret_to_end(&element);
        });
        if is_used_up {
            ask_after_pause(next);
        }
    };
    let accept_all = move || {
        let whole = suggestion.get_untracked();
        if whole.is_empty() {
            return;
        }
        accept(whole);
        on_suggestion_accept.run(AcceptKind::All);
    };
    let accept_word = move || {
        let whole = suggestion.get_untracked();
        if whole.is_empty() {
            return;
        }
        accept(first_word_of(&whole));
        on_suggestion_accept.run(AcceptKind::Word);
    };
    let suggest_now = move || {
        landed.set(None);
        suggestion.set(String::new());
        ask_after_pause(value.get_untracked());
    };
    let dismiss = move || {
        cancel_pending();
        suggestion.set(String::new());
        announcement.set(DISMISSED_MESSAGE.to_string());
        on_suggestion_dismiss.run(());
    };
    let actions = GhostActions {
        accept: Callback::new(move |()| accept_all()),
        accept_word: Callback::new(move |()| accept_word()),
        dismiss: Callback::new(move |()| dismiss()),
        suggest: Callback::new(move |()| suggest_now()),
    };
    handle.actions.set_value(Some(actions));

    let handle_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_enter = key == "Enter";
        let blocks_new_line = is_enter && single_line;
        if blocks_new_line {
            event.prevent_default();
            return;
        }
        if !has_suggestion_now() {
            return;
        }
        let is_tab = key == "Tab" && !event.shift_key();
        if is_tab {
            event.prevent_default();
            accept_all();
            return;
        }
        let has_word_modifier = event.ctrl_key() || event.meta_key();
        let is_word_key = key == "ArrowRight" && has_word_modifier;
        if is_word_key {
            event.prevent_default();
            accept_word();
            return;
        }
        if key == "Escape" {
            event.prevent_default();
            dismiss();
        }
    };
    let handle_focus = move |_: ev::FocusEvent| {
        is_focused.set(true);
        let has_pending = has_suggestion_now() || is_waiting.get_untracked();
        if !has_pending {
            ask_after_pause(value.get_untracked());
        }
    };
    let handle_blur = move |_: ev::FocusEvent| {
        is_focused.set(false);
        cancel_pending();
    };
    let follow_scroll = move |_: ev::Event| {
        let Some(element) = field.get_untracked() else {
            return;
        };
        let Some(layer) = mirror.get_untracked() else {
            return;
        };
        layer.set_scroll_top(element.scroll_top());
    };
    let handle_select = move |_: ev::Event| {
        let Some(element) = field.get_untracked() else {
            return;
        };
        if is_caret_at_end(&element) {
            return;
        }
        if has_suggestion_now() {
            suggestion.set(String::new());
        }
        if is_waiting.get_untracked() {
            cancel_pending();
        }
    };
    let starting_text = value.get_untracked();
    let font = monospace_of(monospace);
    let mirror_class = cn(&[TEXT_BOX, MIRROR, font]);
    let field_class = cn(&[TEXT_BOX, FIELD, font]);
    let spell_check = spell_check_of(monospace);
    let describer = hint_id.clone();

    view! {
        <div class=FIELD_SHELL node_ref=shell>
            <div node_ref=mirror aria-hidden="true" class=mirror_class>
                <MirrorText value=value landed=landed />
                <Show when=shows_suggestion>
                    <span class="text-muted-foreground/60">{move || suggestion.get()}</span>
                </Show>
                <Show when=shows_waiting>
                    <WaitingDot />
                </Show>
            </div>
            <textarea
                node_ref=field
                prop:value=value
                on:input=change_value
                on:keydown=handle_keys
                on:focus=handle_focus
                on:blur=handle_blur
                on:scroll=follow_scroll
                on:select=handle_select
                aria-describedby=describer
                spellcheck=spell_check
                class=field_class
                id=id
                rows=rows
                placeholder=placeholder
            >
                {starting_text}
            </textarea>
            <span id=hint_id class="sr-only">
                {hint}
            </span>
            <LiveRegion message=announcement />
        </div>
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

/// The keys of the field, each pressed down as the demonstration uses it.
#[component]
fn KeyHints(#[prop(into)] pressed: Signal<Option<HintKey>>) -> impl IntoView {
    let class_for = move |key: HintKey| {
        let is_pressed = pressed.get() == Some(key);
        cn(&[KEY_MOTION, key_class_of(is_pressed)])
    };
    let tab_class = Signal::derive(move || class_for(HintKey::Tab));
    let word_class = Signal::derive(move || class_for(HintKey::Word));
    let escape_class = Signal::derive(move || class_for(HintKey::Escape));
    view! {
        <p class="text-muted-foreground flex flex-wrap items-center gap-x-3 gap-y-1 text-xs">
            <span class="inline-flex items-center gap-1">
                <Kbd class=tab_class>"Tab"</Kbd>
                " accepts"
            </span>
            <span class="inline-flex items-center gap-1">
                <KbdGroup attr:aria-hidden="true">
                    <Kbd class=word_class>"Ctrl"</Kbd>
                    <Kbd class=word_class>"→"</Kbd>
                </KbdGroup>
                <span class="sr-only">"Control or Command with Right"</span>
                "one word"
            </span>
            <span class="inline-flex items-center gap-1">
                <Kbd class=escape_class>"Esc"</Kbd>
                " dismisses"
            </span>
        </p>
    }
}

/// A faint completion after the caret in a textarea or a line of code: Tab
/// takes it, Ctrl or Cmd with Right takes one word and Escape dismisses it.
#[component]
pub fn Prompt05() -> impl IntoView {
    let email = RwSignal::new(EMAIL_START.to_string());
    let code = RwSignal::new(CODE_START.to_string());
    let pressed = RwSignal::new(None::<HintKey>);
    let email_handle = GhostHandle::default();
    let code_handle = GhostHandle::default();
    let timeouts = use_timeouts();
    let email_id = use_id();
    let code_id = use_id();
    let press_hint = move |key: HintKey| {
        pressed.set(Some(key));
        timeouts.schedule(move || pressed.set(None), KEY_PRESS_MS);
    };
    let type_email = Callback::new(move |typed: String| email.set(format!("{EMAIL_START}{typed}")));
    let type_code = Callback::new(move |typed: String| code.set(format!("{CODE_START}{typed}")));
    let reset_fields = move || {
        email.set(EMAIL_START.to_string());
        code.set(CODE_START.to_string());
    };
    let email_typing = TypingOptions {
        start_after: 900.0,
        character_ms: 70.0,
    };
    let code_typing = TypingOptions {
        start_after: 700.0,
        character_ms: 90.0,
    };
    let mut steps = typing_steps(EMAIL_TYPED, type_email, email_typing);
    steps.extend([
        AutoplayStep::new(80.0, move || email_handle.suggest()),
        AutoplayStep::new(SUGGESTION_WAIT_MS, move || email_handle.accept_word()),
        AutoplayStep::new(520.0, move || email_handle.accept_word()),
        AutoplayStep::new(700.0, move || email_handle.accept()),
        AutoplayStep::new(SUGGESTION_WAIT_MS, move || email_handle.accept()),
        AutoplayStep::new(300.0, move || email_handle.dismiss()),
    ]);
    steps.extend(typing_steps(CODE_TYPED, type_code, code_typing));
    steps.extend([
        AutoplayStep::new(80.0, move || code_handle.suggest()),
        AutoplayStep::new(SUGGESTION_WAIT_MS, move || code_handle.accept()),
    ]);
    let options = AutoplayOptions::new()
        .loop_after(2600.0)
        .on_reset(reset_fields);
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    let accept_hint = Callback::new(move |kind: AcceptKind| press_hint(hint_key_of(kind)));
    let dismiss_hint = Callback::new(move |()| press_hint(HintKey::Escape));
    let email_label_for = email_id.clone();
    let code_label_for = code_id.clone();

    view! {
        <div node_ref=demo.node_ref class="w-full max-w-[32rem]">
            <div class="flex flex-col gap-5">
                <div class="flex flex-col gap-1.5">
                    <label for=email_label_for class="text-[13px] font-medium">
                        "Reply to Maren"
                    </label>
                    <GhostTextarea
                        id=email_id
                        value=email
                        on_value_change=move |text: String| email.set(text)
                        suggest=suggest_email
                        rows=5
                        placeholder="Write your reply"
                        shows_unfocused=demo.is_autoplaying
                        handle=email_handle
                        on_suggestion_accept=accept_hint
                        on_suggestion_dismiss=dismiss_hint
                    />
                </div>
                <div class="flex flex-col gap-1.5">
                    <label for=code_label_for class="text-[13px] font-medium">
                        "orders.ts, line 18"
                    </label>
                    <GhostTextarea
                        id=code_id
                        value=code
                        on_value_change=move |text: String| code.set(text)
                        suggest=suggest_code
                        monospace=true
                        single_line=true
                        rows=1
                        placeholder="Type a line of code"
                        shows_unfocused=demo.is_autoplaying
                        handle=code_handle
                        on_suggestion_accept=accept_hint
                        on_suggestion_dismiss=dismiss_hint
                    />
                </div>
                <KeyHints pressed=pressed />
            </div>
        </div>
    }
}
