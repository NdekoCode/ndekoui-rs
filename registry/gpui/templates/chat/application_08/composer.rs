use gpui::{ClickEvent, KeyDownEvent};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ArrowUpIcon, StopIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chat_motion::Swap;

fn shell_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .flex()
        .items_end()
        .gap_2()
        .rounded(theme().radius_2xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW, 150, Curve::Default)
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

const FIELD_TALLEST_PX: f64 = 132.0;

fn textarea_look() -> Look {
    Look::new()
        .using(|look, vars| look.max_h(vars.lh(6.0)))
        .min_h_8()
        .flex_1()
        .bg(transparent_black())
        .px_1p5()
        .py_1p5()
        .text_base()
        .line_height(relative(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .md(|look| look.text_size(px(13.0)))
}

fn is_send_key(event: &KeyDownEvent) -> bool {
    let is_enter = html::key_of(&event) == WebKey::Enter;
    let is_new_line = event.keystroke.modifiers.shift;
    let is_composing = html::is_composing(&event);
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

fn button_key_of(is_running: bool) -> &'static str {
    if is_running {
        return "stop";
    }
    "send"
}

fn button_label_of(is_running: bool) -> &'static str {
    if is_running {
        return "Stop the run";
    }
    "Send the message"
}

pub struct Composer {
    key: Key,
    draft: String,
    placeholder: &'static str,
    can_send: bool,
    is_running: bool,
    is_read_only: bool,
    is_send_pressed: bool,
    on_draft_change: EventHandler<String>,
    on_send: EventHandler<()>,
    on_stop: EventHandler<()>,
}

component!(Composer);
ndekoui_gpui::default_new!(Composer);

#[allow(dead_code)]
impl Composer {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            draft: String::new(),
            placeholder: "",
            can_send: false,
            is_running: false,
            is_read_only: false,
            is_send_pressed: false,
            on_draft_change: Callback::new(|_| {}),
            on_send: Callback::new(|_| {}),
            on_stop: Callback::new(|_| {}),
        }
    }

    pub fn draft(mut self, draft: impl Into<String>) -> Self {
        self.draft = draft.into();
        self
    }

    pub fn placeholder(mut self, placeholder: &'static str) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn can_send(mut self, can_send: bool) -> Self {
        self.can_send = can_send;
        self
    }

    pub fn is_running(mut self, is_running: bool) -> Self {
        self.is_running = is_running;
        self
    }

    pub fn is_read_only(mut self, is_read_only: bool) -> Self {
        self.is_read_only = is_read_only;
        self
    }

    pub fn is_send_pressed(mut self, is_send_pressed: bool) -> Self {
        self.is_send_pressed = is_send_pressed;
        self
    }

    pub fn on_draft_change(mut self, on_draft_change: impl Fn(String) + 'static) -> Self {
        self.on_draft_change = Callback::new(on_draft_change);
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(()) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }

    pub fn on_stop(mut self, on_stop: impl Fn(()) + 'static) -> Self {
        self.on_stop = Callback::new(on_stop);
        self
    }
}

impl RenderOnce for Composer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            draft,
            placeholder,
            can_send,
            is_running,
            is_read_only,
            is_send_pressed,
            on_draft_change,
            on_send,
            on_stop,
            ..
        } = self;

        let is_mounted = use_signal(window, cx, || false);
        let send_look = pressed_solid_of(is_send_pressed);
        let cannot_send = !can_send;
        let is_disabled = cannot_send && !is_running;
        let shown_value = is_mounted().then_some(draft);
        let handle_keys = {
            let on_send = on_send.clone();
            move |event: KeyDownEvent| {
                if !is_send_key(&event) {
                    return;
                }
                prevent_default();
                if can_send {
                    on_send.call(());
                }
            }
        };
        let press = {
            let is_running = is_running.clone();
            move |_: ClickEvent| {
                if is_running {
                    on_stop.call(());
                    return;
                }
                on_send.call(());
            }
        };
        div()
            .look(shell_look())
            .child(
                html::textarea()
                    .look(textarea_look())
                    .data("composer-field", true)
                    .when_some(shown_value, |parent, text| parent.value(text))
                    .rows(1)
                    .grows_to(FIELD_TALLEST_PX)
                    .aria_label("Message to Quenby")
                    .placeholder(placeholder)
                    .disabled(is_read_only)
                    .on_input(move |event| on_draft_change.call(event.value()))
                    .on_key_down(handle_keys)
                    .on_mounted(move |_| is_mounted.set(true)),
            )
            .child(
                Button::new()
                    .look(send_look)
                    .r#type("button")
                    .size(ButtonSize::Icon)
                    .aria_label(button_label_of(is_running))
                    .disabled(is_disabled)
                    .on_click(press)
                    .child(
                        Swap::new()
                            .swap_key(button_key_of(is_running))
                            .content(move || {
                                if is_running {
                                    StopIcon::new().into_any_element()
                                } else {
                                    ArrowUpIcon::new().into_any_element()
                                }
                            }),
                    ),
            )
    }
}
