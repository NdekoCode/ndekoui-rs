use dioxus::core::Task;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::motion::{Glide, SpringOptions, Transition};
use ndekoui_dioxus::time::{Frames, now_ms};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::live_region::LiveRegion;

use super::cover_card::CoverCard;
use super::cover_math::{CARD_STEP, held_position_of, nearest_index_of};
use super::data::{CARDS_ANCHOR, CARDS_SECTION, GROUP_CARDS, START_INDEX};
use super::money::CENTS_FORMAT;

const STAGE_STYLE: &str = "--card-w:min(66cqw, 19rem);height:calc(var(--card-w) / 1.586 + 1.5rem)";

const STAGE: &str = "relative w-full touch-pan-y [perspective:1200px]";

const DOT_BUTTON: &str = "focus-visible:ring-ring/25 flex size-6 items-center justify-center rounded-full outline-none focus-visible:ring-[3px]";

const DOT: &str = "size-2 rounded-full transition-colors duration-200";

const GLIDE: Transition = Transition::Spring(SpringOptions::physical(240.0, 30.0, 0.9));

const LAST_INDEX: usize = GROUP_CARDS.len() - 1;

const TOUR_INDEXES: [usize; 5] = [3, 4, 0, 1, START_INDEX];

const TOUR_STEP_MS: f64 = 2600.0;

const DRAG_THRESHOLD_PX: f64 = 4.0;

const FLING_MS: f64 = 220.0;

/// The info under the cards shows at most this many members.
const SHOWN_MEMBERS: usize = 4;

/// Where the scripts below take the id of the coverflow.
const ANCHOR_SLOT: &str = "__ANCHOR__";

/// Where the scripts below take the pointer's id.
const POINTER_SLOT: &str = "__POINTER__";

/// The width of the first card, which no transform changes.
const CARD_WIDTH: &str = r#"
const card = document.getElementById("__ANCHOR__")?.querySelector("ul")?.firstElementChild;
if (!(card instanceof HTMLElement)) {
  return 0;
}
return card.offsetWidth;
"#;

/// Keeps the pointer on the cards while it drags, as `setPointerCapture`
/// does in React.
const CAPTURE: &str = r#"
const stage = document.getElementById("__ANCHOR__")?.querySelector("ul");
try {
  stage?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

const RELEASE: &str = r#"
const stage = document.getElementById("__ANCHOR__")?.querySelector("ul");
if (stage?.hasPointerCapture(__POINTER__)) {
  stage.releasePointerCapture(__POINTER__);
}
"#;

/// A press on the cards, from the pointer going down to it coming up.
#[derive(Clone, Copy)]
struct Press {
    pointer_id: i32,
    start_x: f64,
    start_position: f64,
    /// How far the hand travels, in pixels, to move one card.
    step: f64,
    last_x: f64,
    last_time: f64,
    /// In pixels per millisecond, smoothed.
    velocity: f64,
}

/// The coverflow's position, in cards, as a motion value: set by the hand,
/// or moved by a glide on the page's frames until a newer glide or a press
/// stops it.
#[derive(Clone, Copy)]
struct CoverPosition {
    value: Signal<f64>,
    gliding: Signal<Option<Task>>,
}

impl CoverPosition {
    fn peek(&self) -> f64 {
        *self.value.peek()
    }

    fn set(&self, next: f64) {
        let mut value = self.value;
        value.set(next);
    }

    fn stop(&self) {
        let mut gliding = self.gliding;
        let running = gliding.take();
        let Some(running) = running else {
            return;
        };
        running.cancel();
    }

    /// Sends the cards to `target` on the glide, starting at `velocity`
    /// cards per second.
    fn glide_to(&self, target: f64, velocity: f64) {
        self.stop();
        let from = self.peek();
        let glide = Glide::new(&GLIDE, from, target, velocity);
        let task = spawn(glide_along(*self, glide));
        let mut gliding = self.gliding;
        gliding.set(Some(task));
    }
}

fn use_cover_position(start: f64) -> CoverPosition {
    let value = use_signal(|| start);
    let gliding = use_signal(|| None::<Task>);
    CoverPosition { value, gliding }
}

/// Moves the position along the glide, a frame at a time, until it is
/// over.
async fn glide_along(position: CoverPosition, glide: Glide) {
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let time = elapsed.max(0.0);
        let sample = glide.sample(time);
        position.set(sample.value);
        if sample.is_done {
            return;
        }
    }
}

fn dot_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground";
    }
    "bg-foreground/25"
}

fn dot_class_of(index: usize, active: usize) -> String {
    let is_active = index == active;
    cn(&[DOT, dot_tone_of(is_active)])
}

fn pressed_text_of(index: usize, active: usize) -> String {
    let is_active = index == active;
    is_active.to_string()
}

