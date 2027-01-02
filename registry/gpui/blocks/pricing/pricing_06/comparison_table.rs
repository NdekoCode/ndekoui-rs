use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::{fade_presence, row_presence_of};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::wash::Wash;

use super::cell_mark::CellMark;
use super::comparison::{action_variant_of, format_price, visible_rows_of};
use super::data::{Cell, GROUPS, Group, PLANS, Plan, Row};
use super::differences_switch::DifferencesSwitch;

fn featured_band_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.03))
        .dark(|look| look.bg(theme().primary.opacity(0.05)))
}

fn head_cell_look() -> Look {
    Look::new()
        .bg(theme().background)
        .sticky()
        .top_0()
        .z(10)
        .flex()
        .p_0()
        .text_left()
        .font_weight(FontWeight::NORMAL)
        .shadow_css(&[BoxShadow::new(px(0.0), -theme().hairline, theme().border).inset()])
}

const TITLE_KEY: &str = "title";

#[derive(Clone, Copy, PartialEq)]
enum Line {
    Title,
    Feature(&'static Row),
}

fn band_of(plan: &Plan) -> Look {
    if plan.is_featured {
        return featured_band_look();
    }
    Look::new()
}

fn band_look_of(plan: &Plan) -> Look {
    let band = band_of(plan);
    cn([Look::new().p_0(), band])
}

fn line_key_of(line: &Line) -> &'static str {
    match line {
        Line::Title => TITLE_KEY,
        Line::Feature(row) => row.id,
    }
}

fn lines_of(group: &'static Group, is_only_differences: bool) -> Vec<Line> {
    let rows = visible_rows_of(group, is_only_differences);
    let mut lines = Vec::new();
    if !rows.is_empty() {
        lines.push(Line::Title);
    }
    for row in rows {
        lines.push(Line::Feature(row));
    }
    lines
}

struct PlanHead {
    key: Key,
    plan: &'static Plan,
}

component!(PlanHead);

impl PlanHead {
    #[track_caller]
    pub fn new(plan: &'static Plan) -> Self {
        Self {
            key: Key::here(),
            plan,
        }
    }
}

impl RenderOnce for PlanHead {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { plan, .. } = self;

        let price = format_price(plan.price);
        let band = band_of(plan);
        let look = cn([
            Look::new()
                .relative()
                .flex()
                .w_full()
                .flex_col()
                .gap_3()
                .rounded_t(theme().radius_xl)
                .p_4(),
            band,
        ]);
        html::table_cell().look(head_cell_look()).child(
            div()
                .look(look)
                .when(plan.is_featured, |parent| parent.child(Wash::new()))
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_sm()
                                .line_height(rems(1.25))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(plan.name),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_wrap().items_baseline().gap_x_1p5())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_2xl()
                                        .line_height(rems(2.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .tabular(),
                                )
                                .child(price),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(plan.price_note),
                        ),
                )
                .child(
                    Button::new()
                        .look(Look::new().self_start())
                        .size(ButtonSize::Sm)
                        .variant(action_variant_of(plan))
                        .href("#")
                        .child(plan.action),
                ),
        )
    }
}

struct GroupHead {
    key: Key,
    group: &'static Group,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(GroupHead);

impl GroupHead {
    #[track_caller]
    pub fn new(group: &'static Group, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            group,
            presence,
            motion,
        }
    }
}

impl RenderOnce for GroupHead {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            group,
            presence,
            motion,
            ..
        } = self;

        let row_fade = use_row_presence(window, cx, presence.clone(), fade_presence());
        let title = use_row_presence(window, cx, presence, motion);
        html::table_row()
            .look(row_fade.look())
            .child(
                html::table_cell()
                    .look(
                        Look::new()
                            .p_0()
                            .text_left()
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(
                        div()
                            .look(cn([Look::new().overflow_hidden(), title.look()]))
                            .child(
                                div()
                                    .look(
                                        Look::new().pt_7().pb_2().text_sm().line_height(rems(1.25)),
                                    )
                                    .child(group.title),
                            )
                            .carried(title),
                    ),
            )
            .children(
                PLANS
                    .iter()
                    .map(|plan| html::table_cell().key(plan.name).look(band_look_of(plan))),
            )
            .carried(row_fade)
    }
}

struct FeatureCell {
    key: Key,
    plan: &'static Plan,
    cell: Cell,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(FeatureCell);

impl FeatureCell {
    #[track_caller]
    pub fn new(
        plan: &'static Plan,
        cell: Cell,
        presence: PresenceRow,
        motion: PresenceMotion,
    ) -> Self {
        Self {
            key: Key::here(),
            plan,
            cell,
            presence,
            motion,
        }
    }
}

impl RenderOnce for FeatureCell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            plan,
            cell,
            presence,
            motion,
            ..
        } = self;

        let fold = use_row_presence(window, cx, presence, motion);
        html::table_cell().look(band_look_of(plan)).child(
            div()
                .look(cn([Look::new().overflow_hidden(), fold.look()]))
                .child(
                    div()
                        .look(Look::new().px_4().py_3())
                        .child(CellMark::new(cell)),
                )
                .carried(fold),
        )
    }
}

