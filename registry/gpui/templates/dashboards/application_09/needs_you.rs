use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::wash::Wash;

use super::data::{RequestId, request_of};
use super::request_row::RequestRow;
use super::session::Decision;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .flex_col()
        .rounded(theme().radius_xl)
        .pt_4()
        .pb_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn key_of_request(request_id: &RequestId) -> RequestId {
    *request_id
}

struct RequestItem {
    key: Key,
    request_id: RequestId,
    presence: PresenceRow,
    motion: PresenceMotion,
    pressed: Option<&'static str>,
    on_decide: EventHandler<(RequestId, Decision)>,
}

component!(RequestItem);

impl RequestItem {
    #[track_caller]
    pub fn new(request_id: RequestId, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            request_id,
            presence,
            motion,
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn((RequestId, Decision)) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for RequestItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            request_id,
            presence,
            motion,
            pressed,
            on_decide,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let request = request_of(request_id);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                RequestRow::new(request)
                    .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                    .on_decide(move |event| on_decide.call(event)),
            )
            .carried(presence)
    }
}

pub struct NeedsYou {
    key: Key,
    pending: Vec<RequestId>,
    pressed: Option<&'static str>,
    on_decide: EventHandler<(RequestId, Decision)>,
}

component!(NeedsYou);

#[allow(dead_code)]
impl NeedsYou {
    #[track_caller]
    pub fn new(pending: Vec<RequestId>) -> Self {
        Self {
            key: Key::here(),
            pending,
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn((RequestId, Decision)) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for NeedsYou {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            pending,
            pressed,
            on_decide,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let has_pending = !pending.is_empty();
        let list = use_presence_list(window, cx, &pending, key_of_request, PresenceMode::Sync);
        let rows = list.rows();
        html::tag()
            .look(card_look())
            .data("needs-you", true)
            .tabindex(-1)
            .child(Wash::new().color(theme().warning).is_shown(has_pending))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5().px_4().pb_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Needs you"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Agents ask here before they send, pay or delete."),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        RequestItem::new(row.item, row.presence, row_motion)
                            .key(row.key.value())
                            .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                            .on_decide({
                                let on_decide = on_decide.clone();
                                move |event| on_decide.call(event)
                            })
                    })),
            )
            .child(
                Fold::new().open(!has_pending).child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .items_center()
                                .gap_2p5()
                                .px_4()
                                .py_3()
                                .text_size(px(13.0)),
                        )
                        .child(
                            DrawnCheck::new()
                                .tone(DrawnCheckTone::Success)
                                .entrance(DrawnCheckEntrance::DrawInView),
                        )
                        .child("Nothing waits on you."),
                ),
            )
    }
}
