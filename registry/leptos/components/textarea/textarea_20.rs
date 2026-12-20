use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::HistoryIcon;
use ndekoui_leptos::{cn, use_id};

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

fn index_at_pointer(event: &ev::PointerEvent, count: usize) -> usize {
    let Some(target) = event.current_target() else {
        return 0;
    };
    let Ok(element) = target.dyn_into::<Element>() else {
        return 0;
    };
    let box_ = element.get_bounding_client_rect();
    let x = f64::from(event.client_x());
    let share = (x - box_.left()) / box_.width();
    let bounded_share = share.clamp(0.0, 1.0);
    let last_index = count.saturating_sub(1) as f64;
    rounded(bounded_share * last_index) as usize
}

fn is_undo_key(event: &ev::KeyboardEvent) -> bool {
    let has_modifier = event.meta_key() || event.ctrl_key();
    let key = event.key().to_lowercase();
    let is_z = key == "z";
    has_modifier && is_z
}

fn shown_index_of(rewind_index: Option<usize>, count: usize) -> usize {
    let last_index = count.saturating_sub(1);
    rewind_index.unwrap_or(last_index)
}

fn textarea_class_of(is_rewinding: bool) -> String {
    let hidden = if_rewinding(is_rewinding, "opacity-0");
    cn(&["col-start-1 row-start-1", hidden])
}

fn if_rewinding(is_rewinding: bool, class: &'static str) -> &'static str {
    if is_rewinding {
        return class;
    }
    ""
}

/// Text that is empty renders nothing, as React writes no text node.
fn text_or_none(text: String) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    Some(text)
}

fn token_view(token: Token) -> impl IntoView {
    let class = token.is_returning.then_some(RETURNING_WORD);
    let text = text_or_none(token.text);
    view! { <span class=class>{text}</span> }
}

/// The version shown over the field, its words that the text of now has
/// lost tinted as they come back.
#[component]
fn RewindView(shown_text: Signal<String>, now_text: Signal<String>) -> impl IntoView {
    // Keyed as React keys them, so a word that comes back is a new
    // element and plays its starting style.
    let tokens = move || {
        let shown = shown_text.get();
        let now = now_text.get();
        tokens_of(&shown, &now)
            .into_iter()
            .enumerate()
            .collect::<Vec<_>>()
    };
    let class = cn(&[
        CONTROL_RECIPE,
        VIEW,
        "border-foreground/30 ring-ring/25 col-start-1 row-start-1 ring-[3px]",
    ]);
    view! {
        <div aria-hidden="true" class=class>
            <For
                each=tokens
                key=|(index, token)| (*index, token.text.clone(), token.is_returning)
                let:entry
            >
                {token_view(entry.1)}
            </For>
        </div>
    }
}

/// The slider through the versions, with the way back to now and the way
/// to keep the version shown.
#[component]
fn Scrubber(
    index: Signal<usize>,
    count: Signal<usize>,
    slider_ref: NodeRef<Div>,
    on_index_change: Callback<usize>,
    on_keep: Callback<()>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let is_dragging = StoredValue::new(false);
    let label = Signal::derive(move || version_label_of(index.get(), count.get()));
    let thumb_style = move || {
        let share = share_of(index.get(), count.get());
        let offset = share * 100.0;
        format!("translate:{offset}cqw 0")
    };
    let start_drag = move |event: ev::PointerEvent| {
        is_dragging.set_value(true);
        let target = event.current_target();
        let element = target.and_then(|target| target.dyn_into::<Element>().ok());
        if let Some(element) = element {
            let _ = element.set_pointer_capture(event.pointer_id());
        }
        let next = index_at_pointer(&event, count.get_untracked());
        on_index_change.run(next);
    };
    let drag = move |event: ev::PointerEvent| {
        if !is_dragging.get_value() {
            return;
        }
        let next = index_at_pointer(&event, count.get_untracked());
        on_index_change.run(next);
    };
    let end_drag = move |_: ev::PointerEvent| {
        if !is_dragging.get_value() {
            return;
        }
        is_dragging.set_value(false);
        on_keep.run(());
    };
    let move_with_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let current = index.get_untracked() as isize;
        let total = count.get_untracked();
        let last_index = total.saturating_sub(1);
        match key.as_str() {
            "ArrowLeft" | "ArrowDown" => on_index_change.run(clamped_index(current - 1, total)),
            "ArrowRight" | "ArrowUp" => on_index_change.run(clamped_index(current + 1, total)),
            "Home" => on_index_change.run(0),
            "End" => on_index_change.run(last_index),
            "Enter" => on_keep.run(()),
            "Escape" => on_cancel.run(()),
            _ => {}
        }
        let is_handled = SLIDER_KEYS.contains(&key.as_str());
        if is_handled {
            event.prevent_default();
        }
    };
    let ticks = move || {
        let total = count.get();
        (0..total)
            .map(|tick| {
                let left = share_of(tick, total) * 100.0;
                let style = format!("left:{left}%");
                view! {
                    <span
                        aria-hidden="true"
                        style=style
                        class="bg-foreground/25 absolute top-1/2 -mt-[3px] -ml-[3px] size-1.5 rounded-full"
                    />
                }
            })
            .collect_view()
    };
    view! {
        <div class="flex flex-col gap-3 pt-3">
            <div
                node_ref=slider_ref
                role="slider"
                tabindex="0"
                aria-label="Version history"
                aria-valuemin="1"
                aria-valuemax=move || count.get().to_string()
                aria-valuenow=move || (index.get() + 1).to_string()
                aria-valuetext=move || label.get()
                on:pointerdown=start_drag
                on:pointermove=drag
                on:pointerup=end_drag
                on:pointercancel=move |_| on_cancel.run(())
                on:keydown=move_with_keys
                class="focus-visible:ring-ring/25 @container relative flex h-6 cursor-ew-resize touch-none items-center rounded-full outline-none focus-visible:ring-[3px]"
            >
                <span class="bg-foreground/10 h-1 w-full rounded-full" />
                {ticks}
                <span
                    aria-hidden="true"
                    style=thumb_style
                    class="keycap-3d absolute top-1/2 left-0 -mt-2 -ml-2 size-4 rounded-full transition-[translate] duration-150 ease-(--ease-out-strong)"
                />
            </div>
            <div class="flex flex-wrap items-center justify-between gap-2">
                <span class="text-muted-foreground text-xs tabular-nums">{move || label.get()}</span>
                <div class="flex items-center gap-1.5">
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=move |_: ev::MouseEvent| on_cancel.run(())
                    >
                        "Back to now"
                        <Kbd>"Esc"</Kbd>
                    </Button>
                    <Button size=ButtonSize::Sm on_click=move |_: ev::MouseEvent| on_keep.run(())>
                        "Keep this version"
                    </Button>
                </div>
            </div>
        </div>
    }
}

