use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::HistoryIcon;
use ndekoui_gpui::pointer_area::{PointerSpot, PointerStep, use_pointer_area};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, pressed_quiet_of, use_press};
use crate::components::lib::recipes::control_recipe;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::label::Label;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::textarea::Textarea;

const SNAPSHOT_MS: u64 = 450;
const MAX_VERSIONS: usize = 40;
const HELD_UNDO_REPEATS_PER_STEP: u32 = 4;

const FIRST_SENTENCE: &str = "Ship the export on Friday.";
const SECOND_SENTENCE: &str = "Ask Mei about the totals row.";
const THIRD_SENTENCE: &str = "Hold the release until Monday.";

fn view_look() -> Look {
    Look::new()
        .whitespace_normal()
        .using(|look, vars| look.max_h(vars.lh(12.0)))
        .min_h_16()
        .overflow_hidden()
        .px_2p5()
        .py_2()
        .line_height(relative(1.5))
}

fn returning_word_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .transition(Moves::COLORS | Moves::OPACITY, 200, Curve::OutStrong)
        .starting(|look| look.opacity(0.0))
}

const SLIDER_KEYS: [&str; 8] = [
    "ArrowLeft",
    "ArrowRight",
    "ArrowUp",
    "ArrowDown",
    "Home",
    "End",
    "Enter",
    "Escape",
];

fn versions() -> Vec<String> {
    vec![
        FIRST_SENTENCE.to_string(),
        format!("{FIRST_SENTENCE} {SECOND_SENTENCE}"),
        SECOND_SENTENCE.to_string(),
        format!("{SECOND_SENTENCE} {THIRD_SENTENCE}"),
    ]
}

fn final_text() -> String {
    format!("{SECOND_SENTENCE} {THIRD_SENTENCE}")
}

#[derive(Clone)]
struct Token {
    text: String,
    is_returning: bool,
}

#[derive(Clone, Copy, Default)]
struct HeldUndo {
    is_held: bool,
    repeats: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    Rewind,
}

fn frames_of(history: &[String], text: &str) -> Vec<String> {
    let mut frames = history.to_vec();
    let last = history.last().map(String::as_str);
    if last != Some(text) {
        frames.push(text.to_string());
    }
    frames
}

fn with_snapshot(history: &mut Vec<String>, text: &str) {
    let last = history.last().map(String::as_str);
    let is_new = last != Some(text);
    let has_content = !text.is_empty();
    let is_kept = is_new && has_content;
    if !is_kept {
        return;
    }
    history.push(text.to_string());
    let extra = history.len().saturating_sub(MAX_VERSIONS);
    history.drain(..extra);
}

fn pieces_of(text: &str) -> Vec<String> {
    let mut pieces = vec![String::new()];
    let mut is_in_space = false;
    for char in text.chars() {
        let is_space = char.is_whitespace();
        if is_space != is_in_space {
            pieces.push(String::new());
            is_in_space = is_space;
        }
        if let Some(piece) = pieces.last_mut() {
            piece.push(char);
        }
    }
    if is_in_space {
        pieces.push(String::new());
    }
    pieces
}

fn tokens_of(shown_text: &str, now_text: &str) -> Vec<Token> {
    let mut remaining: Vec<&str> = now_text.split_whitespace().collect();
    pieces_of(shown_text)
        .into_iter()
        .map(|text| {
            let is_space = text.trim().is_empty();
            if is_space {
                return Token {
                    text,
                    is_returning: false,
                };
            }
            let found = remaining.iter().position(|word| *word == text);
            let Some(position) = found else {
                return Token {
                    text,
                    is_returning: true,
                };
            };
            remaining.swap_remove(position);
            Token {
                text,
                is_returning: false,
            }
        })
        .collect()
}

fn share_of(index: usize, count: usize) -> f64 {
    let last_index = count.saturating_sub(1);
    if last_index == 0 {
        return 1.0;
    }
    index as f64 / last_index as f64
}

fn version_label_of(index: usize, count: usize) -> String {
    let is_now = index + 1 == count;
    if is_now {
        return "Now".to_string();
    }
    let number = index + 1;
    format!("Version {number} of {count}")
}

