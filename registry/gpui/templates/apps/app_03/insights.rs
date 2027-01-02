use gpui::{Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ClockIcon, ListChecksIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::skeleton::Skeleton;

use super::data::{Point, SPEAKERS};
use super::model::{Action, Phase, clock_of};
use super::store::{Store, act};

fn point_look() -> Look {
    Look::new()
        .group("point")
        .flex()
        .w_full()
        .cursor_pointer()
        .flex_col()
        .gap_1()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn action_tone_of(is_done: bool) -> Look {
    if is_done {
        return Look::new()
            .text_color(theme().muted_foreground)
            .line_through()
            .text_decoration_color(theme().foreground.opacity(0.3));
    }
    Look::new().text_color(theme().foreground)
}

struct PointRow {
    key: Key,
    store: Store,
    point: Point,
}

component!(PointRow);

impl PointRow {
    #[track_caller]
    pub fn new(store: Store, point: Point) -> Self {
        Self {
            key: Key::here(),
            store,
            point,
        }
    }
}

impl RenderOnce for PointRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, point, .. } = self;

        div().child(
            html::button()
                .look(point_look())
                .on_click({
                    let point = point.clone();
                    move |_| act(store, |recorder| recorder.focus_moment(point.at))
                })
                .child(
                    div()
                        .look(Look::new().text_size(px(13.0)).line_height(rems(1.25)))
                        .child(point.text),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .items_center()
                                .gap_1()
                                .text_xs()
                                .line_height(rems(1.0))
                                .tabular()
                                .transition(Moves::COLORS, 150, Curve::Default)
                                .group_hover("point", |look| look.text_color(theme().primary_ink)),
                        )
                        .child(ClockIcon::new().look(Look::new().size_3()))
                        .child(format!("Said at {}", clock_of(f64::from(point.at)))),
                ),
        )
    }
}

struct ActionRow {
    key: Key,
    store: Store,
    action: Action,
}

component!(ActionRow);

impl ActionRow {
    #[track_caller]
    pub fn new(store: Store, action: Action) -> Self {
        Self {
            key: Key::here(),
            store,
            action,
        }
    }
}

impl RenderOnce for ActionRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, action, .. } = self;

        let owner = SPEAKERS[action.owner].name;
        div()
            .look(Look::new().flex().items_start().gap_2p5().px_2p5().py_2())
            .child(
                div().look(Look::new().flex().h_5().items_center()).child(
                    Checkbox::new()
                        .checked(action.is_done)
                        .aria_label(action.text)
                        .on_checked_change({
                            let action = action.clone();
                            move |_: bool| act(store, |recorder| recorder.toggle_action(action.id))
                        }),
                ),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(cn([
                                Look::new()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25))
                                    .transition(Moves::COLORS, 150, Curve::Default),
                                action_tone_of(action.is_done),
                            ]))
                            .child(action.text),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .pt_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(Avatar::new().look(Look::new().size_4()).seed(owner))
                            .child(div().look(Look::new().truncate()).child(owner)),
                    ),
            )
    }
}

struct Waiting {
    key: Key,
    is_writing: bool,
}

component!(Waiting);

impl Waiting {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_writing: false,
        }
    }

    pub fn is_writing(mut self, is_writing: bool) -> Self {
        self.is_writing = is_writing;
        self
    }
}

impl RenderOnce for Waiting {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { is_writing, .. } = self;

        if is_writing {
            return div()
                .look(Look::new().flex().flex_col().gap_3().px_2p5().py_2())
                .data("aria-hidden", true)
                .child(Skeleton::new().look(Look::new().h_3p5().w_full()))
                .child(Skeleton::new().look(Look::new().h_3p5().w_4_5()))
                .child(Skeleton::new().look(Look::new().h_3p5().w(relative(0.9167))))
                .child(Skeleton::new().look(Look::new().h_3p5().w_3_5()))
                .into_any_element();
        }
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .px_6()
                    .py(rems(3.5))
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .mb_2()
                            .size_9()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .child(ListChecksIcon::new().look(Look::new().size_4())),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("The summary comes at the end"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0))
                            .balance(),
                    )
                    .child("Finish the recording to get the main points and who does what."),
            )
            .into_any_element()
    }
}

pub struct Insights {
    key: Key,
    store: Store,
}

component!(Insights);

#[allow(dead_code)]
impl Insights {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderOnce for Insights {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, .. } = self;

        let recorder = store.read();
        let Some(meeting) = recorder.meeting() else {
            return Empty.into_any_element();
        };
        let is_writing = recorder.phase == Phase::Writing && recorder.is_live_open();
        let points = meeting.points();
        let left = count_of(meeting.open_actions(), "action", None);
        if !meeting.is_finished {
            return Waiting::new().is_writing(is_writing).into_any_element();
        }
        if points.is_empty() {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .px_2p5()
                        .py(rems(3.5))
                        .text_center()
                        .text_size(px(13.0))
                        .balance(),
                )
                .child("This recording was too short to summarize.")
                .into_any_element();
        }
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .gap_5()
                    .pb(rems(9.0))
                    .transition(Moves::OPACITY, 200, Curve::Default)
                    .at_container(px(896.0), |look| look.pb_6())
                    .starting(|look| look.opacity(0.0)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .px_2p5()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Main points"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_px())
                            .role(Role::List)
                            .children(points.into_iter().map(|point| {
                                PointRow::new(store, point).key(point.at.to_string())
                            })),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_baseline()
                                    .justify_between()
                                    .px_2p5(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child("Who does what"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(format!("{left} left")),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .flex()
                                    .flex_col()
                                    .rounded(theme().radius_xl)
                                    .py_1()
                                    .shadow_css(&[BoxShadow::new(
                                        px(0.0),
                                        px(1.0),
                                        black().opacity(0.04),
                                    )
                                    .blur_radius(px(2.0))]),
                            )
                            .role(Role::List)
                            .children(
                                meeting
                                    .actions
                                    .iter()
                                    .copied()
                                    .map(|action| ActionRow::new(store, action).key(action.id)),
                            ),
                    ),
            )
            .into_any_element()
    }
}
