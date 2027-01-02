use gpui::{ClickEvent, KeyDownEvent};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize};

const HOLD_MS: u64 = 1200;

fn hold_look() -> Look {
    Look::new()
        .relative()
        .w_full()
        .overflow_hidden()
        .select_none()
}

fn fill_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .bg(theme().primary_foreground.opacity(0.25))
        .clip(0.0, 1.0, 0.0, 0.0)
        .transition(Moves::OPACITY, 200, Curve::OutStrong)
        .motion_reduce(|look| {
            look.opacity(0.0)
                .transition_moves(Moves::OPACITY)
                .clip(0.0, 0.0, 0.0, 0.0)
        })
}

fn fill_holding_look() -> Look {
    Look::new()
        .clip(0.0, 0.0, 0.0, 0.0)
        .transition_duration(1200)
        .transition_curve(Curve::Linear)
        .motion_reduce(|look| look.opacity(1.0))
}

fn is_hold_key(key: &str) -> bool {
    let is_enter = key == "Enter";
    let is_space = key == " ";
    is_enter || is_space
}

fn fill_look_of(is_holding: bool) -> Look {
    if is_holding {
        return cn([fill_look(), fill_holding_look()]);
    }
    fill_look()
}

fn shown_label_of(is_holding: bool, label: &str) -> String {
    if is_holding {
        return "Keep holding".to_string();
    }
    label.to_string()
}

pub struct HoldButton {
    key: Key,
    label: String,
    disabled: bool,
    on_complete: EventHandler<()>,
}

component!(HoldButton);
ndekoui_gpui::default_new!(HoldButton);

#[allow(dead_code)]
impl HoldButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            disabled: false,
            on_complete: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_complete(mut self, on_complete: impl Fn(()) + 'static) -> Self {
        self.on_complete = Callback::new(on_complete);
        self
    }
}

impl RenderOnce for HoldButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            disabled,
            on_complete,
            ..
        } = self;

        let is_holding = use_signal(window, cx, || false);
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
        let press_key = {
            let is_holding = is_holding.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if !is_hold_key(&key) {
                    return;
                }
                prevent_default();
                if !event.is_held {
                    is_holding.set(true);
                }
            }
        };
        Button::new()
            .look(hold_look())
            .r#type("button")
            .size(ButtonSize::Lg)
            .disabled(disabled)
            .on_pointer_down({
                let is_holding = is_holding.clone();
                move |_| is_holding.set(true)
            })
            .on_pointer_up({
                let is_holding = is_holding.clone();
                move |_| is_holding.set(false)
            })
            .on_pointer_leave({
                let is_holding = is_holding.clone();
                move |_| is_holding.set(false)
            })
            .on_pointer_cancel({
                let is_holding = is_holding.clone();
                move |_| is_holding.set(false)
            })
            .on_key_down(press_key)
            .on_key_up({
                let is_holding = is_holding.clone();
                move |_| is_holding.set(false)
            })
            .on_blur({
                let is_holding = is_holding.clone();
                move |_| is_holding.set(false)
            })
            .on_context_menu(move |_: ClickEvent| prevent_default())
            .child(
                div()
                    .look(fill_look_of(is_holding()))
                    .data("aria-hidden", true),
            )
            .child(
                div()
                    .look(Look::new().relative())
                    .child(shown_label_of(is_holding(), &label)),
            )
    }
}
