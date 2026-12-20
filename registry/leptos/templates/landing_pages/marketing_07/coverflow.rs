use leptos::ev::{KeyboardEvent, PointerEvent};
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::motion::{Glide, SpringOptions, Transition};
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::live_region::LiveRegion;

use super::cover_card::CoverCard;
use super::cover_math::{CARD_STEP, held_position_of, nearest_index_of};
use super::data::{CARDS_ANCHOR, CARDS_SECTION, GROUP_CARDS, GroupCard, START_INDEX};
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
/// or moved frame by frame by a glide until a newer glide or a press stops
/// it.
#[derive(Clone, Copy)]
struct CoverPosition {
    value: RwSignal<f64>,
    run: StoredValue<u64>,
}

impl CoverPosition {
    fn new(value: f64) -> Self {
        Self {
            value: RwSignal::new(value),
            run: StoredValue::new(0),
        }
    }

    fn get_untracked(&self) -> f64 {
        self.value.get_untracked()
    }

    fn set(&self, next: f64) {
        self.value.set(next);
    }

    fn stop(&self) {
        self.run.update_value(|run| *run += 1);
    }

    /// Sends the cards to `target` on the glide, starting at `velocity`
    /// cards per second.
    fn glide_to(&self, target: f64, velocity: f64) {
        self.stop();
        let from = self.get_untracked();
        let glide = Glide::new(&GLIDE, from, target, velocity);
        let run = self.run.get_value();
        let started_at = now_ms();
        play_frame(*self, glide, run, started_at);
    }
}

/// Moves the position along the glide on the next frame, and asks for the
/// one after until the glide is over or another run has begun.
fn play_frame(position: CoverPosition, glide: Glide, run: u64, started_at: f64) {
    request_animation_frame(move || {
        let current_run = position.run.try_get_value();
        let is_current = current_run == Some(run);
        if !is_current {
            return;
        }
        let elapsed = now_ms() - started_at;
        let sample = glide.sample(elapsed);
        position.set(sample.value);
        if sample.is_done {
            return;
        }
        play_frame(position, glide, run, started_at);
    });
}

fn dot_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground";
    }
    "bg-foreground/25"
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

/// How far the hand travels to move one card: a share of the first card's
/// width.
fn card_step_of(event: &PointerEvent) -> Option<f64> {
    let target = event.current_target()?;
    let stage = target.dyn_into::<Element>().ok()?;
    let card = stage.first_element_child()?;
    let card = card.dyn_into::<HtmlElement>().ok()?;
    let width = f64::from(card.offset_width());
    Some(width * CARD_STEP)
}

/// Keeps the pointer on the cards while it drags, as `setPointerCapture`
/// does in React.
fn capture_pointer(event: &PointerEvent, pointer_id: i32) {
    let Some(target) = event.current_target() else {
        return;
    };
    let Ok(stage) = target.dyn_into::<Element>() else {
        return;
    };
    let _ = stage.set_pointer_capture(pointer_id);
}

