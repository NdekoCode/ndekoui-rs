use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::SendIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize};

use super::parts::picker::{EmojiPicker, use_picker_memory};

fn frame_look() -> Look {
    Look::new()
        .surface_raised()
        .w(rems(19.0))
        .max_w_full()
        .overflow_hidden()
        .rounded(theme().radius_xl)
}

fn composer_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .items_center()
        .gap_2()
        .rounded(theme().radius_xl)
        .py_1p5()
        .pr_1p5()
        .pl_3()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn field_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .bg(transparent_black())
        .text_base()
        .line_height(rems(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .md(|look| look.text_size(px(13.0)))
}

fn sent_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().foreground)
        .ml_auto()
        .w_fit()
        .max_w_full()
        .rounded(theme().radius_xl)
        .px_3()
        .py_2()
        .text_size(px(13.0))
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .starting(|look| look.translate_y(rems(0.25)).opacity(0.0))
}

const FIRST_TEXT: &str = "The oven is fixed ";

fn is_blank(text: &str) -> bool {
    text.trim().is_empty()
}

pub struct EmojiPicker01 {
    key: Key,
}

component!(EmojiPicker01);
ndekoui_gpui::default_new!(EmojiPicker01);

#[allow(dead_code)]
impl EmojiPicker01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EmojiPicker01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let memory = use_picker_memory(window, cx);
        let text = use_signal(window, cx, || FIRST_TEXT.to_string());
        let sent = use_signal(window, cx, || None::<String>);
        let submit = {
            let sent = sent.clone();
            let text = text.clone();
            move |_: FormEvent| {
                prevent_default();
                let current = text.peek().clone();
                if is_blank(&current) {
                    return;
                }
                sent.set(Some(current));
                text.set(String::new());
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(19.0))
                    .flex_col()
                    .gap_3(),
            )
            .role(Role::Region)
            .aria_label("Message with emoji")
            .child(
                div()
                    .look(Look::new().min_h_9())
                    .role(Role::Status)
                    .when_some(sent(), |parent, sent| {
                        parent.child(div().look(sent_look()).child(sent))
                    }),
            )
            .child(div().look(cn([frame_look(), Look::new().w_full()])).child(
                EmojiPicker::new(memory).on_pick({
                    let text = text.clone();
                    move |glyph: String| text.write().push_str(&glyph)
                }),
            ))
            .child(control::form(
                submit,
                div()
                    .look(composer_look())
                    .child(
                        html::input()
                            .look(field_look())
                            .r#type("text")
                            .aria_label("Message")
                            .placeholder("Write a message")
                            .value(text())
                            .on_input({
                                let text = text.clone();
                                move |event: FormEvent| text.set(event.value())
                            }),
                    )
                    .child(
                        Button::new()
                            .r#type("submit")
                            .size(ButtonSize::IconSm)
                            .aria_label("Send the message")
                            .disabled(is_blank(&text.read()))
                            .child(SendIcon::new()),
                    ),
            ))
    }
}
