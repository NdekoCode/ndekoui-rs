use gpui::{KeyDownEvent, MouseButton, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::html::{self, PointerEvent};
use ndekoui_gpui::motion::{Glide, SpringOptions, Transition};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::{Frames, now_ms};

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

const CARD_SHARE: f64 = 0.66;

const WIDEST_CARD: f64 = 304.0;

const CARD_RATIO: f64 = 1.586;

/// Before the first draw: enough for the widest card.
const FIRST_ROOM: f64 = 640.0;

const STAGE_ROOM: f64 = 24.0;

fn card_width_of(room: f64) -> f64 {
    let share = room * CARD_SHARE;
    share.min(WIDEST_CARD)
}

fn stage_height_look(card_width: f64) -> Look {
    let height = card_width / CARD_RATIO + STAGE_ROOM;
    Look::new().h(px(height as f32))
}

fn stage_look() -> Look {
    Look::new().relative().w_full()
}

fn dot_button_look() -> Look {
    Look::new()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded_full()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn dot_look() -> Look {
    Look::new()
        .size_2()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
}

const GLIDE: Transition = Transition::Spring(SpringOptions::physical(240.0, 30.0, 0.9));

const LAST_INDEX: usize = GROUP_CARDS.len() - 1;

const TOUR_INDEXES: [usize; 5] = [3, 4, 0, 1, START_INDEX];

const TOUR_STEP_MS: f64 = 2600.0;

const DRAG_THRESHOLD_PX: f64 = 4.0;

const FLING_MS: f64 = 220.0;

const SHOWN_MEMBERS: usize = 4;

#[derive(Clone, Copy)]
struct Press {
    start_x: f64,
    start_position: f64,
    step: f64,
    last_x: f64,
    last_time: f64,
    velocity: f64,
}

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
        let value = self.value;
        value.set(next);
    }

    fn stop(&self) {
        let gliding = self.gliding;
        let running = std::mem::take(&mut *gliding.write());
        let Some(running) = running else {
            return;
        };
        running.cancel();
    }

    fn glide_to(&self, target: f64, velocity: f64) {
        self.stop();
        let from = self.peek();
        let glide = Glide::new(&GLIDE, from, target, velocity);
        let task = spawn(glide_along(*self, glide));
        let gliding = self.gliding;
        gliding.set(Some(task));
    }
}

#[track_caller]
fn use_cover_position(window: &mut Window, cx: &mut App, start: f64) -> CoverPosition {
    let value = use_signal(window, cx, || start);
    let gliding = use_signal(window, cx, || None::<Task>);
    CoverPosition { value, gliding }
}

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

fn dot_tone_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().bg(theme().foreground);
    }
    Look::new().bg(theme().foreground.opacity(0.25))
}

fn dot_look_of(index: usize, active: usize) -> Look {
    let is_active = index == active;
    cn([dot_look(), dot_tone_of(is_active)])
}

fn grabbing_look_of(is_dragging: bool) -> Look {
    if is_dragging {
        return Look::new().cursor_grabbing();
    }
    Look::new()
}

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

fn smoothed_velocity_of(previous: f64, moved: f64, elapsed: f64) -> f64 {
    let speed = moved / elapsed;
    let kept = previous * 0.6;
    let added = speed * 0.4;
    kept + added
}

fn tour_steps_of(show: Callback<usize>) -> Vec<AutoplayStep> {
    let mut steps = Vec::new();
    for index in TOUR_INDEXES {
        let step = AutoplayStep::new(TOUR_STEP_MS, {
            let show = show.clone();
            move || show.call(index)
        });
        steps.push(step);
    }
    steps
}

pub struct Coverflow {
    key: Key,
}

component!(Coverflow);
ndekoui_gpui::default_new!(Coverflow);

