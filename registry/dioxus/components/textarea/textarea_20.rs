use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::HistoryIcon;
use ndekoui_dioxus::{cn, use_id};

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, pressed_quiet_of, use_press};
use crate::components::lib::recipes::CONTROL_RECIPE;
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

const VIEW: &str = "whitespace-pre-wrap wrap-break-word field-sizing-content max-h-[12lh] min-h-16 overflow-hidden px-2.5 py-2 leading-normal";

const RETURNING_WORD: &str = "text-primary-ink transition-[color,opacity] duration-200 ease-(--ease-out-strong) starting:opacity-0";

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

/// Keeps the pointer on the slider marked `__MARK__` while it drags, as
/// `setPointerCapture` does in React, and gives back where the slider
/// stands across the page. The script runs in the page, since Dioxus
/// desktop and mobile run Rust outside the webview.
const CAPTURE_POINTER: &str = r#"
const slider = document.querySelector(`[data-ndekoui-scrubber="__MARK__"]`);
if (!slider) {
  return [];
}
try {
  slider.setPointerCapture(__POINTER__);
} catch {}
const box = slider.getBoundingClientRect();
return [box.left, box.width];
"#;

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

/// A word or a run of spaces of the version shown, and whether the text
/// of now has lost it.
struct Token {
    text: String,
    is_returning: bool,
}

/// Whether a person holds the undo keys, and how many repeats they sent.
#[derive(Clone, Copy, Default)]
struct HeldUndo {
    is_held: bool,
    repeats: u32,
}

/// The controls the demonstration presses.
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

/// The text cut into words and the runs of spaces between them, as
/// `text.split(/(\s+)/)` cuts it.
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

/// `Math.round` of a share that is never negative.
fn rounded(value: f64) -> f64 {
    let lifted = value + 0.5;
    lifted.floor()
}

/// The version under the pointer at `x`, on a slider `width` wide whose
/// left edge stands at `left`.
fn index_at(x: f64, left: f64, width: f64, count: usize) -> usize {
    let share = (x - left) / width;
    let bounded_share = share.clamp(0.0, 1.0);
    let last_index = count.saturating_sub(1) as f64;
    rounded(bounded_share * last_index) as usize
}

fn is_undo_key(event: &KeyboardEvent) -> bool {
    let modifiers = event.modifiers();
    let has_modifier = modifiers.meta() || modifiers.ctrl();
    let key = event.key().to_string().to_lowercase();
    let is_z = key == "z";
    has_modifier && is_z
}

fn shown_index_of(rewind_index: Option<usize>, count: usize) -> usize {
    let last_index = count.saturating_sub(1);
    rewind_index.unwrap_or(last_index)
}

