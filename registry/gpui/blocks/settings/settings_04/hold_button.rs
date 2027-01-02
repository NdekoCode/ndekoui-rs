use gpui::{ClickEvent, KeyDownEvent};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::session::HOLD_MS;

const HOLDING_LABEL: &str = "Keep holding";

const HOLD_KEYS: [&str; 2] = [" ", "Enter"];

fn hold_button_look() -> Look {
    Look::new()
        .text_color(theme().destructive_ink)
        .overflow_hidden()
        .select_none()
}

fn fill_look() -> Look {
    Look::new()
        .bg(theme().destructive.opacity(0.15))
        .absolute()
        .inset_0()
}

fn fade_fill_look() -> Look {
    Look::new()
        .opacity(0.0)
        .transition(Moves::OPACITY, 200, Curve::Default)
}

fn fade_fill_holding_look() -> Look {
    Look::new()
        .opacity(1.0)
        .transition_duration(2000)
        .transition_curve(Curve::Linear)
}

fn scale_fill_look() -> Look {
    Look::new()
        .origin(0.0, 0.5)
        .scale_x(0.0)
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn scale_fill_holding_look() -> Look {
    Look::new()
        .scale_x(1.0)
        .transition_duration(2000)
        .transition_curve(Curve::Linear)
}

fn fill_parts_of(should_reduce_motion: bool) -> [Look; 2] {
    if should_reduce_motion {
        return [fade_fill_look(), fade_fill_holding_look()];
    }
    [scale_fill_look(), scale_fill_holding_look()]
}

fn filling_part_of(is_filling: bool, filling: Look) -> Look {
    if is_filling {
        return filling;
    }
    Look::new()
}

fn fill_look_of(is_filling: bool, should_reduce_motion: bool) -> Look {
    let [resting, filling] = fill_parts_of(should_reduce_motion);
    let shown_filling = filling_part_of(is_filling, filling);
    let fill = cn([resting, shown_filling]);
    cn([fill_look(), fill])
}

fn label_of(is_filling: bool, label: &'static str) -> &'static str {
    if is_filling {
        return HOLDING_LABEL;
    }
    label
}

fn is_hold_key(event: &KeyDownEvent) -> bool {
    let key = html::key_of(&event).to_string();
    HOLD_KEYS.contains(&key.as_str())
}

fn demo_press_of(is_demo_holding: bool) -> Look {
    if is_demo_holding {
        return Look::new().scale(0.97);
    }
    Look::new()
}

fn start_hold(is_holding: Signal<bool>) {
    let is_held = *is_holding.peek();
    if is_held {
        return;
    }
    is_holding.set(true);
}

fn stop_hold(is_holding: Signal<bool>) {
    is_holding.set(false);
}

pub struct HoldButton {
    key: Key,
    label: &'static str,
    hint: String,
    is_demo_holding: bool,
    on_complete: EventHandler<()>,
}

roots!(HoldButton);
ndekoui_gpui::default_new!(HoldButton);

#[allow(dead_code)]
impl HoldButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            hint: String::new(),
            is_demo_holding: false,
            on_complete: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = hint.into();
        self
    }

    pub fn is_demo_holding(mut self, is_demo_holding: bool) -> Self {
        self.is_demo_holding = is_demo_holding;
        self
    }

    pub fn on_complete(mut self, on_complete: impl Fn(()) + 'static) -> Self {
        self.on_complete = Callback::new(on_complete);
        self
    }
}

impl RenderRoots for HoldButton {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            label,
            hint,
            is_demo_holding,
            on_complete,
            ..
        } = self;

        let is_holding = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_held = is_holding();
        let is_filling = is_held || is_demo_holding;
        let own_fill_look = fill_look_of(is_filling, should_reduce_motion());
        let shown_label = label_of(is_filling, label);
        let demo_press = demo_press_of(is_demo_holding);
        let button_look = cn([hold_button_look(), demo_press]);
        use_cleanup_effect(window, cx, {
            let is_holding = is_holding.clone();
            move || {
                if !is_holding() {
                    return;
                }
                let complete = {
                    let is_holding = is_holding.clone();
                    let on_complete = on_complete.clone();
                    move || {
                        is_holding.set(false);
                        on_complete.call(());
                    }
                };
                let timer = start_timeout(complete, HOLD_MS);
                on_cleanup(move || timer.clear());
            }
        });
        let press_pointer = {
            let is_holding = is_holding.clone();
            move |event: PointerEvent| {
                let is_main_button = event.trigger_button() == Some(MouseButton::Left);
                if is_main_button {
                    start_hold(is_holding);
                }
            }
        };
        let press_key = {
            let is_holding = is_holding.clone();
            move |event: KeyDownEvent| {
                if !is_hold_key(&event) {
                    return;
                }
                prevent_default();
                if !event.is_held {
                    start_hold(is_holding);
                }
            }
        };
        let release_key = {
            let is_holding = is_holding.clone();
            move |event: KeyDownEvent| {
                if is_hold_key(&event) {
                    stop_hold(is_holding);
                }
            }
        };
        Roots::new()
            .child(
                Button::new()
                    .look(button_look)
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_pointer_down(press_pointer)
                    .on_pointer_up({
                        let is_holding = is_holding.clone();
                        move |_| stop_hold(is_holding)
                    })
                    .on_pointer_leave({
                        let is_holding = is_holding.clone();
                        move |_| stop_hold(is_holding)
                    })
                    .on_pointer_cancel({
                        let is_holding = is_holding.clone();
                        move |_| stop_hold(is_holding)
                    })
                    .on_key_down(press_key)
                    .on_key_up(release_key)
                    .on_blur(move |_| stop_hold(is_holding))
                    .on_context_menu(move |_: ClickEvent| prevent_default())
                    .child(div().look(own_fill_look).data("aria-hidden", true))
                    .child(
                        AnimatedSize::new()
                            .r#as(AnimatedSizeAs::Span)
                            .axis(SizeAxis::Width)
                            .content_look(Look::new().relative().flex())
                            .child(
                                Swap::new()
                                    .swap_key(shown_label)
                                    .content(move || shown_label),
                            ),
                    ),
            )
            .child(div().look(Look::new().sr_only()).child(hint))
    }
}