/// A note field that keeps its versions as it is written, and a rewind
/// that scrubs back through them, held undo included, to keep one.
#[component]
pub fn Textarea20() -> impl IntoView {
    let id = use_id();
    let text = RwSignal::new(final_text());
    let history = RwSignal::new(versions());
    let rewind_index = RwSignal::new(None::<usize>);
    let announcement = RwSignal::new(String::new());
    let slider_ref = NodeRef::<Div>::new();
    let held_undo = StoredValue::new(HeldUndo::default());
    let (pressed, press) = use_press::<Control>();
    let frames =
        Memo::new(move |_| history.with(|history| text.with(|text| frames_of(history, text))));
    let count = Signal::derive(move || frames.with(Vec::len));
    let is_rewinding = Memo::new(move |_| rewind_index.get().is_some());
    let shown_index = Signal::derive(move || shown_index_of(rewind_index.get(), count.get()));
    let shown_text = Signal::derive(move || {
        let index = shown_index.get();
        frames.with(|frames| frames.get(index).cloned().unwrap_or_default())
    });
    let now_text = Signal::derive(move || text.get());
    let can_rewind = Signal::derive(move || count.get() > 1);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let current = text.get();
        if is_rewinding.get() {
            return;
        }
        let snapshot = move || history.update(|history| with_snapshot(history, &current));
        let timeout = start_timeout(snapshot, SNAPSHOT_MS);
        on_cleanup(move || timeout.clear());
    });
    let open_rewind = move |index: isize| {
        let total = count.get_untracked();
        rewind_index.set(Some(clamped_index(index, total)));
    };
    let keep_version = move || {
        let Some(index) = rewind_index.get_untracked() else {
            return;
        };
        let kept = frames.with_untracked(|frames| frames.get(index).cloned());
        if let Some(kept) = kept {
            text.set(kept);
        }
        rewind_index.set(None);
    };
    let cancel_rewind = move || rewind_index.set(None);
    let open_from_button = move |_: ev::MouseEvent| {
        if is_rewinding.get_untracked() {
            cancel_rewind();
            return;
        }
        let total = count.get_untracked() as isize;
        open_rewind(total - 2);
        // The fold stops being inert once the page has the open state.
        request_animation_frame(move || {
            if let Some(slider) = slider_ref.get_untracked() {
                let _ = slider.focus();
            }
        });
        let opened = clamped_index(total - 2, count.get_untracked());
        announcement.set(version_label_of(opened, count.get_untracked()));
    };
    let change_text = Callback::new(move |next: String| text.set(next));
    let hold_undo = move |event: ev::KeyboardEvent| {
        let is_escape = event.key() == "Escape";
        let cancels = is_escape && is_rewinding.get_untracked();
        if cancels {
            event.prevent_default();
            cancel_rewind();
            return;
        }
        if !is_undo_key(&event) {
            return;
        }
        event.prevent_default();
        let is_blocked = event.shift_key() || !can_rewind.get_untracked();
        if is_blocked {
            return;
        }
        let held = held_undo.get_value();
        let total = count.get_untracked() as isize;
        if !held.is_held {
            held_undo.set_value(HeldUndo {
                is_held: true,
                repeats: 0,
            });
            open_rewind(total - 2);
            return;
        }
        let repeats = held.repeats + 1;
        held_undo.set_value(HeldUndo {
            is_held: true,
            repeats,
        });
        let is_step_due = repeats.is_multiple_of(HELD_UNDO_REPEATS_PER_STEP);
        let Some(index) = rewind_index.get_untracked() else {
            return;
        };
        if is_step_due {
            open_rewind(index as isize - 1);
        }
    };
    let release_undo = move |event: ev::KeyboardEvent| {
        let held = held_undo.get_value();
        if !held.is_held {
            return;
        }
        let key = event.key();
        let is_modifier = key == "Meta" || key == "Control";
        let releases_undo = is_undo_key(&event) || is_modifier;
        if !releases_undo {
            return;
        }
        held_undo.set_value(HeldUndo::default());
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
    let set_back = move |steps_back: isize| {
        let total = count.get_untracked() as isize;
        let index = clamped_index(total - steps_back, count.get_untracked());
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
    let write_second = move |typed: String| text.set(format!("{FIRST_SENTENCE}{typed}"));
    let write_third = move |typed: String| text.set(format!("{SECOND_SENTENCE}{typed}"));
    let mut steps = vec![AutoplayStep::new(2600.0, start_writing)];
    steps.extend(typing_steps(FIRST_SENTENCE, change_text, first));
    steps.push(AutoplayStep::new(1100.0, hold));
    let second = format!(" {SECOND_SENTENCE}");
    steps.extend(typing_steps(&second, Callback::new(write_second), later));
    steps.push(AutoplayStep::new(1100.0, hold));
    steps.push(AutoplayStep::new(200.0, move || {
        text.set(SECOND_SENTENCE.to_string());
    }));
    steps.push(AutoplayStep::new(1100.0, hold));
    let third = format!(" {THIRD_SENTENCE}");
    steps.extend(typing_steps(&third, Callback::new(write_third), later));
    steps.extend([
        AutoplayStep::new(1200.0, hold),
        AutoplayStep::new(400.0, move || press.run(Control::Rewind)),
        AutoplayStep::new(lead, move || set_back(2)),
        AutoplayStep::new(900.0, move || set_back(3)),
        AutoplayStep::new(900.0, move || set_back(4)),
        AutoplayStep::new(2600.0, cancel_rewind),
    ]);
    let options = AutoplayOptions::new()
        .loop_after(3000.0)
        .on_reset(start_over);
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    let rewind_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(Control::Rewind);
        cn(&[
            "text-muted-foreground hover:text-foreground -me-2",
            pressed_quiet_of(is_pressed),
        ])
    });
    let is_rewind_disabled = Signal::derive(move || !can_rewind.get());
    let is_expanded = move || is_rewinding.get().to_string();
    let textarea_class = Signal::derive(move || textarea_class_of(is_rewinding.get()));
    let value = Signal::derive(move || text.get());
    let message = Signal::derive(move || announcement.get());
    let is_open = Signal::derive(move || is_rewinding.get());
    let pick_index = Callback::new(move |index: usize| rewind_index.set(Some(index)));
    let keep = Callback::new(move |()| keep_version());
    let cancel = Callback::new(move |()| cancel_rewind());
    view! {
        <div node_ref=autoplay.node_ref class="flex min-h-[15rem] w-full max-w-sm flex-col gap-2">
            <div class="flex items-center justify-between gap-2">
                <Label attr:r#for=id.clone()>"Standup notes"</Label>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    disabled=is_rewind_disabled
                    attr:aria-expanded=is_expanded
                    on_click=open_from_button
                    class=rewind_class
                >
                    <HistoryIcon class="size-3.5" />
                    "Rewind"
                </Button>
            </div>
            <div class="grid">
                <Textarea
                    attr:id=id
                    value=value
                    attr:readonly=move || is_rewinding.get()
                    on_value_change=change_text
                    on:keydown=hold_undo
                    on:keyup=release_undo
                    attr:placeholder="Write a note"
                    class=textarea_class
                />
                <Show when=move || is_rewinding.get()>
                    <RewindView shown_text=shown_text now_text=now_text />
                </Show>
            </div>
            <Fold open=is_open>
                <Scrubber
                    index=shown_index
                    count=count
                    slider_ref=slider_ref
                    on_index_change=pick_index
                    on_keep=keep
                    on_cancel=cancel
                />
            </Fold>
            <LiveRegion message=message />
        </div>
    }
}
