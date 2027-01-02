use gpui::Role;
use ndekoui_gpui::icons::HandIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

use super::model::{Approval, Desk};

pub struct ApprovalCard {
    key: Key,
    approval: Approval,
    desk: Signal<Desk>,
}

component!(ApprovalCard);

#[allow(dead_code)]
impl ApprovalCard {
    #[track_caller]
    pub fn new(approval: Approval, desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            approval,
            desk,
        }
    }
}

impl RenderOnce for ApprovalCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { approval, desk, .. } = self;

        let desk = desk;
        div()
            .look(
                Look::new()
                    .bg(theme().warning.opacity(0.1))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
                    .motion_reduce(|look| look.no_transition())
                    .starting(|look| look.translate_y(rems(0.5)).opacity(0.0)),
            )
            .role(Role::Region)
            .aria_label("Your answer is needed")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        HandIcon::new().look(
                            Look::new()
                                .text_color(theme().warning_foreground)
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(approval.title),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .role(Role::List)
                    .children(approval.details.iter().map(|detail| {
                        div()
                            .id(*detail)
                            .look(Look::new().truncate().text_size(px(13.0)))
                            .child(*detail)
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_2())
                    .child(
                        Button::new()
                            .aria_keyshortcuts("A")
                            .on_click({
                                let desk = desk.clone();
                                move |_| desk.write().allow()
                            })
                            .child(approval.yes),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .aria_keyshortcuts("S")
                            .on_click(move |_| desk.write().refuse())
                            .child("Skip this step"),
                    ),
            )
    }
}