fn if_rewinding(is_rewinding: bool, class: &'static str) -> &'static str {
    if is_rewinding {
        return class;
    }
    ""
}

/// The version shown over the field, its words that the text of now has
/// lost tinted as they come back.
#[component]
fn RewindView(shown_text: String, now_text: String) -> Element {
    let tokens = tokens_of(&shown_text, &now_text);
    let class = cn(&[
        CONTROL_RECIPE,
        VIEW,
        "border-foreground/30 ring-ring/25 col-start-1 row-start-1 ring-[3px]",
    ]);
    rsx! {
        div { "aria-hidden": "true", class,
            for (index, token) in tokens.into_iter().enumerate() {
                span {
                    key: "{index}-{token.text}",
                    class: token.is_returning.then_some(RETURNING_WORD),
                    "{token.text}"
                }
            }
        }
    }
}

/// The slider through the versions, with the way back to now and the way
/// to keep the version shown.
#[component]
fn Scrubber(
    index: usize,
    count: usize,
    on_slider_mounted: EventHandler<MountedEvent>,
    on_index_change: EventHandler<usize>,
    on_keep: EventHandler<()>,
    on_cancel: EventHandler<()>,
) -> Element {
    let id = use_id();
    let mark = use_signal(|| id);
    let mut is_mounted = use_signal(|| false);
    let mut is_dragging = use_hook(|| CopyValue::new(false));
    let mut track = use_hook(|| CopyValue::new(None::<(f64, f64)>));
    // A press let go before the slider's place is known keeps the version
    // once it is.
    let mut keeps_once_placed = use_hook(|| CopyValue::new(false));
    let share = share_of(index, count);
    let offset = share * 100.0;
    let thumb_style = format!("translate:{offset}cqw 0");
    let label = version_label_of(index, count);
    let value_now = index + 1;
    let slider_mark = mark();
    let shown_mark = is_mounted().then_some(slider_mark.clone());
    let start_drag = move |event: PointerEvent| {
        is_dragging.set(true);
        track.set(None);
        keeps_once_placed.set(false);
        let pointer = event.pointer_id().to_string();
        let x = event.client_coordinates().x;
        let script = CAPTURE_POINTER.replace("__MARK__", &slider_mark);
        let script = script.replace("__POINTER__", &pointer);
        spawn(async move {
            let answer = document::eval(&script).join::<Vec<f64>>().await;
            let Ok(found) = answer else {
                return;
            };
            let [left, width] = found.as_slice() else {
                return;
            };
            track.set(Some((*left, *width)));
            let is_still_dragging = *is_dragging.peek();
            let keeps = *keeps_once_placed.peek();
            let is_live = is_still_dragging || keeps;
            if !is_live {
                return;
            }
            on_index_change.call(index_at(x, *left, *width, count));
            if keeps {
                keeps_once_placed.set(false);
                on_keep.call(());
            }
        });
    };
    let drag = move |event: PointerEvent| {
        let dragging = *is_dragging.peek();
        if !dragging {
            return;
        }
        let Some((left, width)) = *track.peek() else {
            return;
        };
        let x = event.client_coordinates().x;
        on_index_change.call(index_at(x, left, width, count));
    };
    let end_drag = move |_: PointerEvent| {
        let dragging = *is_dragging.peek();
        if !dragging {
            return;
        }
        is_dragging.set(false);
        let is_placed = track.peek().is_some();
        if !is_placed {
            keeps_once_placed.set(true);
            return;
        }
        on_keep.call(());
    };
    let move_with_keys = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let current = index as isize;
        let last_index = count.saturating_sub(1);
        match key.as_str() {
            "ArrowLeft" | "ArrowDown" => on_index_change.call(clamped_index(current - 1, count)),
            "ArrowRight" | "ArrowUp" => on_index_change.call(clamped_index(current + 1, count)),
            "Home" => on_index_change.call(0),
            "End" => on_index_change.call(last_index),
            "Enter" => on_keep.call(()),
            "Escape" => on_cancel.call(()),
            _ => {}
        }
        let is_handled = SLIDER_KEYS.contains(&key.as_str());
        if is_handled {
            event.prevent_default();
        }
    };
    rsx! {
        div { class: "flex flex-col gap-3 pt-3",
            div {
                role: "slider",
                tabindex: "0",
                "aria-label": "Version history",
                "aria-valuemin": "1",
                "aria-valuemax": "{count}",
                "aria-valuenow": "{value_now}",
                "aria-valuetext": label.clone(),
                "data-ndekoui-scrubber": shown_mark,
                onmounted: move |event: MountedEvent| {
                    is_mounted.set(true);
                    on_slider_mounted.call(event);
                },
                onpointerdown: start_drag,
                onpointermove: drag,
                onpointerup: end_drag,
                onpointercancel: move |_| on_cancel.call(()),
                onkeydown: move_with_keys,
                class: "focus-visible:ring-ring/25 @container relative flex h-6 cursor-ew-resize touch-none items-center rounded-full outline-none focus-visible:ring-[3px]",
                span { class: "bg-foreground/10 h-1 w-full rounded-full" }
                for tick in 0..count {
                    span {
                        key: "{tick}",
                        "aria-hidden": "true",
                        style: format!("left:{}%", share_of(tick, count) * 100.0),
                        class: "bg-foreground/25 absolute top-1/2 -mt-[3px] -ml-[3px] size-1.5 rounded-full",
                    }
                }
                span {
                    "aria-hidden": "true",
                    style: thumb_style,
                    class: "keycap-3d absolute top-1/2 left-0 -mt-2 -ml-2 size-4 rounded-full transition-[translate] duration-150 ease-(--ease-out-strong)",
                }
            }
            div { class: "flex flex-wrap items-center justify-between gap-2",
                span { class: "text-muted-foreground text-xs tabular-nums", "{label}" }
                div { class: "flex items-center gap-1.5",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_cancel.call(()),
                        "Back to now"
                        Kbd { "Esc" }
                    }
                    Button {
                        size: ButtonSize::Sm,
                        onclick: move |_| on_keep.call(()),
                        "Keep this version"
                    }
                }
            }
        }
    }
}

