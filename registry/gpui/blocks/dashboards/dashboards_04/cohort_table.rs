use gpui::KeyDownEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::lib::motion_presets::spring_of;

use super::cohort_model::{
    COHORT_ROWS, Cohort, CohortCell, Selection, WEEK_AVERAGES, cell_key_of, cell_text_of,
    format_count, moved_selection, percent_of, shade_style_of, week_label_of,
};
use super::data::{DisplayMode, WEEK_COUNT};

fn sticky_header_look() -> Look {
    Look::new()
        .bg(theme().card)
        .sticky()
        .left_0()
        .z(10)
        .dark(|look| look.bg(mix(theme().foreground, theme().background, 0.03)))
}

fn cell_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_9()
        .w_full()
        .min_w_12()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .font_weight(FontWeight::MEDIUM)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
}

/// The space between the cells of the table.
fn cell_room_look() -> Look {
    Look::new().p_0p5()
}

fn ring_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().foreground)
        .ring_offset(px(1.0), theme().card)
        .pointer_events_none()
        .absolute()
        .inset_0()
        .rounded(theme().radius_md)
}

const CAPTION: &str = "Share of each weekly sign-up cohort still subscribed, week by week. Use the arrow keys to move between weeks and cohorts.";

fn tab_index_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "0";
    }
    "-1"
}

fn cell_label_of(cohort: &Cohort, cell: CohortCell) -> String {
    let week = week_label_of(cell.week);
    let percent = percent_of(cell.rate);
    let customers = format_count(cell.retained);
    format!(
        "{} cohort, {week}: {percent}% still subscribed, {customers} customers",
        cohort.label
    )
}

fn focus_cell(selection: Selection) {
    let key = cell_key_of(selection);
    page::focus_on(&format!("[data-cell=\"{key}\"]"));
}

struct SelectionRing {
    key: Key,
    marks: TravelGroup,
    transition: Transition,
}

component!(SelectionRing);

impl SelectionRing {
    #[track_caller]
    pub fn new(marks: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            marks,
            transition,
        }
    }
}

impl RenderOnce for SelectionRing {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            marks, transition, ..
        } = self;

        let ring = use_travel(window, cx, marks, transition);
        div()
            .look(ring_look())
            .data("aria-hidden", true)
            .carried(ring)
    }
}

struct WeekCell {
    key: Key,
    cohort: &'static Cohort,
    cohort_index: usize,
    week: usize,
    mode: DisplayMode,
    selection: Selection,
    marks: TravelGroup,
    ring_transition: Transition,
    on_select: EventHandler<Selection>,
    on_key_down: EventHandler<KeyDownEvent>,
}

component!(WeekCell);

impl WeekCell {
    #[track_caller]
    pub fn new(
        cohort: &'static Cohort,
        mode: DisplayMode,
        selection: Selection,
        marks: TravelGroup,
        ring_transition: Transition,
    ) -> Self {
        Self {
            key: Key::here(),
            cohort,
            cohort_index: 0,
            week: 0,
            mode,
            selection,
            marks,
            ring_transition,
            on_select: Callback::new(|_| {}),
            on_key_down: Callback::new(|_| {}),
        }
    }

    pub fn cohort_index(mut self, cohort_index: usize) -> Self {
        self.cohort_index = cohort_index;
        self
    }

    pub fn week(mut self, week: usize) -> Self {
        self.week = week;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(Selection) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn on_key_down(mut self, on_key_down: impl Fn(KeyDownEvent) + 'static) -> Self {
        self.on_key_down = Callback::new(on_key_down);
        self
    }
}

impl RenderOnce for WeekCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            cohort,
            cohort_index,
            week,
            mode,
            selection,
            marks,
            ring_transition,
            on_select,
            on_key_down,
            ..
        } = self;

        let Some(cell) = cohort.cells.get(week).copied() else {
            return html::table_cell()
                .look(cell_room_look())
                .child(
                    div()
                        .look(
                            Look::new()
                                .hairline_border()
                                .border_color(theme().foreground.opacity(0.15))
                                .block()
                                .h_9()
                                .rounded(theme().radius_md)
                                .border_dashed(),
                        )
                        .data("aria-hidden", true),
                )
                .child(div().look(Look::new().sr_only()).child("Not yet"))
                .into_any_element();
        };
        let here = Selection { cohort_index, week };
        let is_selected = selection == here;
        let tab_index = tab_index_of(is_selected);
        let label = cell_label_of(cohort, cell);
        let shade_style = shade_style_of(cell.rate);
        let cell_key = cell_key_of(here);
        let text = cell_text_of(mode, cell.rate, cell.retained);
        html::table_cell()
            .look(cell_room_look())
            .child(
                html::button()
                    .look(cn([shade_style, cell_look()]))
                    .data("cell", true)
                    .data(format!("cell={cell_key}"), true)
                    .tabindex((html::number(tab_index)) as i32)
                    .aria_pressed(is_selected)
                    .aria_label(label)
                    .on_click(move |_| on_select.call(here))
                    .on_key_down(move |event| on_key_down.call(event))
                    .when(is_selected, |parent| {
                        parent.child(SelectionRing::new(marks, ring_transition))
                    })
                    .child(div().look(Look::new().relative()).child(text)),
            )
            .into_any_element()
    }
}

struct CohortRow {
    key: Key,
    cohort: &'static Cohort,
    cohort_index: usize,
    mode: DisplayMode,
    selection: Selection,
    marks: TravelGroup,
    ring_transition: Transition,
    on_select: EventHandler<Selection>,
    on_key_down: EventHandler<KeyDownEvent>,
}

