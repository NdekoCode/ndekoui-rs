use gpui::{FocusHandle, KeyDownEvent};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::textarea::Textarea;

use super::comment_parts::PersonAvatar;
use super::people::current_user;

fn is_send_key(event: &KeyDownEvent) -> bool {
    let modifiers = event.keystroke.modifiers;
    let is_command = modifiers.platform || modifiers.control;
    let is_enter = html::key_of(&event) == WebKey::Enter;
    is_command && is_enter
}

fn focus_mounted(event: FocusHandle) {
    spawn(async move {
        control::focus(&event);
    });
}

fn blur_field() {
    page::blur();
}

pub struct CommentField {
    key: Key,
    placeholder: &'static str,
    submit_label: &'static str,
    on_submit: EventHandler<String>,
    on_cancel: Option<EventHandler<()>>,
    auto_focus: bool,
    look: Look,
}

component!(CommentField);
ndekoui_gpui::default_new!(CommentField);

#[allow(dead_code)]
impl CommentField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            placeholder: "",
            submit_label: "Comment",
            on_submit: Callback::new(|_| {}),
            on_cancel: None,
            auto_focus: false,
            look: Look::new(),
        }
    }

    pub fn placeholder(mut self, placeholder: &'static str) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn submit_label(mut self, submit_label: &'static str) -> Self {
        self.submit_label = submit_label;
        self
    }

    pub fn on_submit(mut self, on_submit: impl Fn(String) + 'static) -> Self {
        self.on_submit = Callback::new(on_submit);
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Some(Callback::new(on_cancel));
        self
    }

    pub fn auto_focus(mut self, auto_focus: bool) -> Self {
        self.auto_focus = auto_focus;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CommentField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            placeholder,
            submit_label,
            on_submit,
            on_cancel,
            auto_focus,
            look,
            ..
        } = self;

        let body = use_signal(window, cx, String::new);
        let me = current_user();
        let trimmed = body.read().trim().to_string();
        let can_send = !trimmed.is_empty();
        let submit = {
            let body = body.clone();
            move || {
                let trimmed = body.peek().trim().to_string();
                if trimmed.is_empty() {
                    return;
                }
                on_submit.call(trimmed);
                body.set(String::new());
            }
        };
        let handle_submit = {
            let submit = submit.clone();
            move |_: FormEvent| {
                prevent_default();
                submit();
            }
        };
        let handle_key_down = move |event: KeyDownEvent| {
            if is_send_key(&event) {
                prevent_default();
                submit();
                return;
            }
            if html::key_of(&event) != WebKey::Escape {
                return;
            }
            stop_propagation();
            if let Some(on_cancel) = on_cancel.clone() {
                on_cancel.call(());
                return;
            }
            blur_field();
        };
        let handle_mounted = move |event: FocusHandle| {
            if auto_focus {
                focus_mounted(event);
            }
        };
        let looks = cn([Look::new().flex().items_start().gap_3(), look]);
        control::form(
            handle_submit,
            div()
                .look(looks)
                .child(PersonAvatar::new(me).look(Look::new().mt_1()))
                .child(
                    div()
                        .look(Look::new().relative().min_w_0().flex_1())
                        .child(
                            Textarea::new()
                                .look(Look::new().min_h_9().py_2().pr_24())
                                .value(body())
                                .on_value_change(move |text: String| body.set(text))
                                .on_key_down(handle_key_down)
                                .on_mounted(handle_mounted)
                                .rows(1)
                                .aria_label(placeholder)
                                .placeholder(placeholder),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().absolute().right_1().bottom_1())
                                .r#type("submit")
                                .size(ButtonSize::Sm)
                                .disabled(!can_send)
                                .child(submit_label),
                        ),
                ),
        )
    }
}
