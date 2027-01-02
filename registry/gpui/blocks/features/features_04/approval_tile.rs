use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CircleDashedIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::wash::Wash;

use super::data::{APPROVAL, TILES};
use super::session::Approval;
use super::tile::Tile;

fn layer_look_of(is_active: bool) -> Look {
    if is_active {
        return Look::new()
            .opacity(1.0)
            .transition(Moves::OPACITY, 200, Curve::OutStrong)
            .transition_delay(100);
    }
    Look::new()
        .pointer_events_none()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
}

pub struct ApprovalTile {
    key: Key,
    approval: Approval,
    is_approve_pressed: bool,
    on_approve: EventHandler<()>,
    on_decline: EventHandler<()>,
}

component!(ApprovalTile);

#[allow(dead_code)]
impl ApprovalTile {
    #[track_caller]
    pub fn new(approval: Approval) -> Self {
        Self {
            key: Key::here(),
            approval,
            is_approve_pressed: false,
            on_approve: Callback::new(|_| {}),
            on_decline: Callback::new(|_| {}),
        }
    }

    pub fn is_approve_pressed(mut self, is_approve_pressed: bool) -> Self {
        self.is_approve_pressed = is_approve_pressed;
        self
    }

    pub fn on_approve(mut self, on_approve: impl Fn(()) + 'static) -> Self {
        self.on_approve = Callback::new(on_approve);
        self
    }

    pub fn on_decline(mut self, on_decline: impl Fn(()) + 'static) -> Self {
        self.on_decline = Callback::new(on_decline);
        self
    }
}

impl RenderOnce for ApprovalTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            approval,
            is_approve_pressed,
            on_approve,
            on_decline,
            ..
        } = self;

        let is_none = approval == Approval::None;
        let is_waiting = approval == Approval::Waiting;
        let is_approved = approval == Approval::Approved;
        let is_declined = approval == Approval::Declined;
        let copy = &TILES.approval;
        let inert = (!is_none).then_some(true);
        let aria_hidden = !is_none;
        let look = cn([
            Look::new()
                .text_color(theme().muted_foreground)
                .flex()
                .items_center()
                .gap_2()
                .text_size(px(13.0)),
            layer_look_of(is_none),
        ]);
        let inert_2 = (!is_waiting).then_some(true);
        let aria_hidden_2 = !is_waiting;
        let look_2 = cn([
            Look::new()
                .bg(theme().card)
                .flex()
                .flex_col()
                .gap_3()
                .rounded(theme().radius_xl)
                .p_3()
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
                .dark(|look| look.bg(theme().foreground.opacity(0.06))),
            layer_look_of(is_waiting),
        ]);
        let look_3 = pressed_solid_of(is_approve_pressed);
        let inert_3 = (!is_approved).then_some(true);
        let aria_hidden_3 = !is_approved;
        let look_4 = cn([
            Look::new()
                .flex()
                .items_center()
                .gap_2()
                .text_size(px(13.0)),
            layer_look_of(is_approved),
        ]);
        let inert_4 = (!is_declined).then_some(true);
        let aria_hidden_4 = !is_declined;
        let look_5 = cn([
            Look::new()
                .text_color(theme().muted_foreground)
                .flex()
                .items_center()
                .gap_2()
                .text_size(px(13.0)),
            layer_look_of(is_declined),
        ]);
        Tile::new(copy)
            .child(Wash::new().color(theme().warning).is_shown(is_waiting))
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .children_look(|look| look.col_start(1).row_start(1)),
                    )
                    .child(
                        html::tag()
                            .look(look)
                            .inert(inert.is_some())
                            .data("aria-hidden", aria_hidden)
                            .child(
                                CircleDashedIcon::new().look(Look::new().size_4().flex_shrink_0()),
                            )
                            .child("Nothing is waiting for you"),
                    )
                    .child(
                        html::tag()
                            .look(look_2)
                            .inert(inert_2.is_some())
                            .data("aria-hidden", aria_hidden_2)
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(APPROVAL.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(APPROVAL.detail),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().gap_2())
                                    .child(
                                        Button::new()
                                            .look(look_3)
                                            .size(ButtonSize::Sm)
                                            .on_click(move |_| on_approve.call(()))
                                            .child("Approve"),
                                    )
                                    .child(
                                        Button::new()
                                            .size(ButtonSize::Sm)
                                            .variant(ButtonVariant::Outline)
                                            .on_click(move |_| on_decline.call(()))
                                            .child("Decline"),
                                    ),
                            ),
                    )
                    .child(
                        html::tag()
                            .look(look_4)
                            .inert(inert_3.is_some())
                            .data("aria-hidden", aria_hidden_3)
                            .when(is_approved, |parent| {
                                parent.child(
                                    DrawnCheck::new()
                                        .tone(DrawnCheckTone::Success)
                                        .entrance(DrawnCheckEntrance::Draw),
                                )
                            })
                            .child("Approved, 38 matches posted"),
                    )
                    .child(
                        html::tag()
                            .look(look_5)
                            .inert(inert_4.is_some())
                            .data("aria-hidden", aria_hidden_4)
                            .child(XIcon::new().look(Look::new().size_4().flex_shrink_0()))
                            .child("Declined, the step was skipped"),
                    ),
            )
    }
}
