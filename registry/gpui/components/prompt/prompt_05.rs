use gpui::{Bounds, HighlightStyle, KeyDownEvent, Pixels, Point, StyledText, point};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::motion::{
    CubicBezier, EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue, Transition, use_entrance,
    use_keyframe_loop, use_moving_value,
};
use ndekoui_gpui::page::TextTint;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::live_region::LiveRegion;

use super::parts::use_autosize::use_autosize;

fn text_box_look() -> Look {
    Look::new()
        .border_1()
        .border_color(transparent_black())
        .px_2p5()
        .py_2()
        .text_base()
        .line_height(relative(1.5))
        .md(|look| look.text_size(px(13.0)))
}

fn field_shell_look() -> Look {
    Look::new()
        .relative()
        .rounded(theme().radius_md)
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .transition(Moves::SHADOW, 150, Curve::Default)
        .focus_within(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn mirror_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .whitespace_normal()
        .text_color(transparent_black())
}

fn field_look() -> Look {
    Look::new()
        .relative()
        .block()
        .w_full()
        .bg(transparent_black())
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
}

const DOT_PX: f32 = 6.0;

const DOT_GAP: Pixels = px(4.0);

/// The border and the padding above the first line of the field.
const TEXT_INSET: Pixels = px(9.0);

const LANDED_SHARE: f64 = 0.2;

const LANDED_FADE: Transition = Transition::tween(0.7, CubicBezier::new(0.0, 0.0, 0.2, 1.0));

fn waiting_dot_look() -> Look {
    Look::new()
        .absolute()
        .bg(theme().primary)
        .size(px(DOT_PX))
        .rounded_full()
}

const DELAY_MS: u64 = 300;

const ANSWER_MS: u64 = 420;

const MAX_HEIGHT: f64 = 240.0;

const ACCEPTED_MESSAGE: &str = "Suggestion accepted";

const AVAILABLE_MESSAGE: &str = "Suggestion available, press Tab to accept";

const DISMISSED_MESSAGE: &str = "Suggestion dismissed";

fn key_motion_look() -> Look {
    Look::new().transition(Moves::MOVE | Moves::COLORS, 150, Curve::Default)
}

fn pressed_key_look() -> Look {
    Look::new()
        .scale(0.9)
        .bg(theme().primary.opacity(0.15))
        .text_color(theme().primary_ink)
}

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

#[derive(Clone, Copy, PartialEq)]
struct Landed {
    from: usize,
    to: usize,
    id: u64,
}

#[derive(Clone)]
struct GhostActions {
    accept: Callback<()>,
    accept_word: Callback<()>,
    dismiss: Callback<()>,
    suggest: Callback<()>,
}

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

    fn suggest(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.suggest.call(());
    }
}

#[track_caller]
fn use_ghost_handle(window: &mut Window, cx: &mut App) -> GhostHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
    GhostHandle { actions }
}

fn appended_part<'a>(previous: &str, next: &'a str) -> Option<&'a str> {
    next.strip_prefix(previous)
}

fn kept_rest_of(suggestion: &str, previous: &str, next: &str) -> Option<String> {
    let typed = appended_part(previous, next)?;
    if typed.is_empty() {
        return None;
    }
    let rest = suggestion.strip_prefix(typed)?;
    Some(rest.to_string())
}

fn rest_after(suggestion: &str, part: &str) -> String {
    let rest = suggestion.strip_prefix(part);
    rest.unwrap_or_default().to_string()
}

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

/// A field nobody types in, as the demonstration fills it, has its caret at the end.
fn with_caret(selector: &str, text: &str, then: impl FnOnce(bool) + 'static) {
    if !page::has_focus_inside(selector) {
        then(true);
        return;
    }
    let length = text.chars().count();
    page::with_selection_on(selector, move |start, end| {
        let is_collapsed = start == end;
        let is_last = end == length;
        then(is_collapsed && is_last);
    });
}

fn caret_to_end(selector: &str) {
    if page::has_focus_inside(selector) {
        page::caret_at_end_on(selector);
    }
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

fn monospace_of(is_monospace: bool) -> Look {
    if is_monospace {
        return Look::new().font_family(MONO);
    }
    Look::new()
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

struct WaitingDot {
    key: Key,
    spot: Point<Pixels>,
}

component!(WaitingDot);

impl RenderOnce for WaitingDot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let looped = use_keyframe_loop(window, cx, &pulse_of(should_reduce_motion()));
        div()
            .look(waiting_dot_look().left(self.spot.x).top(self.spot.y))
            .carried(looped)
    }
}