fn clamped_index(index: isize, count: usize) -> usize {
    let last_index = count as isize - 1;
    let clamped = index.max(0).min(last_index);
    clamped.max(0) as usize
}

fn rounded(value: f64) -> f64 {
    let lifted = value + 0.5;
    lifted.floor()
}

fn index_at(share: f64, count: usize) -> usize {
    let last_index = count.saturating_sub(1) as f64;
    rounded(share * last_index) as usize
}

fn is_undo_key(event: &KeyDownEvent) -> bool {
    let modifiers = event.keystroke.modifiers;
    let has_modifier = modifiers.platform || modifiers.control;
    let key = html::key_of(&event).to_string().to_lowercase();
    let is_z = key == "z";
    has_modifier && is_z
}

fn shown_index_of(rewind_index: Option<usize>, count: usize) -> usize {
    let last_index = count.saturating_sub(1);
    rewind_index.unwrap_or(last_index)
}

fn if_rewinding(is_rewinding: bool, look: Look) -> Look {
    if is_rewinding {
        return look;
    }
    Look::new()
}

struct RewindView {
    key: Key,
    shown_text: String,
    now_text: String,
}

component!(RewindView);

impl RewindView {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            shown_text: String::new(),
            now_text: String::new(),
        }
    }

    pub fn shown_text(mut self, shown_text: impl Into<String>) -> Self {
        self.shown_text = shown_text.into();
        self
    }

    pub fn now_text(mut self, now_text: impl Into<String>) -> Self {
        self.now_text = now_text.into();
        self
    }
}

impl RenderOnce for RewindView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            shown_text,
            now_text,
            ..
        } = self;

        let tokens = tokens_of(&shown_text, &now_text);
        let look = cn([
            control_recipe(),
            view_look(),
            Look::new()
                .border_color(theme().foreground.opacity(0.3))
                .ring(px(3.0), theme().ring.opacity(0.25))
                .col_start(1)
                .row_start(1),
        ]);
        div()
            .look(look)
            .data("aria-hidden", true)
            .children(tokens.into_iter().enumerate().map(|(index, token)| {
                div()
                    .id(format!("{index}-{}", token.text))
                    .look(
                        token
                            .is_returning
                            .then(|| returning_word_look())
                            .unwrap_or_default(),
                    )
                    .child(token.text.clone())
            }))
    }
}

struct Scrubber {
    key: Key,
    index: usize,
    count: usize,
    on_slider_mounted: EventHandler<FocusHandle>,
    on_index_change: EventHandler<usize>,
    on_keep: EventHandler<()>,
    on_cancel: EventHandler<()>,
}

component!(Scrubber);

impl Scrubber {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            count: 0,
            on_slider_mounted: Callback::new(|_| {}),
            on_index_change: Callback::new(|_| {}),
            on_keep: Callback::new(|_| {}),
            on_cancel: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn on_slider_mounted(mut self, on_slider_mounted: impl Fn(FocusHandle) + 'static) -> Self {
        self.on_slider_mounted = Callback::new(on_slider_mounted);
        self
    }

    pub fn on_index_change(mut self, on_index_change: impl Fn(usize) + 'static) -> Self {
        self.on_index_change = Callback::new(on_index_change);
        self
    }

    pub fn on_keep(mut self, on_keep: impl Fn(()) + 'static) -> Self {
        self.on_keep = Callback::new(on_keep);
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }
}