struct FeatureRow {
    key: Key,
    row: &'static Row,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(FeatureRow);

impl FeatureRow {
    #[track_caller]
    pub fn new(row: &'static Row, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            row,
            presence,
            motion,
        }
    }
}

impl RenderOnce for FeatureRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            row,
            presence,
            motion,
            ..
        } = self;

        let row_fade = use_row_presence(window, cx, presence.clone(), fade_presence());
        let feature = use_row_presence(window, cx, presence.clone(), motion);
        html::table_row()
            .look(cn([
                Look::new().hairline_b().border_color(theme().border),
                row_fade.look(),
            ]))
            .child(
                html::table_cell()
                    .look(
                        Look::new()
                            .p_0()
                            .text_left()
                            .font_weight(FontWeight::NORMAL),
                    )
                    .child(
                        div()
                            .look(cn([Look::new().overflow_hidden(), feature.look()]))
                            .child(div().look(Look::new().py_3().pr_4()).child(row.feature))
                            .carried(feature),
                    ),
            )
            .children(PLANS.iter().map(|plan| {
                FeatureCell::new(plan, row.cells.of(plan.id), presence.clone(), motion)
                    .key(plan.name)
            }))
            .carried(row_fade)
    }
}

struct TableLine {
    key: Key,
    group: &'static Group,
    line: Line,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(TableLine);

impl TableLine {
    #[track_caller]
    pub fn new(
        group: &'static Group,
        line: Line,
        presence: PresenceRow,
        motion: PresenceMotion,
    ) -> Self {
        Self {
            key: Key::here(),
            group,
            line,
            presence,
            motion,
        }
    }
}

impl RenderOnce for TableLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            group,
            line,
            presence,
            motion,
            ..
        } = self;

        let Line::Feature(row) = line else {
            return GroupHead::new(group, presence, motion).into_any_element();
        };
        FeatureRow::new(row, presence, motion).into_any_element()
    }
}

struct GroupBody {
    key: Key,
    group: &'static Group,
    is_only_differences: bool,
    motion: PresenceMotion,
}

component!(GroupBody);

impl GroupBody {
    #[track_caller]
    pub fn new(group: &'static Group, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            group,
            is_only_differences: false,
            motion,
        }
    }

    pub fn is_only_differences(mut self, is_only_differences: bool) -> Self {
        self.is_only_differences = is_only_differences;
        self
    }
}

impl RenderOnce for GroupBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            group,
            is_only_differences,
            motion,
            ..
        } = self;

        let lines = lines_of(group, is_only_differences);
        let list = use_presence_list(window, cx, &lines, line_key_of, PresenceMode::Sync);
        let rows = list.rows();
        html::table_part().children(
            rows.into_iter()
                .map(|line| TableLine::new(group, line.item, line.presence, motion).key(line.key)),
        )
    }
}

pub struct ComparisonTable {
    key: Key,
    is_only_differences: bool,
    on_only_differences_change: EventHandler<bool>,
}

component!(ComparisonTable);
ndekoui_gpui::default_new!(ComparisonTable);

#[allow(dead_code)]
impl ComparisonTable {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_only_differences: false,
            on_only_differences_change: Callback::new(|_| {}),
        }
    }

    pub fn is_only_differences(mut self, is_only_differences: bool) -> Self {
        self.is_only_differences = is_only_differences;
        self
    }

    pub fn on_only_differences_change(
        mut self,
        on_only_differences_change: impl Fn(bool) + 'static,
    ) -> Self {
        self.on_only_differences_change = Callback::new(on_only_differences_change);
        self
    }
}

impl RenderOnce for ComparisonTable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_only_differences,
            on_only_differences_change,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        html::table()
            .data("table-fixed", true)
            .look(Look::new().w_full().text_size(px(13.0)))
            .child(
                html::caption()
                    .look(Look::new().sr_only())
                    .child("The plans of Larchwork compared feature by feature"),
            )
            .child(
                html::table_part().child(
                    html::table_row()
                        .child(
                            html::table_cell().look(head_cell_look()).child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .w_full()
                                            .flex_col()
                                            .justify_end()
                                            .gap_3()
                                            .py_4()
                                            .pr_4(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Features"),
                                    )
                                    .child(
                                        DifferencesSwitch::new()
                                            .is_on(is_only_differences)
                                            .on_change(move |event| {
                                                on_only_differences_change.call(event)
                                            }),
                                    ),
                            ),
                        )
                        .children(PLANS.iter().map(|plan| PlanHead::new(plan).key(plan.name))),
                ),
            )
            .children(GROUPS.iter().map(|group| {
                GroupBody::new(group, motion)
                    .key(group.id)
                    .is_only_differences(is_only_differences)
            }))
    }
}