/// The accepted part is tinted, then the tint goes.
struct LandedTint {
    key: Key,
    selector: String,
    landed: Landed,
}

component!(LandedTint);

impl RenderOnce for LandedTint {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let has_entered = use_entrance(window, cx);
        let mut target = LANDED_SHARE;
        if has_entered() {
            target = 0.0;
        }
        let share = use_moving_value(window, cx, target, &LANDED_FADE, 0.0);
        let tint = TextTint {
            range: self.landed.from..self.landed.to,
            color: theme().primary.opacity(share as f32),
            radius: px(3.0),
            share: 1.0,
        };
        page::tint_text(self.selector, vec![tint])
    }
}

/// The suggestion after the text it follows, which the field draws itself.
fn ghost_text(value: &str, suggestion: &str) -> StyledText {
    let whole = format!("{value}{suggestion}");
    let range = value.len()..whole.len();
    let muted = HighlightStyle {
        color: Some(theme().muted_foreground.opacity(0.6)),
        ..HighlightStyle::default()
    };
    StyledText::new(whole).with_highlights([(range, muted)])
}

/// Where the text of the field is in its box, as last drawn.
struct TextPlace {
    scrolled: Pixels,
    end: Point<Pixels>,
}

fn text_place_of(
    selector: &str,
    value: &str,
    shell: Option<Bounds<Pixels>>,
    cx: &App,
) -> Option<TextPlace> {
    let shell = shell?;
    let lines = page::text_boxes_on(selector, 0..value.len(), cx);
    let first = lines.first()?;
    let last = lines.last()?;
    let first_top = first.top() - shell.top();
    let scrolled = first_top - TEXT_INSET;
    let half = px(DOT_PX / 2.0);
    let right = last.right() - shell.left();
    let middle = last.center().y - shell.top();
    Some(TextPlace {
        scrolled: scrolled.min(px(0.0)),
        end: point(right + DOT_GAP, middle - half),
    })
}

struct GhostTextarea {
    key: Key,
    id: String,
    value: String,
    on_value_change: EventHandler<String>,
    suggester: Suggester,
    monospace: bool,
    single_line: bool,
    rows: u32,
    placeholder: &'static str,
    shows_unfocused: bool,
    on_suggestion_accept: EventHandler<AcceptKind>,
    on_suggestion_dismiss: EventHandler<()>,
    handle: GhostHandle,
}

component!(GhostTextarea);

impl GhostTextarea {
    #[track_caller]
    pub fn new(suggester: Suggester, handle: GhostHandle) -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            value: String::new(),
            on_value_change: Callback::new(|_| {}),
            suggester,
            monospace: false,
            single_line: false,
            rows: 0,
            placeholder: "",
            shows_unfocused: false,
            on_suggestion_accept: Callback::new(|_| {}),
            on_suggestion_dismiss: Callback::new(|_| {}),
            handle,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn monospace(mut self, monospace: bool) -> Self {
        self.monospace = monospace;
        self
    }

    pub fn single_line(mut self, single_line: bool) -> Self {
        self.single_line = single_line;
        self
    }

    pub fn rows(mut self, rows: u32) -> Self {
        self.rows = rows;
        self
    }

    pub fn placeholder(mut self, placeholder: &'static str) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn shows_unfocused(mut self, shows_unfocused: bool) -> Self {
        self.shows_unfocused = shows_unfocused;
        self
    }

    pub fn on_suggestion_accept(
        mut self,
        on_suggestion_accept: impl Fn(AcceptKind) + 'static,
    ) -> Self {
        self.on_suggestion_accept = Callback::new(on_suggestion_accept);
        self
    }

    pub fn on_suggestion_dismiss(mut self, on_suggestion_dismiss: impl Fn(()) + 'static) -> Self {
        self.on_suggestion_dismiss = Callback::new(on_suggestion_dismiss);
        self
    }
}