impl RenderOnce for Scrubber {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            index,
            count,
            on_slider_mounted,
            on_index_change,
            on_keep,
            on_cancel,
            ..
        } = self;

        let area = use_pointer_area(window, cx);
        let share = share_of(index, count);
        let offset = share * 100.0;
        let thumb_style =
            Look::new().using(move |look, vars| look.translate(vars.cqw(offset as f32), px(0.0)));
        let label = version_label_of(index, count);
        let value_now = index + 1;
        let scrub = {
            let on_index_change = on_index_change.clone();
            let on_keep = on_keep.clone();
            move |step: PointerStep, spot: PointerSpot| match step {
                PointerStep::Press | PointerStep::Drag => {
                    on_index_change.call(index_at(spot.share_x(), count));
                }
                PointerStep::Release => on_keep.call(()),
                PointerStep::Hover | PointerStep::Leave => {}
            }
        };
        let move_with_keys = {
            let count = count.clone();
            let on_cancel = on_cancel.clone();
            let on_keep = on_keep.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                let current = index as isize;
                let last_index = count.saturating_sub(1);
                match key.as_str() {
                    "ArrowLeft" | "ArrowDown" => {
                        on_index_change.call(clamped_index(current - 1, count))
                    }
                    "ArrowRight" | "ArrowUp" => {
                        on_index_change.call(clamped_index(current + 1, count))
                    }
                    "Home" => on_index_change.call(0),
                    "End" => on_index_change.call(last_index),
                    "Enter" => on_keep.call(()),
                    "Escape" => on_cancel.call(()),
                    _ => {}
                }
                let is_handled = SLIDER_KEYS.contains(&key.as_str());
                if is_handled {
                    prevent_default();
                }
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_3().pt_3())
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .container()
                            .relative()
                            .flex()
                            .h_6()
                            .cursor_ew_resize()
                            .items_center()
                            .rounded_full()
                            .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
                    )
                    .role(Role::Slider)
                    .tabindex(0)
                    .aria_label("Version history")
                    .aria_min_numeric_value(1f64)
                    .aria_max_numeric_value((count) as f64)
                    .aria_numeric_value((value_now) as f64)
                    .aria_value(label.clone())
                    .on_mounted(move |event: FocusHandle| on_slider_mounted.call(event))
                    .on_key_down(move_with_keys)
                    .child(area.layer(scrub))
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.1))
                                .h_1()
                                .w_full()
                                .rounded_full(),
                        ),
                    )
                    .children((0..count).map(|tick| {
                        div()
                            .id(tick)
                            .look(cn([
                                Look::new()
                                    .left(relative((share_of(tick, count) * 100.0) as f32 / 100.0)),
                                Look::new()
                                    .bg(theme().foreground.opacity(0.25))
                                    .absolute()
                                    .top_1_2()
                                    .mt(px(-3.0))
                                    .ml(px(-3.0))
                                    .size_1p5()
                                    .rounded_full(),
                            ]))
                            .data("aria-hidden", true)
                    }))
                    .child(
                        div()
                            .look(cn([
                                thumb_style,
                                Look::new()
                                    .keycap_3d()
                                    .absolute()
                                    .top_1_2()
                                    .left_0()
                                    .mt_neg_2()
                                    .ml_neg_2()
                                    .size_4()
                                    .rounded_full()
                                    .transition(Moves::MOVE, 150, Curve::OutStrong),
                            ]))
                            .data("aria-hidden", true),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(label),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| on_cancel.call(()))
                                    .child("Back to now")
                                    .child(Kbd::new().child("Esc")),
                            )
                            .child(
                                Button::new()
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| on_keep.call(()))
                                    .child("Keep this version"),
                            ),
                    ),
            )
    }
}

pub struct Textarea20 {
    key: Key,
}

component!(Textarea20);
ndekoui_gpui::default_new!(Textarea20);