fn grabbing_class_of(is_dragging: bool) -> &'static str {
    if is_dragging {
        return "cursor-grabbing";
    }
    ""
}

/// Where the keys send the cards from `active`, for the keys that move
/// them.
fn key_target_of(key: &str, active: usize) -> Option<f64> {
    let index = active as f64;
    match key {
        "ArrowLeft" => Some(index - 1.0),
        "ArrowRight" => Some(index + 1.0),
        "Home" => Some(0.0),
        "End" => Some(LAST_INDEX as f64),
        _ => None,
    }
}

/// `template` with the coverflow's id and `pointer_id` in place.
fn script_for(template: &str, pointer_id: i32) -> String {
    let anchored = template.replace(ANCHOR_SLOT, CARDS_ANCHOR);
    let pointer = pointer_id.to_string();
    anchored.replace(POINTER_SLOT, &pointer)
}

fn capture_pointer(pointer_id: i32) {
    let script = script_for(CAPTURE, pointer_id);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&script);
}

fn release_pointer(pointer_id: i32) {
    let script = script_for(RELEASE, pointer_id);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&script);
}

/// Reads the first card's width from the page, for the next press.
async fn measure_card(card_width: CopyValue<f64>) {
    let script = CARD_WIDTH.replace(ANCHOR_SLOT, CARDS_ANCHOR);
    let measuring = document::eval(&script);
    let answer = measuring.join::<f64>().await;
    let Ok(width) = answer else {
        return;
    };
    let mut card_width = card_width;
    card_width.set(width);
}

/// The smoothed speed of the hand once it has moved `moved` pixels in
/// `elapsed` milliseconds.
fn smoothed_velocity_of(previous: f64, moved: f64, elapsed: f64) -> f64 {
    let speed = moved / elapsed;
    let kept = previous * 0.6;
    let added = speed * 0.4;
    kept + added
}

/// The demonstration visits the cards in turn, then comes back to the
/// first one shown.
fn tour_steps_of(show: Callback<usize>) -> Vec<AutoplayStep> {
    let mut steps = Vec::new();
    for index in TOUR_INDEXES {
        let step = AutoplayStep::new(TOUR_STEP_MS, move || show.call(index));
        steps.push(step);
    }
    steps
}