impl RenderOnce for GhostTextarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            value,
            on_value_change,
            suggester,
            monospace,
            single_line,
            rows,
            placeholder,
            shows_unfocused,
            on_suggestion_accept,
            on_suggestion_dismiss,
            handle,
            ..
        } = self;

        let suggestion = use_signal(window, cx, String::new);
        let is_waiting = use_signal(window, cx, || false);
        let is_focused = use_signal(window, cx, || false);
        let announcement = use_signal(window, cx, String::new);
        let landed = use_signal(window, cx, || None::<Landed>);
        let next_landed_id = use_hook(window, cx, || CopyValue::new(0u64));
        let request = use_hook(window, cx, || CopyValue::new(0u64));
        let latest = use_hook(window, cx, || CopyValue::new(String::new()));
        latest.set(value.clone());
        let timeouts = use_timeouts(window, cx);
        let autosize = use_autosize(window, cx, &value, MAX_HEIGHT);
        let has_suggestion = !suggestion.read().is_empty();
        let is_showing = is_focused() || shows_unfocused;
        let shows_suggestion = has_suggestion && is_showing;
        let shows_waiting = is_waiting() && is_showing;
        let hint = hint_of(&suggestion.read());

        let cancel_pending = {
            let is_waiting = is_waiting.clone();
            let request = request.clone();
            move || {
                request.with_mut(|number| *number += 1);
                is_waiting.set(false);
            }
        };
        let ask = {
            let announcement = announcement.clone();
            let autosize = autosize.clone();
            let is_waiting = is_waiting.clone();
            let request = request.clone();
            let suggestion = suggestion.clone();
            let timeouts = timeouts.clone();
            move |text: String| {
                let asked = request.cloned();
                let current = text.clone();
                with_caret(&autosize.selector(), &current, move |is_at_end| {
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
            }
        };
        let ask_after_pause = {
            let cancel_pending = cancel_pending.clone();
            move |text: String| {
                cancel_pending();
                if text.trim().is_empty() {
                    return;
                }
                let asked = request.cloned();
                let after_pause = {
                    let ask = ask.clone();
                    let request = request.clone();
                    move || {
                        let is_current = request.try_peek().is_ok_and(|number| *number == asked);
                        if !is_current {
                            return;
                        }
                        ask(text);
                    }
                };
                timeouts.schedule(after_pause, DELAY_MS);
            }
        };
        let change_value = {
            let ask_after_pause = ask_after_pause.clone();
            let landed = landed.clone();
            let latest = latest.clone();
            let on_value_change = on_value_change.clone();
            let suggestion = suggestion.clone();
            move |event: FormEvent| {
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
            }
        };
        let accept = {
            let announcement = announcement.clone();
            let ask_after_pause = ask_after_pause.clone();
            let autosize = autosize.clone();
            let landed = landed.clone();
            let latest = latest.clone();
            let suggestion = suggestion.clone();
            move |part: String| {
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
                caret_to_end(&autosize.selector());
                if is_used_up {
                    ask_after_pause(next);
                }
            }
        };
        let accept_all = {
            let accept = accept.clone();
            let on_suggestion_accept = on_suggestion_accept.clone();
            let suggestion = suggestion.clone();
            move || {
                let whole = suggestion.peek().clone();
                if whole.is_empty() {
                    return;
                }
                accept(whole);
                on_suggestion_accept.call(AcceptKind::All);
            }
        };
        let accept_word = {
            let suggestion = suggestion.clone();
            move || {
                let whole = suggestion.peek().clone();
                if whole.is_empty() {
                    return;
                }
                accept(first_word_of(&whole));
                on_suggestion_accept.call(AcceptKind::Word);
            }
        };
        let suggest_now = {
            let ask_after_pause = ask_after_pause.clone();
            let landed = landed.clone();
            let latest = latest.clone();
            let suggestion = suggestion.clone();
            move || {
                landed.set(None);
                suggestion.set(String::new());
                ask_after_pause(latest.cloned());
            }
        };
        let dismiss = {
            let announcement = announcement.clone();
            let cancel_pending = cancel_pending.clone();
            let suggestion = suggestion.clone();
            move || {
                cancel_pending();
                suggestion.set(String::new());
                announcement.set(DISMISSED_MESSAGE.to_string());
                on_suggestion_dismiss.call(());
            }
        };
        let accept_callback = use_callback(window, cx, {
            let accept_all = accept_all.clone();
            move |()| accept_all()
        });
        let accept_word_callback = use_callback(window, cx, {
            let accept_word = accept_word.clone();
            move |()| accept_word()
        });
        let dismiss_callback = use_callback(window, cx, {
            let dismiss = dismiss.clone();
            move |()| dismiss()
        });
        let suggest_callback = use_callback(window, cx, move |()| suggest_now());
        let kept = handle.actions;
        kept.set(Some(GhostActions {
            accept: accept_callback,
            accept_word: accept_word_callback,
            dismiss: dismiss_callback,
            suggest: suggest_callback,
        }));

        let handle_keys = {
            let suggestion = suggestion.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                let is_enter = key == WebKey::Enter;
                let blocks_new_line = is_enter && single_line;
                if blocks_new_line {
                    prevent_default();
                    return;
                }
                let has_suggestion_now = !suggestion.peek().is_empty();
                if !has_suggestion_now {
                    return;
                }
                let modifiers = event.keystroke.modifiers;
                let is_tab = key == WebKey::Tab && !modifiers.shift;
                if is_tab {
                    prevent_default();
                    accept_all();
                    return;
                }
                let has_word_modifier = modifiers.control || modifiers.platform;
                let is_word_key = key == WebKey::ArrowRight && has_word_modifier;
                if is_word_key {
                    prevent_default();
                    accept_word();
                    return;
                }
                if key == WebKey::Escape {
                    prevent_default();
                    dismiss();
                }
            }
        };
        let handle_focus = {
            let is_focused = is_focused.clone();
            let is_waiting = is_waiting.clone();
            let suggestion = suggestion.clone();
            move |_: ()| {
                is_focused.set(true);
                let has_suggestion_now = !suggestion.peek().is_empty();
                let has_pending = has_suggestion_now || *is_waiting.peek();
                if !has_pending {
                    ask_after_pause(latest.cloned());
                }
            }
        };
        let handle_blur = {
            let cancel_pending = cancel_pending.clone();
            move |_: ()| {
                is_focused.set(false);
                cancel_pending();
            }
        };
        let handle_select = move |()| {
            let current = latest.cloned();
            let cancel_pending = cancel_pending.clone();
            with_caret(&autosize.selector(), &current, move |is_at_end| {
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
        let own_mirror_look = cn([text_box_look(), mirror_look(), font.clone()]);
        let own_field_look = cn([text_box_look(), field_look(), font]);
        let shown_suggestion = suggestion();
        let selector = autosize.selector();
        let shell = use_box(window, cx);
        let place = text_place_of(&selector, &value, shell.get(), cx);
        let scrolled = place.as_ref().map_or(px(0.0), |place| place.scrolled);
        let dot = place.filter(|_| shows_waiting);

        div()
            .look(field_shell_look())
            .when(shows_suggestion, |parent| {
                parent.child(
                    div().look(own_mirror_look).data("aria-hidden", true).child(
                        div()
                            .look(Look::new().mt(scrolled))
                            .child(ghost_text(&value, &shown_suggestion)),
                    ),
                )
            })
            .when_some(landed(), |parent, landed| {
                let tint = LandedTint {
                    key: Key::here(),
                    selector: selector.clone(),
                    landed,
                };
                parent.child(tint.key(landed.id.to_string()))
            })
            .child(
                html::textarea()
                    .look(own_field_look)
                    .value(value)
                    .on_input(change_value)
                    .on_key_down(handle_keys)
                    .on_focus(handle_focus)
                    .on_blur(handle_blur)
                    .on_select(handle_select)
                    .data(autosize.data_name(), true)
                    .grows_to(autosize.grows_to())
                    .id(id)
                    .rows(rows)
                    .placeholder(placeholder),
            )
            .when_some(dot, |parent, place| {
                parent.child(WaitingDot {
                    key: Key::here(),
                    spot: place.end,
                })
            })
            .child(shell.probe())
            .child(div().look(Look::new().sr_only()).child(hint))
            .child(LiveRegion::new().message(announcement()))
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

fn key_look_of(is_pressed: bool) -> Look {
    if is_pressed {
        return pressed_key_look();
    }
    Look::new()
}

fn hint_key_of(kind: AcceptKind) -> HintKey {
    if kind == AcceptKind::Word {
        return HintKey::Word;
    }
    HintKey::Tab
}

fn key_looks_of(pressed: Option<HintKey>, key: HintKey) -> Look {
    let is_pressed = pressed == Some(key);
    cn([key_motion_look(), key_look_of(is_pressed)])
}

struct KeyHints {
    key: Key,
    pressed: Option<HintKey>,
}

component!(KeyHints);

impl KeyHints {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            pressed: None,
        }
    }

    pub fn pressed(mut self, pressed: HintKey) -> Self {
        self.pressed = Some(pressed);
        self
    }
}

impl RenderOnce for KeyHints {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { pressed, .. } = self;

        let tab_look = key_looks_of(pressed, HintKey::Tab);
        let word_look = key_looks_of(pressed, HintKey::Word);
        let escape_look = key_looks_of(pressed, HintKey::Escape);
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .gap_y_1()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1())
                    .child(Kbd::new().look(tab_look).child("Tab"))
                    .child(" accepts"),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1())
                    .child(
                        KbdGroup::new()
                            .data("aria-hidden", true)
                            .child(Kbd::new().look(word_look.clone()).child("Ctrl"))
                            .child(Kbd::new().look(word_look).child("→")),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child("Control or Command with Right"),
                    )
                    .child("one word"),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1())
                    .child(Kbd::new().look(escape_look).child("Esc"))
                    .child(" dismisses"),
            )
    }
}

