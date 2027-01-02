use gpui::Role;
use ndekoui_gpui::icons::{InboxIcon, UmbrellaIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chat_motion::Fold;

use super::data::{OLD_MAILS, PRODUCT_NAME, Stage};

fn window_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .max_w(rems(32.0))
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(4.0), black().opacity(0.05))
                .blur_radius(px(6.0))
                .spread_radius(px(-1.0)),
            BoxShadow::new(px(0.0), px(2.0), black().opacity(0.05))
                .blur_radius(px(4.0))
                .spread_radius(px(-2.0)),
        ])
}

fn row_look() -> Look {
    Look::new().flex().items_center().gap_3().px_4().py_3()
}

fn link_label_of(stage: Stage) -> &'static str {
    if stage == Stage::Done {
        return "Link already used";
    }
    "Choose a new password"
}

fn unread_of(stage: Stage) -> &'static str {
    if stage == Stage::Sent {
        return "1 unread";
    }
    "All read"
}

pub struct InboxWindow {
    key: Key,
    stage: Stage,
    email: String,
    on_open_link: EventHandler<()>,
}

component!(InboxWindow);

#[allow(dead_code)]
impl InboxWindow {
    #[track_caller]
    pub fn new(stage: Stage) -> Self {
        Self {
            key: Key::here(),
            stage,
            email: String::new(),
            on_open_link: Callback::new(|_| {}),
        }
    }

    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = email.into();
        self
    }

    pub fn on_open_link(mut self, on_open_link: impl Fn(()) + 'static) -> Self {
        self.on_open_link = Callback::new(on_open_link);
        self
    }
}

impl RenderOnce for InboxWindow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            stage,
            email,
            on_open_link,
            ..
        } = self;

        let has_arrived = stage > Stage::Forgot;
        let is_live = stage == Stage::Sent;
        div()
            .look(window_look())
            .role(Role::Region)
            .aria_label("Your inbox")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2().px_4().pt_4().pb_2())
                    .child(
                        InboxIcon::new()
                            .look(
                                Look::new().text_color(theme().muted_foreground).size_4(),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Inbox"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .ml_auto()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(unread_of(stage)),
                    ),
            )
            .child(
                Fold::new()
                    .open(has_arrived)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().primary.opacity(0.05))
                                    .flex()
                                    .flex_col()
                                    .gap_4()
                                    .px_4()
                                    .py_4(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_3())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .keycap_3d()
                                                    .text_color(theme().primary_ink)
                                                    .flex()
                                                    .size_9()
                                                    .flex_shrink_0()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(theme().radius_lg),
                                            )
                                            .data("aria-hidden", true)
                                            .child(UmbrellaIcon::new().look(Look::new().size_4())),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().flex_1())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::SEMIBOLD),
                                                    )
                                                    .child(PRODUCT_NAME),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .truncate()
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(format!("To {email}")),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Just now"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child("Choose a new password"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child(
                                                format!(
                                                    "You asked to reset the password of your {PRODUCT_NAME} account. If it was someone else, you can ignore this email and nothing changes."
                                                ),
                                            ),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().w_fit())
                                    .size(ButtonSize::Lg)
                                    .disabled(!is_live)
                                    .on_click(move |_| on_open_link.call(()))
                                    .child(link_label_of(stage)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .children_look(|look| {
                                look
                                    .not_last(|look| {
                                        look.border_b(theme().hairline).border_color(theme().border)
                                    })
                            }),
                    )
                    .role(Role::List)
                    .children(
                        OLD_MAILS
                            .into_iter()
                            .map(|mail| {
                                div()
                                    .id(mail.subject)
                                    .look(row_look())
                                    .child(Avatar::new().seed(mail.sender))
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().flex_1())
                                            .child(
                                                div()
                                                    .look(Look::new().truncate().text_size(px(13.0)))
                                                    .child(mail.sender),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .truncate()
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(mail.subject),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex_shrink_0()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(mail.time),
                                    )
                            }),
                    ),
            )
    }
}