#[allow(dead_code)]
impl Textarea20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Textarea20 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let text = use_signal(window, cx, final_text);
        let history = use_signal(window, cx, versions);
        let rewind_index = use_signal(window, cx, || None::<usize>);
        let announcement = use_signal(window, cx, String::new);
        let slider = use_signal(window, cx, || None::<FocusHandle>);
        let wants_slider_focus = use_signal(window, cx, || false);
        let held_undo = use_hook(window, cx, || CopyValue::new(HeldUndo::default()));
        let (pressed, press) = use_press::<Control>(window, cx);
        let frames = frames_of(&history.read(), &text.read());
        let count = frames.len();
        let is_rewinding = rewind_index().is_some();
        let shown_index = shown_index_of(rewind_index(), count);
        let shown_text = frames.get(shown_index).cloned().unwrap_or_default();
        let can_rewind = count > 1;
        let typed = text();
        use_cleanup_effect(window, cx, {
            let history = history.clone();
            let rewind_index = rewind_index.clone();
            let text = text.clone();
            move || {
                let current = text();
                let is_open = rewind_index().is_some();
                if is_open {
                    return;
                }
                let snapshot = {
                    let history = history.clone();
                    move || history.with_mut(|history| with_snapshot(history, &current))
                };
                let timeout = start_timeout(snapshot, SNAPSHOT_MS);
                on_cleanup(move || timeout.clear());
            }
        });
        use_effect(window, cx, {
            let slider = slider.clone();
            let wants_slider_focus = wants_slider_focus.clone();
            move || {
                let wants = wants_slider_focus();
                if !wants {
                    return;
                }
                wants_slider_focus.set(false);
                let Some(element) = slider.peek().clone() else {
                    return;
                };
                spawn(async move {
                    control::focus(&element);
                });
            }
        });
        let count_now = {
            let history = history.clone();
            let text = text.clone();
            move || frames_of(&history.peek(), &text.peek()).len()
        };
        let open_rewind = {
            let count_now = count_now.clone();
            let rewind_index = rewind_index.clone();
            move |index: isize| {
                let total = count_now();
                rewind_index.set(Some(clamped_index(index, total)));
            }
        };
        let keep_version = {
            let history = history.clone();
            let rewind_index = rewind_index.clone();
            let text = text.clone();
            move || {
                let Some(index) = *rewind_index.peek() else {
                    return;
                };
                let kept = frames_of(&history.peek(), &text.peek()).get(index).cloned();
                if let Some(kept) = kept {
                    text.set(kept);
                }
                rewind_index.set(None);
            }
        };
        let cancel_rewind = {
            let rewind_index = rewind_index.clone();
            move || rewind_index.set(None)
        };
        let open_from_button = {
            let announcement = announcement.clone();
            let cancel_rewind = cancel_rewind.clone();
            let count = count.clone();
            let is_rewinding = is_rewinding.clone();
            let open_rewind = open_rewind.clone();
            move |_| {
                if is_rewinding {
                    cancel_rewind();
                    return;
                }
                let total = count as isize;
                open_rewind(total - 2);
                wants_slider_focus.set(true);
                let opened = clamped_index(total - 2, count);
                announcement.set(version_label_of(opened, count));
            }
        };
        let hold_undo = {
            let can_rewind = can_rewind.clone();
            let cancel_rewind = cancel_rewind.clone();
            let count = count.clone();
            let held_undo = held_undo.clone();
            let is_rewinding = is_rewinding.clone();
            let rewind_index = rewind_index.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                let cancels = is_escape && is_rewinding;
                if cancels {
                    prevent_default();
                    cancel_rewind();
                    return;
                }
                if !is_undo_key(&event) {
                    return;
                }
                prevent_default();
                let is_blocked = event.keystroke.modifiers.shift || !can_rewind;
                if is_blocked {
                    return;
                }
                let held = *held_undo.peek();
                let total = count as isize;
                if !held.is_held {
                    held_undo.set(HeldUndo {
                        is_held: true,
                        repeats: 0,
                    });
                    open_rewind(total - 2);
                    return;
                }
                let repeats = held.repeats + 1;
                held_undo.set(HeldUndo {
                    is_held: true,
                    repeats,
                });
                let is_step_due = repeats.is_multiple_of(HELD_UNDO_REPEATS_PER_STEP);
                let Some(index) = rewind_index() else {
                    return;
                };
                if is_step_due {
                    open_rewind(index as isize - 1);
                }
            }
        };
        let release_undo = {
            let keep_version = keep_version.clone();
            move |event: KeyDownEvent| {
                let held = *held_undo.peek();
                if !held.is_held {
                    return;
                }
                let key = html::key_of(&event);
                let is_modifier = key == WebKey::Meta || key == WebKey::Control;
                let releases_undo = is_undo_key(&event) || is_modifier;
                if !releases_undo {
                    return;
                }
                held_undo.set(HeldUndo::default());
                keep_version();
            }
        };
        let start_writing = {
            let history = history.clone();
            let rewind_index = rewind_index.clone();
            let text = text.clone();
            move || {
                history.set(Vec::new());
                rewind_index.set(None);
                text.set(String::new());
            }
        };
        let start_over = {
            let rewind_index = rewind_index.clone();
            let text = text.clone();
            move || {
                history.set(versions());
                rewind_index.set(None);
                text.set(final_text());
            }
        };
        let set_back = {
            let rewind_index = rewind_index.clone();
            move |steps_back: isize| {
                let total = count_now();
                let index = clamped_index(total as isize - steps_back, total);
                rewind_index.set(Some(index));
            }
        };
        let lead = PRESS_LEAD_MS as f64;
        let first = TypingOptions {
            start_after: 500.0,
            character_ms: 34.0,
        };
        let later = TypingOptions {
            start_after: 200.0,
            character_ms: 30.0,
        };
        let second = format!(" {SECOND_SENTENCE}");
        let third = format!(" {THIRD_SENTENCE}");
        let mut steps = vec![AutoplayStep::new(2600.0, start_writing)];
        steps.extend(typing_steps(
            FIRST_SENTENCE,
            {
                let text = text.clone();
                move |typed| text.set(typed)
            },
            first,
        ));
        steps.push(AutoplayStep::new(1100.0, hold));
        steps.extend(typing_steps(
            &second,
            {
                let text = text.clone();
                move |typed| text.set(format!("{FIRST_SENTENCE}{typed}"))
            },
            later,
        ));
        steps.push(AutoplayStep::new(1100.0, hold));
        steps.push(AutoplayStep::new(200.0, {
            let text = text.clone();
            move || {
                text.set(SECOND_SENTENCE.to_string());
            }
        }));
        steps.push(AutoplayStep::new(1100.0, hold));
        steps.extend(typing_steps(
            &third,
            {
                let text = text.clone();
                move |typed| text.set(format!("{SECOND_SENTENCE}{typed}"))
            },
            later,
        ));
        steps.extend([
            AutoplayStep::new(1200.0, hold),
            AutoplayStep::new(400.0, move || press.call(Control::Rewind)),
            AutoplayStep::new(lead, {
                let set_back = set_back.clone();
                move || set_back(2)
            }),
            AutoplayStep::new(900.0, {
                let set_back = set_back.clone();
                move || set_back(3)
            }),
            AutoplayStep::new(900.0, move || set_back(4)),
            AutoplayStep::new(2600.0, cancel_rewind),
        ]);
        let options = AutoplayOptions::new()
            .loop_after(3000.0)
            .on_reset(start_over);
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let is_rewind_pressed = pressed() == Some(Control::Rewind);
        let rewind_look = cn([
            Look::new()
                .text_color(theme().muted_foreground)
                .mr_neg_2()
                .hover(|look| look.text_color(theme().foreground)),
            pressed_quiet_of(is_rewind_pressed),
        ]);
        let textarea_look = cn([
            Look::new().col_start(1).row_start(1),
            if_rewinding(is_rewinding, Look::new().opacity(0.0)),
        ]);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(15.0))
                    .w_full()
                    .max_w_96()
                    .flex_col()
                    .gap_2(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_2())
                    .child(Label::new().r#for(id.clone()).child("Standup notes"))
                    .child(
                        Button::new()
                            .look(rewind_look)
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .disabled(!can_rewind)
                            .aria_expanded(is_rewinding)
                            .on_click(open_from_button)
                            .child(HistoryIcon::new().look(Look::new().size_3p5()))
                            .child("Rewind"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid())
                    .child(
                        Textarea::new()
                            .look(textarea_look)
                            .id(id.clone())
                            .value(typed.clone())
                            .readonly(is_rewinding)
                            .on_value_change(move |next: String| text.set(next))
                            .on_key_down(hold_undo)
                            .on_key_up(release_undo)
                            .placeholder("Write a note"),
                    )
                    .when(is_rewinding, |parent| {
                        parent.child(
                            RewindView::new()
                                .shown_text(shown_text.clone())
                                .now_text(typed.clone()),
                        )
                    }),
            )
            .child(
                Fold::new().open(is_rewinding).child(
                    Scrubber::new()
                        .index(shown_index)
                        .count(count)
                        .on_slider_mounted(move |event: FocusHandle| slider.set(Some(event)))
                        .on_index_change(move |index: usize| rewind_index.set(Some(index)))
                        .on_keep(move |()| keep_version())
                        .on_cancel(move |()| cancel_rewind()),
                ),
            )
            .child(LiveRegion::new().message(announcement()))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
