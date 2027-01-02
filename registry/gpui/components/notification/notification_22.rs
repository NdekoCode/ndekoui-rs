use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::{ToastId, ToastOptions};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

fn text_action_look() -> Look {
    Look::new()
        .h_auto()
        .px_0()
        .text_size(px(13.0))
        .line_height(rems(1.25))
}

struct MessageSentToast {
    key: Key,
    toast_id: ToastId,
}

component!(MessageSentToast);

impl MessageSentToast {
    #[track_caller]
    pub fn new(toast_id: ToastId) -> Self {
        Self {
            key: Key::here(),
            toast_id,
        }
    }
}

impl RenderOnce for MessageSentToast {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { toast_id, .. } = self;

        let undo_id = toast_id.clone();
        let undo = move |_| {
            toast::dismiss(undo_id.clone());
        };
        let close = move |_| {
            toast::dismiss(toast_id.clone());
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .items_center()
                    .gap_3()
                    .font_weight(FontWeight::NORMAL),
            )
            .child(
                StatusOrb::new()
                    .tone(StatusOrbTone::Success)
                    .size(StatusOrbSize::Sm),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_grow_1()
                            .items_center()
                            .justify_between()
                            .gap_4(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25)),
                            )
                            .child("Message sent"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .whitespace_nowrap(),
                            )
                            .child(
                                Button::new()
                                    .look(text_action_look())
                                    .variant(ButtonVariant::Link)
                                    .size(ButtonSize::Sm)
                                    .child("View"),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .data("aria-hidden", true)
                                    .child("·"),
                            )
                            .child(
                                Button::new()
                                    .look(text_action_look())
                                    .variant(ButtonVariant::Link)
                                    .size(ButtonSize::Sm)
                                    .on_click(undo)
                                    .child("Undo"),
                            ),
                    ),
            )
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .my_neg_1()
                            .mr_neg_1p5(),
                    )
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Dismiss notification")
                    .on_click(close)
                    .child(XIcon::new()),
            )
    }
}

fn render_message_sent(toast_id: ToastId) -> AnyElement {
    MessageSentToast::new(toast_id).into_any_element()
}

fn show_message_sent() {
    toast::custom(render_message_sent, ToastOptions::new());
}

pub struct Notification22 {
    key: Key,
}

component!(Notification22);
ndekoui_gpui::default_new!(Notification22);

#[allow(dead_code)]
impl Notification22 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notification22 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Button::new()
            .variant(ButtonVariant::Outline)
            .on_click(move |_| show_message_sent())
            .child("Show custom toast")
    }
}