/// The groups' cards in a coverflow: drag them, use the arrow keys or pick
/// a dot, and the card in front names its group, its members and what it
/// spent this month. While it is on screen it tours the cards by itself.
#[component]
pub fn Coverflow() -> Element {
    let start = START_INDEX as f64;
    let position = use_cover_position(start);
    let value = position.value;
    let active = use_memo(move || {
        let current = value();
        nearest_index_of(current, LAST_INDEX)
    });
    let mut is_dragging = use_signal(|| false);
    let mut press = use_hook(|| CopyValue::new(None::<Press>));
    let mut has_moved = use_hook(|| CopyValue::new(false));
    let card_width = use_hook(|| CopyValue::new(0.0_f64));
    let should_reduce_motion = use_prefers_reduced_motion();
    let go_to = use_callback(move |(index, velocity): (f64, f64)| {
        let nearest = nearest_index_of(index, LAST_INDEX);
        let target = nearest as f64;
        position.stop();
        let reduces = *should_reduce_motion.peek();
        if reduces {
            position.set(target);
            return;
        }
        position.glide_to(target, velocity);
    });
    let show = use_callback(move |index: usize| {
        let target = index as f64;
        go_to.call((target, 0.0));
    });
    let options = AutoplayOptions::new().loop_after(TOUR_STEP_MS);
    let autoplay = use_autoplay(tour_steps_of(show), options);
    // Effects run after mount, and never on the server.
    use_effect(move || {
        spawn(measure_card(card_width));
    });
    // A press that ends a drag is no pick.
    let pick = use_callback(move |index: usize| {
        let was_dragged = *has_moved.peek();
        if was_dragged {
            has_moved.set(false);
            return;
        }
        show.call(index);
    });
    let start_press = move |event: PointerEvent| {
        let is_mouse = event.pointer_type() == "mouse";
        let button = event.trigger_button();
        let is_main_button = button == Some(MouseButton::Primary);
        let is_other_button = is_mouse && !is_main_button;
        if is_other_button {
            return;
        }
        let width = *card_width.peek();
        let has_card = width > 0.0;
        if !has_card {
            return;
        }
        // Read again for the next press, in case the page was resized.
        spawn(measure_card(card_width));
        position.stop();
        has_moved.set(false);
        let client_x = event.client_coordinates().x;
        let step = width * CARD_STEP;
        let started = Press {
            pointer_id: event.pointer_id(),
            start_x: client_x,
            start_position: position.peek(),
            step,
            last_x: client_x,
            last_time: now_ms(),
            velocity: 0.0,
        };
        press.set(Some(started));
    };
    let move_press = move |event: PointerEvent| {
        let pressed = *press.peek();
        let Some(mut current) = pressed else {
            return;
        };
        let client_x = event.client_coordinates().x;
        let travel = client_x - current.start_x;
        let has_started = *has_moved.peek();
        let is_past_threshold = travel.abs() > DRAG_THRESHOLD_PX;
        let is_resting = !has_started && !is_past_threshold;
        if is_resting {
            return;
        }
        if !has_started {
            has_moved.set(true);
            is_dragging.set(true);
            capture_pointer(current.pointer_id);
        }
        let time = now_ms();
        let elapsed = time - current.last_time;
        if elapsed > 0.0 {
            let moved = client_x - current.last_x;
            current.velocity = smoothed_velocity_of(current.velocity, moved, elapsed);
        }
        current.last_x = client_x;
        current.last_time = time;
        press.set(Some(current));
        let cards_moved = travel / current.step;
        let raw = current.start_position - cards_moved;
        let held = held_position_of(raw, LAST_INDEX);
        position.set(held);
    };
    let end_press = move |event: PointerEvent| {
        let ended = *press.peek();
        press.set(None);
        let Some(current) = ended else {
            return;
        };
        is_dragging.set(false);
        let was_dragged = *has_moved.peek();
        if !was_dragged {
            return;
        }
        release_pointer(event.pointer_id());
        let carried = current.velocity * FLING_MS;
        let flung = carried / current.step;
        let target = position.peek() - flung;
        let per_second = -current.velocity * 1000.0;
        let positions_per_second = per_second / current.step;
        go_to.call((target, positions_per_second));
    };
    let move_with_keys = move |event: KeyboardEvent| {
        let pressed = event.key();
        let key = pressed.to_string();
        let current = *active.peek();
        let Some(target) = key_target_of(&key, current) else {
            return;
        };
        event.prevent_default();
        go_to.call((target, 0.0));
    };

    let active_index = active();
    let card = &GROUP_CARDS[active_index];
    let count = card.members.len();
    let member_count = count_of(count, "member", None);
    let line = format!("{}, {member_count}", card.name);
    let spoken = spoken_unless(autoplay.is_autoplaying(), &line);
    let message = spoken.to_string();
    let cents = f64::from(card.spent_cents);
    let spent = cents / 100.0;
    let shown_members = card.members.iter().take(SHOWN_MEMBERS);
    let grabbing = grabbing_class_of(is_dragging());
    let stage_class = cn(&[STAGE, grabbing]);
    rsx! {
        div {
            id: CARDS_ANCHOR,
            class: "flex flex-col items-center gap-6",
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            div {
                role: "group",
                "aria-roledescription": "carousel",
                aria_label: "Group cards",
                tabindex: "0",
                onkeydown: move_with_keys,
                class: "focus-visible:ring-ring/25 @container w-full overflow-x-clip rounded-2xl outline-none focus-visible:ring-[3px]",
                ul {
                    style: STAGE_STYLE,
                    onpointerdown: start_press,
                    onpointermove: move_press,
                    onpointerup: end_press,
                    onpointercancel: end_press,
                    class: stage_class,
                    for (index, group_card) in GROUP_CARDS.iter().enumerate() {
                        CoverCard {
                            key: "{group_card.id}",
                            index,
                            position: value,
                            is_active: index == active_index,
                            on_pick: pick,
                        }
                    }
                }
            }
            div { class: "flex flex-col items-center gap-3 text-center",
                div { class: "flex items-center gap-2",
                    div { class: "flex -space-x-1.5",
                        for member in shown_members {
                            Avatar {
                                key: "{member}",
                                seed: *member,
                                role: "img",
                                aria_label: *member,
                                class: "ring-background size-6 ring-2",
                            }
                        }
                    }
                    p { class: "text-sm font-medium", "{card.name}" }
                    p { class: "text-muted-foreground text-xs", "{member_count}" }
                }
                p { class: "text-muted-foreground text-xs tabular-nums",
                    MotionNumber { value: spent, prefix: "$", format: CENTS_FORMAT }
                    " spent this month"
                }
                div {
                    role: "group",
                    aria_label: "Choose a card",
                    class: "flex gap-1",
                    for (index, group_card) in GROUP_CARDS.iter().enumerate() {
                        button {
                            key: "{group_card.id}",
                            r#type: "button",
                            aria_label: "Show {group_card.name}",
                            aria_pressed: pressed_text_of(index, active_index),
                            onclick: move |_| show.call(index),
                            class: DOT_BUTTON,
                            span { class: dot_class_of(index, active_index) }
                        }
                    }
                }
                p { class: "text-muted-foreground text-xs", "{CARDS_SECTION.note}" }
                p { class: "text-muted-foreground text-xs", "{CARDS_SECTION.hint}" }
            }
            LiveRegion { message }
        }
    }
}
