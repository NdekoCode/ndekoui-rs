use ndekoui_gpui::icons::ArrowUpIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_solid_of;

fn field_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .h_10()
        .items_center()
        .gap_2()
        .rounded(theme().radius_xl)
        .pl_3p5()
        .pr_1p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
}

fn line_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .truncate()
        .text_size(px(13.0))
        .line_height(rems(1.25))
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .when_data("sent=true", |look| {
            look.translate_y(rems(-0.5)).opacity(0.0)
        })
}

fn send_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::MOVE | Moves::COLORS, 150, Curve::OutStrong)
}

pub struct PromptField {
    key: Key,
    typed: String,
    is_typing: bool,
    is_sending: bool,
    is_sent: bool,
    line_key: usize,
}

component!(PromptField);
ndekoui_gpui::default_new!(PromptField);

#[allow(dead_code)]
impl PromptField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            typed: String::new(),
            is_typing: false,
            is_sending: false,
            is_sent: false,
            line_key: 0,
        }
    }

    pub fn typed(mut self, typed: impl Into<String>) -> Self {
        self.typed = typed.into();
        self
    }

    pub fn is_typing(mut self, is_typing: bool) -> Self {
        self.is_typing = is_typing;
        self
    }

    pub fn is_sending(mut self, is_sending: bool) -> Self {
        self.is_sending = is_sending;
        self
    }

    pub fn is_sent(mut self, is_sent: bool) -> Self {
        self.is_sent = is_sent;
        self
    }

    pub fn line_key(mut self, line_key: usize) -> Self {
        self.line_key = line_key;
        self
    }
}

impl RenderOnce for PromptField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            typed,
            is_typing,
            is_sending,
            is_sent,
            line_key,
            ..
        } = self;

        let pressed = pressed_solid_of(is_sending);
        let own_send_look = cn([send_look(), pressed]);
        let lines = std::iter::once(line_key);
        div()
            .look(field_look())
            .children(lines.map(|key| {
                div()
                    .id(key)
                    .look(line_look())
                    .data("sent=true", is_sent)
                    .child(typed.clone())
                    .when(is_typing, |parent| {
                        parent.child(
                            div().look(
                                Look::new()
                                    .bg(theme().foreground)
                                    .ml_px()
                                    .block()
                                    .h_4()
                                    .w_px(),
                            ),
                        )
                    })
            }))
            .child(
                div()
                    .look(own_send_look)
                    .child(ArrowUpIcon::new().look(Look::new().size_4())),
            )
    }
}
