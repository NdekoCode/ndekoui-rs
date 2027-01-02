use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;
use crate::components::ui::sidebar::SidebarTrigger;

use super::data::Record;
use super::model::{Desk, count_text_of};

fn row_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .transition(
            Moves::COLORS | Moves::OPACITY | Moves::MOVE,
            200,
            Curve::Default,
        )
        .hover(|look| look.bg(theme().foreground.opacity(0.025)))
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.translate_y(rems(0.25)).opacity(0.0))
}

struct RecordRow {
    key: Key,
    record: Record,
    desk: Signal<Desk>,
}

component!(RecordRow);

impl RecordRow {
    #[track_caller]
    pub fn new(record: Record, desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            record,
            desk,
        }
    }
}

impl RenderOnce for RecordRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { record, desk, .. } = self;

        let desk = desk;
        let id = record.id;
        div()
            .look(row_look())
            .child(Avatar::new().look(Look::new().size_8()).seed(record.person))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(record.title),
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
                            .child(format!("{}, {}", record.person, record.time)),
                    ),
            )
            .when_some(record.view.step(), |parent, step| {
                parent.child(
                    Button::new()
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .aria_label(format!("{}: {}", step.label, record.title))
                        .on_click(move |_| desk.write().move_on(id))
                        .child(step.label),
                )
            })
    }
}

pub struct RecordsPage {
    key: Key,
    desk: Signal<Desk>,
}

roots!(RecordsPage);

#[allow(dead_code)]
impl RecordsPage {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderRoots for RecordsPage {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { desk, .. } = self;

        let desk = desk;
        let view = desk.read().view();
        let shown = desk.read().shown();
        let query = desk.read().query.clone();
        let has_query = !query.is_empty();
        let count = count_text_of(shown.len());
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h(rems(3.5))
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .sm(|look| look.px_4()),
                    )
                    .child(SidebarTrigger::new().label("Toggle the views"))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .truncate()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(view.label()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(count),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_3()
                            .overflow_y_scroll()
                            .px_3()
                            .pb_6()
                            .sm(|look| look.px_4()),
                    )
                    .role(Role::Main)
                    .child(
                        div()
                            .look(Look::new().relative().max_w_96())
                            .child(
                                SearchIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pointer_events_none()
                                        .absolute()
                                        .top_1_2()
                                        .left_2p5()
                                        .size_4()
                                        .translate_y(relative(-0.5)),
                                ),
                            )
                            .child(
                                Input::new()
                                    .look(Look::new().pl_8())
                                    .r#type("search")
                                    .aria_label(format!("Search in {}", view.label()))
                                    .placeholder("Search this view")
                                    .value(query)
                                    .on_value_change({
                                        let desk = desk.clone();
                                        move |text: String| desk.write().query = text
                                    }),
                            ),
                    )
                    .map(|parent| {
                        if shown.is_empty() {
                            return parent.child(
                                EmptyState::new()
                                    .title("Nothing here")
                                    .description("Items you move to this view appear in this list.")
                                    .when(has_query, |parent| {
                                        parent.child(
                                            Button::new()
                                                .variant(ButtonVariant::Outline)
                                                .on_click(move |_| desk.write().query.clear())
                                                .child("Clear the search"),
                                        )
                                    }),
                            );
                        }
                        parent.child(
                            div()
                                .look(Look::new().mx_neg_1().flex().flex_col().gap_0p5())
                                .role(Role::List)
                                .children(shown.into_iter().map(|record| {
                                    RecordRow::new(record.clone(), desk).key(record.id.to_string())
                                })),
                        )
                    }),
            )
    }
}