fn release_pointer(event: &PointerEvent) {
    let Some(target) = event.current_target() else {
        return;
    };
    let Ok(stage) = target.dyn_into::<Element>() else {
        return;
    };
    let pointer_id = event.pointer_id();
    let holds = stage.has_pointer_capture(pointer_id);
    if !holds {
        return;
    }
    let _ = stage.release_pointer_capture(pointer_id);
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
fn tour_steps_of(go_to: impl Fn(f64, f64) + Copy + Send + Sync + 'static) -> Vec<AutoplayStep> {
    let mut steps = Vec::new();
    for index in TOUR_INDEXES {
        let target = index as f64;
        let step = AutoplayStep::new(TOUR_STEP_MS, move || go_to(target, 0.0));
        steps.push(step);
    }
    steps
}

fn info_avatar_of(member: &'static str) -> impl IntoView + use<> {
    view! {
        <Avatar
            seed=member
            attr:role="img"
            attr:aria-label=member
            class="ring-background size-6 ring-2"
        />
    }
}

fn spoken_line_of(card: &GroupCard) -> String {
    let member_count = count_of(card.members.len(), "member", None);
    format!("{}, {member_count}", card.name)
}

/// The groups' cards in a coverflow: drag them, use the arrow keys or pick
/// a dot, and the card in front names its group, its members and what it
/// spent this month. While it is on screen it tours the cards by itself.
#[component]
pub fn Coverflow() -> impl IntoView {
    let start = START_INDEX as f64;
    let position = CoverPosition::new(start);
    let active = Memo::new(move |_| {
        let current = position.value.get();
        nearest_index_of(current, LAST_INDEX)
    });
    let is_dragging = RwSignal::new(false);
    let press = StoredValue::new(None::<Press>);
    let has_moved = StoredValue::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let go_to = move |index: f64, velocity: f64| {
        let nearest = nearest_index_of(index, LAST_INDEX);
        let target = nearest as f64;
        position.stop();
        let reduces = should_reduce_motion.get_untracked();
        if reduces {
            position.set(target);
            return;
        }
        position.glide_to(target, velocity);
    };
    let options = AutoplayOptions::new().loop_after(TOUR_STEP_MS);
    let autoplay = use_autoplay::<Div>(tour_steps_of(go_to), options);
    let is_autoplaying = autoplay.is_autoplaying;
    // A press that ends a drag is no pick.
    let pick = Callback::new(move |index: usize| {
        let was_dragged = has_moved.get_value();
        if was_dragged {
            has_moved.set_value(false);
            return;
        }
        let target = index as f64;
        go_to(target, 0.0);
    });
    let start_press = move |event: PointerEvent| {
        let is_mouse = event.pointer_type() == "mouse";
        let is_main_button = event.button() == 0;
        let is_other_button = is_mouse && !is_main_button;
        if is_other_button {
            return;
        }
        let Some(step) = card_step_of(&event) else {
            return;
        };
        position.stop();
        has_moved.set_value(false);
        let client_x = f64::from(event.client_x());
        let started = Press {
            pointer_id: event.pointer_id(),
            start_x: client_x,
            start_position: position.get_untracked(),
            step,
            last_x: client_x,
            last_time: event.time_stamp(),
            velocity: 0.0,
        };
        press.set_value(Some(started));
    };
    let move_press = move |event: PointerEvent| {
        let Some(mut current) = press.get_value() else {
            return;
        };
        let client_x = f64::from(event.client_x());
        let travel = client_x - current.start_x;
        let has_started = has_moved.get_value();
        let is_past_threshold = travel.abs() > DRAG_THRESHOLD_PX;
        let is_resting = !has_started && !is_past_threshold;
        if is_resting {
            return;
        }
        if !has_started {
            has_moved.set_value(true);
            is_dragging.set(true);
            capture_pointer(&event, current.pointer_id);
        }
        let time = event.time_stamp();
        let elapsed = time - current.last_time;
        if elapsed > 0.0 {
            let moved = client_x - current.last_x;
            current.velocity = smoothed_velocity_of(current.velocity, moved, elapsed);
        }
        current.last_x = client_x;
        current.last_time = time;
        press.set_value(Some(current));
        let cards_moved = travel / current.step;
        let raw = current.start_position - cards_moved;
        let held = held_position_of(raw, LAST_INDEX);
        position.set(held);
    };
    let end_press = move |event: PointerEvent| {
        let ended = press.get_value();
        press.set_value(None);
        let Some(current) = ended else {
            return;
        };
        is_dragging.set(false);
        let was_dragged = has_moved.get_value();
        if !was_dragged {
            return;
        }
        release_pointer(&event);
        let carried = current.velocity * FLING_MS;
        let flung = carried / current.step;
        let target = position.get_untracked() - flung;
        let per_second = -current.velocity * 1000.0;
        let positions_per_second = per_second / current.step;
        go_to(target, positions_per_second);
    };
    let move_with_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let current = active.get_untracked();
        let Some(target) = key_target_of(&key, current) else {
            return;
        };
        event.prevent_default();
        go_to(target, 0.0);
    };
    let card = move || {
        let index = active.get();
        &GROUP_CARDS[index]
    };
    let message = Signal::derive(move || {
        let line = spoken_line_of(card());
        let spoken = spoken_unless(is_autoplaying.get(), &line);
        spoken.to_string()
    });
    let stage_class = move || {
        let grabbing = grabbing_class_of(is_dragging.get());
        cn(&[STAGE, grabbing])
    };
    let position_value = Signal::derive(move || position.value.get());
    let cover_of = move |(index, group_card): (usize, &'static GroupCard)| {
        let is_active = Signal::derive(move || active.get() == index);
        view! {
            <CoverCard
                card=group_card
                index=index
                position=position_value
                is_active=is_active
                on_pick=pick
            />
        }
    };
    let numbered = GROUP_CARDS.iter().enumerate();
    let covers = numbered.map(cover_of);
    let covers = covers.collect_view();
    let avatars = move || {
        let shown = card().members.iter().take(SHOWN_MEMBERS);
        let names = shown.copied();
        let views = names.map(info_avatar_of);
        views.collect_view()
    };
    let name = move || card().name;
    let member_count = move || {
        let count = card().members.len();
        count_of(count, "member", None)
    };
    let spent = Signal::derive(move || {
        let cents = f64::from(card().spent_cents);
        cents / 100.0
    });
    let dot_of = move |(index, group_card): (usize, &'static GroupCard)| {
        let is_active = move || active.get() == index;
        let pressed = move || {
            let is_pressed = is_active();
            is_pressed.to_string()
        };
        let dot_class = move || {
            let tone = dot_tone_of(is_active());
            cn(&[DOT, tone])
        };
        let label = format!("Show {}", group_card.name);
        let target = index as f64;
        view! {
            <button
                type="button"
                aria-label=label
                aria-pressed=pressed
                on:click=move |_| go_to(target, 0.0)
                class=DOT_BUTTON
            >
                <span class=dot_class></span>
            </button>
        }
    };
    let numbered = GROUP_CARDS.iter().enumerate();
    let dots = numbered.map(dot_of);
    let dots = dots.collect_view();
    view! {
        <div node_ref=autoplay.node_ref id=CARDS_ANCHOR class="flex flex-col items-center gap-6">
            <div
                role="group"
                aria-roledescription="carousel"
                aria-label="Group cards"
                tabindex="0"
                on:keydown=move_with_keys
                class="focus-visible:ring-ring/25 @container w-full overflow-x-clip rounded-2xl outline-none focus-visible:ring-[3px]"
            >
                <ul
                    style=STAGE_STYLE
                    on:pointerdown=start_press
                    on:pointermove=move_press
                    on:pointerup=end_press
                    on:pointercancel=end_press
                    class=stage_class
                >
                    {covers}
                </ul>
            </div>
            <div class="flex flex-col items-center gap-3 text-center">
                <div class="flex items-center gap-2">
                    <div class="flex -space-x-1.5">{avatars}</div>
                    <p class="text-sm font-medium">{name}</p>
                    <p class="text-muted-foreground text-xs">{member_count}</p>
                </div>
                <p class="text-muted-foreground text-xs tabular-nums">
                    <MotionNumber value=spent prefix="$" format=CENTS_FORMAT />
                    " spent this month"
                </p>
                <div role="group" aria-label="Choose a card" class="flex gap-1">
                    {dots}
                </div>
                <p class="text-muted-foreground text-xs">{CARDS_SECTION.note}</p>
                <p class="text-muted-foreground text-xs">{CARDS_SECTION.hint}</p>
            </div>
            <LiveRegion message=message />
        </div>
    }
}
