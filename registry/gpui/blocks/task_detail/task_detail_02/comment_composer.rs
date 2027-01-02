use gpui::KeyDownEvent;
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::textarea::Textarea;

use super::detail_model::current_user;
use super::task_glyphs::PersonAvatar;

fn is_send_key(event: &KeyDownEvent) -> bool {
    let modifiers = event.keystroke.modifiers;
    let is_command = modifiers.platform || modifiers.control;
    let is_enter = html::key_of(&event) == WebKey::Enter;
    is_command && is_enter
}

fn trimmed_of(text: &str) -> String {
    let trimmed = text.trim();
    trimmed.to_string()
}

fn blur_field() {
    page::blur();
}

pub struct CommentComposer {
    key: Key,
    on_submit: EventHandler<String>,
    look: Look,
}

component!(CommentComposer);
ndekoui_gpui::default_new!(CommentComposer);

#[allow(dead_code)]
impl CommentComposer {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_submit: Callback::new(|_| {}),
            look: Look::new(),
        }
    }

    pub fn on_submit(mut self, on_submit: impl Fn(String) + 'static) -> Self {
        self.on_submit = Callback::new(on_submit);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CommentComposer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            on_submit, look, ..
        } = self;

        let form_look = cn([Look::new().flex().items_start().gap_2p5(), look]);
        let body = use_signal(window, cx, String::new);
        let me = current_user();
        let trimmed = trimmed_of(&body.read());
        let can_send = !trimmed.is_empty();
        let submit = {
            let body = body.clone();
            move || {
                let text = trimmed_of(&body.peek());
                if text.is_empty() {
                    return;
                }
                on_submit.call(text);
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
            if html::key_of(&event) == WebKey::Escape {
                stop_propagation();
                blur_field();
                return;
            }
            if !is_send_key(&event) {
                return;
            }
            prevent_default();
            submit();
        };
        let label = format!("Comment as {}", me.name);
        control::form(
            handle_submit,
            div()
                .look(form_look)
                .child(PersonAvatar::new(me).look(Look::new().mt_1().size_7().text_size(px(10.0))))
                .child(
                    div()
                        .look(Look::new().relative().min_w_0().flex_1())
                        .child(
                            Textarea::new()
                                .look(Look::new().min_h_9().py_2().pr_24())
                                .value(body())
                                .on_value_change(move |text: String| body.set(text))
                                .on_key_down(handle_key_down)
                                .rows(1)
                                .aria_label(label)
                                .placeholder("Leave a comment"),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().absolute().right_1().bottom_1())
                                .r#type("submit")
                                .size(ButtonSize::Sm)
                                .disabled(!can_send)
                                .child("Comment"),
                        ),
                ),
        )
    }
}
