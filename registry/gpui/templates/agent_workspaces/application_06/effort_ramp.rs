use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::{PointerEvent, WebKey};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::demonstration::pressed_quiet_of;

use super::data::{EFFORT_WORDS, EFFORTS, Effort, effort_word_of};

const CELL_PX: f64 = 16.0;

const PAD_PX: f64 = 4.0;

const RING_PX: f64 = 20.0;

const LAST_EFFORT: Effort = 5;

fn slider_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_7()
        .cursor_pointer()
        .items_center()
        .rounded_full()
        .px_1()
        .transition(Moves::MOVE | Moves::COLORS, 150, Curve::Default)
        .select_none()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn ring_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().primary.opacity(0.35))
        .pointer_events_none()
        .absolute()
        .left_0()
        .top_1_2()
        .mt_neg_2p5()
        .size_5()
        .using(|look, vars| look.translate_x(vars.px("ring-x")))
        .rounded_full()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn dot_look() -> Look {
    Look::new()
        .rounded_full()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct RampBox {
    left: f64,
}

fn effort_words() -> Vec<String> {
    let words = EFFORT_WORDS.map(String::from);
    Vec::from(words)
}

fn dot_size_of(level: Effort) -> Look {
    match level {
        1 => Look::new().size_1(),
        2 => Look::new().size_1p5(),
        4 => Look::new().size_2p5(),
        5 => Look::new().size_3(),
        _ => Look::new().size_2(),
    }
}

fn dot_tone_of(is_filled: bool) -> Look {
    if is_filled {
        return Look::new().bg(theme().primary);
    }
    Look::new().bg(theme().foreground.opacity(0.2))
}

fn dot_scale_of(is_current: bool) -> Look {
    if is_current {
        return Look::new().scale(1.25);
    }
    Look::new()
}

fn dot_look_of(level: Effort, value: Effort) -> Look {
    let tone = dot_tone_of(level <= value);
    let scale = dot_scale_of(level == value);
    cn([dot_look(), dot_size_of(level), tone, scale])
}

fn effort_of(position: f64) -> Effort {
    let rounded = position.round();
    let bounded = rounded.clamp(1.0, f64::from(LAST_EFFORT));
    bounded as Effort
}

fn effort_at(client_x: f64, ramp: RampBox) -> Effort {
    let offset = client_x - ramp.left;
    let cells = (offset - PAD_PX) / CELL_PX;
    effort_of(cells + 0.5)
}

fn effort_after_key(key: &WebKey, current: Effort) -> Option<Effort> {
    let level = f64::from(current);
    let is_forward = matches!(key, WebKey::ArrowRight | WebKey::ArrowUp);
    let is_back = matches!(key, WebKey::ArrowLeft | WebKey::ArrowDown);
    if is_forward {
        return Some(effort_of(level + 1.0));
    }
    if is_back {
        return Some(effort_of(level - 1.0));
    }
    if *key == WebKey::Home {
        return Some(1);
    }
    if *key == WebKey::End {
        return Some(LAST_EFFORT);
    }
    None
}

fn ring_style_of(effort: Effort) -> Look {
    let steps = f64::from(effort) - 1.0;
    let cell_start = PAD_PX + steps * CELL_PX;
    let centring = (CELL_PX - RING_PX) / 2.0;
    let x = cell_start + centring;
    Look::new().var("ring-x", px(x as f32))
}

async fn ramp_box_of(ramp: Option<FocusHandle>) -> Option<RampBox> {
    let ramp = ramp?;
    let rect = page::rect_of(&ramp).ok()?;
    let left = rect.origin.x;
    Some(RampBox { left })
}

pub struct EffortRamp {
    key: Key,
    value: Effort,
    is_pressed: bool,
    on_value_change: EventHandler<Effort>,
}

component!(EffortRamp);
ndekoui_gpui::default_new!(EffortRamp);

#[allow(dead_code)]
impl EffortRamp {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: 0,
            is_pressed: false,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn value(mut self, value: Effort) -> Self {
        self.value = value;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(Effort) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for EffortRamp {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            is_pressed,
            on_value_change,
            ..
        } = self;

        let ramp = use_signal(window, cx, || None::<FocusHandle>);
        let ramp_box = use_signal(window, cx, || None::<RampBox>);
        let word = effort_word_of(value);
        let change = {
            let value = value.clone();
            move |next: Effort| {
                if next != value {
                    on_value_change.call(next);
                }
            }
        };
        let start_drag = {
            let change = change.clone();
            let ramp = ramp.clone();
            let ramp_box = ramp_box.clone();
            move |event: PointerEvent| {
                let client_x = event.client_coordinates().x;
                let mounted = ramp.peek().clone();
                spawn({
                    let change = change.clone();
                    let ramp_box = ramp_box.clone();
                    async move {
                        let Some(found) = ramp_box_of(mounted).await else {
                            return;
                        };
                        ramp_box.set(Some(found));
                        let next = effort_at(client_x, found);
                        change(next);
                    }
                });
            }
        };
        let drag = {
            let change = change.clone();
            let ramp_box = ramp_box.clone();
            move |event: PointerEvent| {
                let found = *ramp_box.peek();
                let Some(found) = found else {
                    return;
                };
                let client_x = event.client_coordinates().x;
                let next = effort_at(client_x, found);
                change(next);
            }
        };
        let end_drag = move |_: PointerEvent| ramp_box.set(None);
        let change_from_keys = {
            let value = value.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                let next = effort_after_key(&key, value);
                let Some(next) = next else {
                    return;
                };
                prevent_default();
                change(next);
            }
        };
        let press = pressed_quiet_of(is_pressed);
        let looks = cn([slider_look(), press]);

        div()
            .look(Look::new().flex().items_center().gap_1())
            .child(
                html::tag()
                    .look(cn([ring_style_of(value), looks]))
                    .role(Role::Slider)
                    .tabindex(0)
                    .aria_label("Effort")
                    .aria_min_numeric_value(1f64)
                    .aria_max_numeric_value((LAST_EFFORT) as f64)
                    .aria_numeric_value((value) as f64)
                    .aria_value(word)
                    .data("effort", true)
                    .on_mounted(move |event| ramp.set(Some(event)))
                    .captures_pointer(true)
                    .on_pointer_down(start_drag)
                    .on_pointer_move(drag)
                    .on_pointer_up(end_drag)
                    .on_pointer_cancel(end_drag)
                    .on_key_down(change_from_keys)
                    .child(div().look(ring_look()).data("aria-hidden", true))
                    .children(EFFORTS.into_iter().map(|level| {
                        div()
                            .id(level.to_string())
                            .look(
                                Look::new()
                                    .relative()
                                    .flex()
                                    .h_7()
                                    .w_4()
                                    .items_center()
                                    .justify_center(),
                            )
                            .data("aria-hidden", true)
                            .child(div().look(dot_look_of(level, value)))
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .hidden()
                            .text_xs()
                            .line_height(rems(1.0))
                            .at_container(px(448.0), |look| look.block()),
                    )
                    .data("aria-hidden", true)
                    .child(WordRoll::new().text(word).labels(effort_words())),
            )
    }
}