component!(CohortRow);

impl CohortRow {
    #[track_caller]
    pub fn new(
        cohort: &'static Cohort,
        mode: DisplayMode,
        selection: Selection,
        marks: TravelGroup,
        ring_transition: Transition,
    ) -> Self {
        Self {
            key: Key::here(),
            cohort,
            cohort_index: 0,
            mode,
            selection,
            marks,
            ring_transition,
            on_select: Callback::new(|_| {}),
            on_key_down: Callback::new(|_| {}),
        }
    }

    pub fn cohort_index(mut self, cohort_index: usize) -> Self {
        self.cohort_index = cohort_index;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(Selection) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn on_key_down(mut self, on_key_down: impl Fn(KeyDownEvent) + 'static) -> Self {
        self.on_key_down = Callback::new(on_key_down);
        self
    }
}

impl RenderOnce for CohortRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            cohort,
            cohort_index,
            mode,
            selection,
            marks,
            ring_transition,
            on_select,
            on_key_down,
            ..
        } = self;

        let sticky_row = cn([
            sticky_header_look(),
            Look::new()
                .pr_2()
                .text_left()
                .font_weight(FontWeight::MEDIUM),
        ]);
        let size = format_count(cohort.size);
        html::table_row()
            .child(html::table_cell().look(sticky_row).child(cohort.label))
            .child(
                html::table_cell()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .pr_2()
                            .text_right(),
                    )
                    .child(size),
            )
            .children((0..WEEK_COUNT).map(|week| {
                WeekCell::new(cohort, mode, selection, marks, ring_transition)
                    .key(week)
                    .cohort_index(cohort_index)
                    .week(week)
                    .on_select({
                        let on_select = on_select.clone();
                        move |event| on_select.call(event)
                    })
                    .on_key_down({
                        let on_key_down = on_key_down.clone();
                        move |event| on_key_down.call(event)
                    })
            }))
    }
}

pub struct CohortTable {
    key: Key,
    mode: DisplayMode,
    selection: Selection,
    on_select: EventHandler<Selection>,
}

component!(CohortTable);

#[allow(dead_code)]
impl CohortTable {
    #[track_caller]
    pub fn new(mode: DisplayMode, selection: Selection) -> Self {
        Self {
            key: Key::here(),
            mode,
            selection,
            on_select: Callback::new(|_| {}),
        }
    }

    pub fn on_select(mut self, on_select: impl Fn(Selection) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }
}

impl RenderOnce for CohortTable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            mode,
            selection,
            on_select,
            ..
        } = self;

        let marks = use_travel_group(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let ring_transition = spring_of(should_reduce_motion());
        let key_down = {
            let on_select = on_select.clone();
            let selection = selection.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                let Some(next) = moved_selection(selection, &key) else {
                    return;
                };
                prevent_default();
                if next == selection {
                    return;
                }
                on_select.call(next);
                focus_cell(next);
            }
        };
        let sticky_column = cn([
            sticky_header_look(),
            Look::new()
                .h_9()
                .pr_2()
                .text_left()
                .font_weight(FontWeight::NORMAL),
        ]);
        let sticky_footer = cn([
            sticky_header_look(),
            Look::new()
                .h_10()
                .pr_2()
                .text_left()
                .font_weight(FontWeight::NORMAL),
        ]);
        div()
            .look(Look::new().mx_neg_1().overflow_x_scroll().px_1().pb_1())
            .child(
                html::table()
                    .look(
                        Look::new()
                            .w_full()
                            .min_w(px(640.0))
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(html::caption().look(Look::new().sr_only()).child(CAPTION))
                    .child(
                        html::table_part().child(
                            html::table_row()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child(html::table_cell().look(sticky_column).child("Cohort"))
                                .child(
                                    html::table_cell()
                                        .look(
                                            Look::new()
                                                .h_9()
                                                .pr_2()
                                                .text_right()
                                                .font_weight(FontWeight::NORMAL),
                                        )
                                        .child("Customers"),
                                )
                                .children((0..WEEK_COUNT).map(|week| {
                                    html::table_cell()
                                        .key(week)
                                        .look(
                                            Look::new()
                                                .h_9()
                                                .text_center()
                                                .font_weight(FontWeight::NORMAL),
                                        )
                                        .child(format!("W{week}"))
                                        .child(
                                            div()
                                                .look(Look::new().sr_only())
                                                .child(", ")
                                                .child(week_label_of(week)),
                                        )
                                })),
                        ),
                    )
                    .child(
                        html::table_part().children(COHORT_ROWS.iter().enumerate().map(
                            |(cohort_index, cohort)| {
                                CohortRow::new(cohort, mode, selection, marks, ring_transition)
                                    .key(cohort.id)
                                    .cohort_index(cohort_index)
                                    .on_select({
                                        let on_select = on_select.clone();
                                        move |event| on_select.call(event)
                                    })
                                    .on_key_down(key_down.clone())
                            },
                        )),
                    )
                    .child(
                        html::table_part().child(
                            html::table_row()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .child(html::table_cell().look(sticky_footer).child("Average"))
                                .child(html::table_cell())
                                .children(WEEK_AVERAGES.iter().enumerate().map(
                                    |(index, average)| {
                                        html::table_cell()
                                            .key(index)
                                            .look(Look::new().h_10().text_center())
                                            .child(cell_text_of(
                                                mode,
                                                average.rate,
                                                average.customers,
                                            ))
                                    },
                                )),
                        ),
                    ),
            )
    }
}
