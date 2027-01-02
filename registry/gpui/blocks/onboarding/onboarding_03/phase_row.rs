use gpui::Empty;
use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{
    DrawnCheck, DrawnCheckEntrance, DrawnCheckPace, DrawnCheckTone,
};

use super::data::{Phase, PhaseId};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PhaseStatus {
    Done,
    Current,
    Upcoming,
}

fn number_look() -> Look {
    Look::new()
        .flex()
        .size(px(18.0))
        .items_center()
        .justify_center()
        .rounded_full()
        .text_size(px(11.0))
        .line_height(relative(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

const fn key_of(status: PhaseStatus) -> &'static str {
    match status {
        PhaseStatus::Done => "done",
        PhaseStatus::Current => "current",
        PhaseStatus::Upcoming => "upcoming",
    }
}

fn arrival_of(has_moved: bool) -> Look {
    if has_moved {
        return Look::new()
            .transition(Moves::OPACITY, 300, Curve::Default)
            .starting(|look| look.opacity(0.0));
    }
    Look::new()
}

fn mark_view_of(status: PhaseStatus, number: usize, starts_at_rest: bool) -> AnyElement {
    match status {
        PhaseStatus::Done => DrawnCheck::new()
            .tone(DrawnCheckTone::Success)
            .entrance(DrawnCheckEntrance::Draw)
            .pace(DrawnCheckPace::Calm)
            .starts_at_rest(starts_at_rest)
            .into_any_element(),
        PhaseStatus::Current => {
            let look = cn([
                number_look(),
                Look::new()
                    .bg(theme().primary)
                    .text_color(theme().primary_foreground),
            ]);
            div()
                .look(look)
                .child(number.to_string())
                .into_any_element()
        }
        PhaseStatus::Upcoming => {
            let look = cn([
                number_look(),
                Look::new()
                    .bg(theme().foreground.opacity(0.06))
                    .text_color(theme().muted_foreground),
            ]);
            div()
                .look(look)
                .child(number.to_string())
                .into_any_element()
        }
    }
}

struct Marker {
    key: Key,
    status: PhaseStatus,
    number: usize,
}

component!(Marker);

impl Marker {
    #[track_caller]
    pub fn new(status: PhaseStatus) -> Self {
        Self {
            key: Key::here(),
            status,
            number: 0,
        }
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = number;
        self
    }
}

impl RenderOnce for Marker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { status, number, .. } = self;

        let has_rendered = use_hook(window, cx, || CopyValue::new(false));
        use_effect(window, cx, {
            let has_rendered = has_rendered.clone();
            move || has_rendered.set(true)
        });
        let starts_at_rest = !has_rendered.cloned();
        let swap_key = key_of(status);
        let mark = Drawing::new(move || mark_view_of(status, number, starts_at_rest));
        Swap::new()
            .look(Look::new().size(px(18.0)).flex_shrink_0().justify_center())
            .swap_key(swap_key)
            .content(move || mark.clone())
    }
}

pub struct PhaseRow {
    key: Key,
    phase: &'static Phase,
    number: usize,
    status: PhaseStatus,
    marker: PhaseStatus,
    summary: String,
    has_moved: bool,
    on_edit: EventHandler<PhaseId>,
    body: AnyElement,
}

component!(PhaseRow);

#[allow(dead_code)]
impl PhaseRow {
    #[track_caller]
    pub fn new(phase: &'static Phase, status: PhaseStatus, marker: PhaseStatus) -> Self {
        Self {
            key: Key::here(),
            phase,
            number: 0,
            status,
            marker,
            summary: String::new(),
            has_moved: false,
            on_edit: Callback::new(|_| {}),
            body: Empty.into_any_element(),
        }
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = number;
        self
    }

    pub fn summary(mut self, summary: impl Into<String>) -> Self {
        self.summary = summary.into();
        self
    }

    pub fn has_moved(mut self, has_moved: bool) -> Self {
        self.has_moved = has_moved;
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn(PhaseId) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }

    pub fn body(mut self, body: impl IntoElement) -> Self {
        self.body = body.into_any_element();
        self
    }
}

impl RenderOnce for PhaseRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            phase,
            number,
            status,
            marker,
            summary,
            has_moved,
            on_edit,
            body,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let is_done = status == PhaseStatus::Done;
        let is_current = status == PhaseStatus::Current;
        let is_upcoming = status == PhaseStatus::Upcoming;
        let presence = use_presence(window, cx, is_current, motion);
        let summary_look = cn([
            Look::new()
                .flex()
                .min_w_0()
                .flex_1()
                .items_baseline()
                .gap_2(),
            arrival_of(has_moved),
        ]);

        div()
            .look(Look::new().flex().flex_col())
            .child(
                div()
                    .look(Look::new().flex().min_h_10().items_center().gap_3())
                    .child(Marker::new(marker).number(number))
                    .when(is_done, |parent| {
                        parent.child(
                            div()
                                .look(summary_look)
                                .child(
                                    html::inline()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex_shrink_0()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(div().look(Look::new().sr_only()).child("Done: "))
                                        .child(phase.label),
                                )
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().truncate().text_size(px(13.0)))
                                        .child(summary),
                                ),
                        )
                    })
                    .when(is_current, |parent| {
                        parent.child(
                            html::tag()
                                .look(
                                    Look::new()
                                        .min_w_0()
                                        .flex_1()
                                        .rounded(theme().radius_sm)
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM)
                                        .balance()
                                        .focus_visible(|look| {
                                            look.ring(px(3.0), theme().ring.opacity(0.25))
                                        }),
                                )
                                .data("phase-heading", true)
                                .tabindex(-1)
                                .child(div().look(Look::new().sr_only()).child("Current step: "))
                                .child(phase.title),
                        )
                    })
                    .when(is_upcoming, |parent| {
                        parent.child(
                            html::inline()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .min_w_0()
                                        .flex_1()
                                        .truncate()
                                        .text_size(px(13.0)),
                                )
                                .child(div().look(Look::new().sr_only()).child("Upcoming: "))
                                .child(phase.title),
                        )
                    })
                    .when(is_done, |parent| {
                        parent.child(
                            Button::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .mr_neg_1p5()
                                        .flex_shrink_0(),
                                )
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .aria_label(format!("Edit {}", phase.label))
                                .on_click({
                                    let phase = phase.clone();
                                    move |_| on_edit.call(phase.id)
                                })
                                .child("Edit"),
                        )
                    }),
            )
            .when(presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new().mx_neg_1().overflow_hidden().px_1(),
                            presence.look(),
                        ]))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_col()
                                        .gap_4()
                                        .pt_0p5()
                                        .pb_4()
                                        .at_container(px(448.0), |look| look.pl(rems(1.875))),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.25)),
                                        )
                                        .child(phase.lead),
                                )
                                .child(body),
                        )
                        .carried(presence),
                )
            })
    }
}