#[allow(dead_code)]
impl Coverflow {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Coverflow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let start = START_INDEX as f64;
        let position = use_cover_position(window, cx, start);
        let value = position.value;
        let active = use_memo(window, cx, move || {
            let current = value();
            nearest_index_of(current, LAST_INDEX)
        });
        let is_dragging = use_signal(window, cx, || false);
        let press = use_hook(window, cx, || CopyValue::new(None::<Press>));
        let has_moved = use_hook(window, cx, || CopyValue::new(false));
        let stage = use_box(window, cx);
        let stage_width = stage.get().map(|bounds| f64::from(bounds.size.width));
        let card_width = card_width_of(stage_width.unwrap_or(FIRST_ROOM));
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let go_to = use_callback(window, cx, move |(index, velocity): (f64, f64)| {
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
        let show = use_callback(window, cx, {
            let go_to = go_to.clone();
            move |index: usize| {
                let target = index as f64;
                go_to.call((target, 0.0));
            }
        });
        let options = AutoplayOptions::new().loop_after(TOUR_STEP_MS);
        let autoplay = use_autoplay(window, cx, tour_steps_of(show.clone()), options);
        let pick = use_callback(window, cx, {
            let show = show.clone();
            move |index: usize| {
                let was_dragged = *has_moved.peek();
                if was_dragged {
                    has_moved.set(false);
                    return;
                }
                show.call(index);
            }
        });
        let start_press = move |event: PointerEvent| {
            let is_main_button = event.trigger_button() == Some(MouseButton::Left);
            if !is_main_button {
                return;
            }
            position.stop();
            has_moved.set(false);
            let client_x = event.client_coordinates().x;
            let step = card_width * CARD_STEP;
            let started = Press {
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
        let end_press = {
            let go_to = go_to.clone();
            move |_: PointerEvent| {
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
                let carried = current.velocity * FLING_MS;
                let flung = carried / current.step;
                let target = position.peek() - flung;
                let per_second = -current.velocity * 1000.0;
                let positions_per_second = per_second / current.step;
                go_to.call((target, positions_per_second));
            }
        };
        let move_with_keys = {
            let active = active.clone();
            move |event: KeyDownEvent| {
                let pressed = html::key_of(&event);
                let key = pressed.to_string();
                let current = *active.peek();
                let Some(target) = key_target_of(&key, current) else {
                    return;
                };
                prevent_default();
                go_to.call((target, 0.0));
            }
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
        let grabbing = grabbing_look_of(is_dragging());
        let own_stage_look = cn([stage_look(), grabbing]);
        html::tag()
            .look(Look::new().flex().flex_col().items_center().gap_6())
            .id(CARDS_ANCHOR)
            .child(page::name_place(CARDS_ANCHOR))
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .container()
                            .w_full()
                            .overflow_x_hidden()
                            .rounded(theme().radius_2xl)
                            .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
                    )
                    .role(Role::Group)
                    .aria_label("Group cards")
                    .tabindex(0)
                    .on_key_down(move_with_keys)
                    .child(stage.probe())
                    .child(
                        html::tag()
                            .look(cn([stage_height_look(card_width), own_stage_look]))
                            .role(Role::List)
                            .captures_pointer(true)
                            .on_pointer_down(start_press)
                            .on_pointer_move(move_press)
                            .on_pointer_up(end_press.clone())
                            .on_pointer_cancel(end_press)
                            .children(GROUP_CARDS.iter().enumerate().map(|(index, group_card)| {
                                CoverCard::new(value, card_width)
                                    .key(group_card.id)
                                    .index(index)
                                    .on_pick({
                                        let pick = pick.clone();
                                        move |event| pick.call(event)
                                    })
                            })),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_3()
                            .text_center(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                div()
                                    .look(Look::new().flex().children_look(|look| {
                                        look.not_first(|look| look.ml_neg_1p5())
                                    }))
                                    .children(shown_members.map(|member| {
                                        Avatar::new()
                                            .key(*member)
                                            .look(
                                                Look::new()
                                                    .ring(px(2.0), theme().background)
                                                    .size_6(),
                                            )
                                            .seed((*member).to_string())
                                            .role(Role::Image)
                                            .aria_label((*member).to_string())
                                    })),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(card.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(member_count),
                            ),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(
                                MotionNumber::new()
                                    .value(spent)
                                    .prefix("$")
                                    .format(CENTS_FORMAT),
                            )
                            .child(" spent this month"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().gap_1())
                            .role(Role::Group)
                            .aria_label("Choose a card")
                            .children(GROUP_CARDS.iter().enumerate().map(|(index, group_card)| {
                                html::button()
                                    .key(group_card.id)
                                    .look(dot_button_look())
                                    .aria_label(format!("Show {}", group_card.name))
                                    .aria_pressed(index == active_index)
                                    .on_click({
                                        let show = show.clone();
                                        move |_| show.call(index)
                                    })
                                    .child(div().look(dot_look_of(index, active_index)))
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(CARDS_SECTION.note),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(CARDS_SECTION.hint),
                    ),
            )
            .child(LiveRegion::new().message(message))
            .child(autoplay.probe())
    }
}
