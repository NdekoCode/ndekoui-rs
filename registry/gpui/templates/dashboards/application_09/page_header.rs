use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::replay_button::ReplayButton;

use super::data::PAGE;

pub struct PageHeader {
    key: Key,
    workspace_name: &'static str,
    has_requests: bool,
    can_replay: bool,
    on_replay: EventHandler<()>,
    on_review: EventHandler<()>,
}

component!(PageHeader);
ndekoui_gpui::default_new!(PageHeader);

#[allow(dead_code)]
impl PageHeader {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            workspace_name: "",
            has_requests: false,
            can_replay: false,
            on_replay: Callback::new(|_| {}),
            on_review: Callback::new(|_| {}),
        }
    }

    pub fn workspace_name(mut self, workspace_name: &'static str) -> Self {
        self.workspace_name = workspace_name;
        self
    }

    pub fn has_requests(mut self, has_requests: bool) -> Self {
        self.has_requests = has_requests;
        self
    }

    pub fn can_replay(mut self, can_replay: bool) -> Self {
        self.can_replay = can_replay;
        self
    }

    pub fn on_replay(mut self, on_replay: impl Fn(()) + 'static) -> Self {
        self.on_replay = Callback::new(on_replay);
        self
    }

    pub fn on_review(mut self, on_review: impl Fn(()) + 'static) -> Self {
        self.on_review = Callback::new(on_review);
        self
    }
}

impl RenderOnce for PageHeader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            workspace_name,
            has_requests,
            can_replay,
            on_replay,
            on_review,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .gap_y_2(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_basis(rems(12.0))
                            .flex_col()
                            .gap_0p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_lg()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child(PAGE.title),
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
                            .child(format!("{workspace_name}, {}", PAGE.meta)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        Badge::new()
                            .variant(BadgeVariant::Secondary)
                            .child(PAGE.note),
                    )
                    .child(
                        ReplayButton::new()
                            .is_shown(can_replay)
                            .on_replay(move |event| on_replay.call(event))
                            .label("Replay"),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .disabled(!has_requests)
                            .on_click(move |_| on_review.call(()))
                            .child("Review requests"),
                    ),
            )
    }
}