pub struct Prompt05 {
    key: Key,
}

component!(Prompt05);
ndekoui_gpui::default_new!(Prompt05);

#[allow(dead_code)]
impl Prompt05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Prompt05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let email = use_signal(window, cx, || EMAIL_START.to_string());
        let code = use_signal(window, cx, || CODE_START.to_string());
        let pressed = use_signal(window, cx, || None::<HintKey>);
        let email_handle = use_ghost_handle(window, cx);
        let code_handle = use_ghost_handle(window, cx);
        let timeouts = use_timeouts(window, cx);
        let email_id = use_id(window, cx);
        let code_id = use_id(window, cx);
        let press_hint = {
            let pressed = pressed.clone();
            move |key: HintKey| {
                pressed.set(Some(key));
                timeouts.schedule(
                    {
                        let pressed = pressed.clone();
                        move || pressed.set(None)
                    },
                    KEY_PRESS_MS,
                );
            }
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
            {
                let email = email.clone();
                move |typed: String| email.set(format!("{EMAIL_START}{typed}"))
            },
            email_typing,
        );
        steps.extend([
            AutoplayStep::new(80.0, {
                let email_handle = email_handle.clone();
                move || email_handle.suggest()
            }),
            AutoplayStep::new(SUGGESTION_WAIT_MS, {
                let email_handle = email_handle.clone();
                move || email_handle.accept_word()
            }),
            AutoplayStep::new(520.0, {
                let email_handle = email_handle.clone();
                move || email_handle.accept_word()
            }),
            AutoplayStep::new(700.0, {
                let email_handle = email_handle.clone();
                move || email_handle.accept()
            }),
            AutoplayStep::new(SUGGESTION_WAIT_MS, {
                let email_handle = email_handle.clone();
                move || email_handle.accept()
            }),
            AutoplayStep::new(300.0, {
                let email_handle = email_handle.clone();
                move || email_handle.dismiss()
            }),
        ]);
        steps.extend(typing_steps(
            CODE_TYPED,
            {
                let code = code.clone();
                move |typed: String| code.set(format!("{CODE_START}{typed}"))
            },
            code_typing,
        ));
        steps.extend([
            AutoplayStep::new(80.0, {
                let code_handle = code_handle.clone();
                move || code_handle.suggest()
            }),
            AutoplayStep::new(SUGGESTION_WAIT_MS, {
                let code_handle = code_handle.clone();
                move || code_handle.accept()
            }),
        ]);
        let options = AutoplayOptions::new().loop_after(2600.0).on_reset({
            let code = code.clone();
            let email = email.clone();
            move || {
                email.set(EMAIL_START.to_string());
                code.set(CODE_START.to_string());
            }
        });
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let is_autoplaying = autoplay.is_autoplaying();

        div()
            .look(cn([
                Look::new().w_full().max_w(rems(32.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_5())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                html::label()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .r#for(email_id.clone())
                                    .child("Reply to Maren"),
                            )
                            .child(
                                GhostTextarea::new(Suggester::Email, email_handle)
                                    .id(email_id.clone())
                                    .value(email())
                                    .on_value_change(move |text: String| email.set(text))
                                    .rows(5)
                                    .placeholder("Write your reply")
                                    .shows_unfocused(is_autoplaying)
                                    .on_suggestion_accept({
                                        let press_hint = press_hint.clone();
                                        move |kind: AcceptKind| press_hint(hint_key_of(kind))
                                    })
                                    .on_suggestion_dismiss({
                                        let press_hint = press_hint.clone();
                                        move |()| press_hint(HintKey::Escape)
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                html::label()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .r#for(code_id.clone())
                                    .child("orders.ts, line 18"),
                            )
                            .child(
                                GhostTextarea::new(Suggester::Code, code_handle)
                                    .id(code_id.clone())
                                    .value(code())
                                    .on_value_change(move |text: String| code.set(text))
                                    .monospace(true)
                                    .single_line(true)
                                    .rows(1)
                                    .placeholder("Type a line of code")
                                    .shows_unfocused(is_autoplaying)
                                    .on_suggestion_accept({
                                        let press_hint = press_hint.clone();
                                        move |kind: AcceptKind| press_hint(hint_key_of(kind))
                                    })
                                    .on_suggestion_dismiss(move |()| press_hint(HintKey::Escape)),
                            ),
                    )
                    .child(
                        KeyHints::new()
                            .when_some(pressed(), |parent, pressed| parent.pressed(pressed)),
                    ),
            )
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