/// A note field that keeps its versions as it is written, and a rewind
/// that scrubs back through them, held undo included, to keep one.
#[component]
pub fn Textarea20() -> Element {
    let id = use_id();
    let mut text = use_signal(final_text);
    let mut history = use_signal(versions);
    let mut rewind_index = use_signal(|| None::<usize>);
    let mut announcement = use_signal(String::new);
    let mut slider = use_signal(|| None::<Rc<MountedData>>);
    let mut wants_slider_focus = use_signal(|| false);
    let mut held_undo = use_hook(|| CopyValue::new(HeldUndo::default()));
    let (pressed, press) = use_press::<Control>();
    let frames = frames_of(&history.read(), &text.read());
    let count = frames.len();
    let is_rewinding = rewind_index().is_some();
    let shown_index = shown_index_of(rewind_index(), count);
    let shown_text = frames.get(shown_index).cloned().unwrap_or_default();
    let can_rewind = count > 1;
    let typed = text();
    // Effects run after mount, and never on the server.
    use_cleanup_effect(move || {
        let current = text();
        let is_open = rewind_index().is_some();
        if is_open {
            return;
        }
        let snapshot = move || history.with_mut(|history| with_snapshot(history, &current));
        let timeout = start_timeout(snapshot, SNAPSHOT_MS);
        on_cleanup(move || timeout.clear());
    });
    // The fold stops being inert once the page has the open state.
    use_effect(move || {
        let wants = wants_slider_focus();
        if !wants {
            return;
        }
        wants_slider_focus.set(false);
        let Some(element) = slider.peek().clone() else {
            return;
        };
        spawn(async move {
            let _ = element.set_focus(true).await;
        });
    });
    let count_now = move || frames_of(&history.peek(), &text.peek()).len();
    let mut open_rewind = move |index: isize| {
        let total = count_now();
        rewind_index.set(Some(clamped_index(index, total)));
    };
    let mut keep_version = move || {
        let Some(index) = *rewind_index.peek() else {
            return;
        };
        let kept = frames_of(&history.peek(), &text.peek()).get(index).cloned();
        if let Some(kept) = kept {
            text.set(kept);
        }
        rewind_index.set(None);
    };
    let mut cancel_rewind = move || rewind_index.set(None);
    let open_from_button = move |_| {
        if is_rewinding {
            cancel_rewind();
            return;
        }
        let total = count as isize;
        open_rewind(total - 2);
        wants_slider_focus.set(true);
        let opened = clamped_index(total - 2, count);
        announcement.set(version_label_of(opened, count));
    };
    let hold_undo = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        let cancels = is_escape && is_rewinding;
        if cancels {
            event.prevent_default();
            cancel_rewind();
            return;
        }
        if !is_undo_key(&event) {
            return;
        }
        event.prevent_default();
        let is_blocked = event.modifiers().shift() || !can_rewind;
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
    };
    let release_undo = move |event: KeyboardEvent| {
        let held = *held_undo.peek();
        if !held.is_held {
            return;
        }
        let key = event.key();
        let is_modifier = key == Key::Meta || key == Key::Control;
        let releases_undo = is_undo_key(&event) || is_modifier;
        if !releases_undo {
            return;
        }
        held_undo.set(HeldUndo::default());
        keep_version();
    };
    let start_writing = move || {
        history.set(Vec::new());
        rewind_index.set(None);
        text.set(String::new());
    };
    let start_over = move || {
        history.set(versions());
        rewind_index.set(None);
        text.set(final_text());
    };
    let mut set_back = move |steps_back: isize| {
        let total = count_now();
        let index = clamped_index(total as isize - steps_back, total);
        rewind_index.set(Some(index));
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
        move |typed| text.set(typed),
        first,
    ));
    steps.push(AutoplayStep::new(1100.0, hold));
    steps.extend(typing_steps(
        &second,
        move |typed| text.set(format!("{FIRST_SENTENCE}{typed}")),
        later,
    ));
    steps.push(AutoplayStep::new(1100.0, hold));
    steps.push(AutoplayStep::new(200.0, move || {
        text.set(SECOND_SENTENCE.to_string());
    }));
    steps.push(AutoplayStep::new(1100.0, hold));
    steps.extend(typing_steps(
        &third,
        move |typed| text.set(format!("{SECOND_SENTENCE}{typed}")),
        later,
    ));
    steps.extend([
        AutoplayStep::new(1200.0, hold),
        AutoplayStep::new(400.0, move || press.call(Control::Rewind)),
        AutoplayStep::new(lead, move || set_back(2)),
        AutoplayStep::new(900.0, move || set_back(3)),
        AutoplayStep::new(900.0, move || set_back(4)),
        AutoplayStep::new(2600.0, cancel_rewind),
    ]);
    let options = AutoplayOptions::new()
        .loop_after(3000.0)
        .on_reset(start_over);
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    let is_rewind_pressed = pressed() == Some(Control::Rewind);
    let rewind_class = cn(&[
        "text-muted-foreground hover:text-foreground -me-2",
        pressed_quiet_of(is_rewind_pressed),
    ]);
    let textarea_class = cn(&[
        "col-start-1 row-start-1",
        if_rewinding(is_rewinding, "opacity-0"),
    ]);
    rsx! {
        div {
            class: "flex min-h-[15rem] w-full max-w-sm flex-col gap-2",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            div { class: "flex items-center justify-between gap-2",
                Label { r#for: id.clone(), "Standup notes" }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    disabled: !can_rewind,
                    "aria-expanded": "{is_rewinding}",
                    onclick: open_from_button,
                    class: rewind_class,
                    HistoryIcon { class: "size-3.5" }
                    "Rewind"
                }
            }
            div { class: "grid",
                Textarea {
                    id: id.clone(),
                    value: typed.clone(),
                    readonly: is_rewinding,
                    on_value_change: move |next: String| text.set(next),
                    onkeydown: hold_undo,
                    onkeyup: release_undo,
                    placeholder: "Write a note",
                    class: textarea_class,
                }
                if is_rewinding {
                    RewindView {
                        shown_text: shown_text.clone(),
                        now_text: typed.clone(),
                    }
                }
            }
            Fold { open: is_rewinding,
                Scrubber {
                    index: shown_index,
                    count,
                    on_slider_mounted: move |event: MountedEvent| slider.set(Some(event.data())),
                    on_index_change: move |index: usize| rewind_index.set(Some(index)),
                    on_keep: move |()| keep_version(),
                    on_cancel: move |()| cancel_rewind(),
                }
            }
            LiveRegion { message: announcement() }
        }
    }
}
