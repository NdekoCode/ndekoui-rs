use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{format_cost, format_duration, format_tokens};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{FieldId, MeasureId, value_brand_of};
use super::pivot::{
    Aggregation, PivotCell, PivotRow, PivotTable, ValueSpec, WellId, value_label_of,
};
use super::session::PivotAction;

const HEAT_LOOK: [fn() -> Look; 4] = [
    || {
        Look::new()
            .bg(theme().chart_4.opacity(0.45))
            .dark(|look| look.bg(theme().chart_4.opacity(0.1)))
    },
    || {
        Look::new()
            .bg(theme().chart_3.opacity(0.55))
            .dark(|look| look.bg(theme().chart_3.opacity(0.15)))
    },
    || {
        Look::new()
            .bg(theme().chart_2.opacity(0.55))
            .dark(|look| look.bg(theme().chart_2.opacity(0.25)))
    },
    || {
        Look::new()
            .bg(theme().chart_1.opacity(0.55))
            .dark(|look| look.bg(theme().chart_1.opacity(0.35)))
    },
];

const COUNT_FORMAT: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

fn surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn head_cell_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .h_8()
        .px_2p5()
        .text_right()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
}

fn row_head_look() -> Look {
    Look::new()
        .bg(theme().card)
        .sticky()
        .left_0()
        .z(10)
        .h_8()
        .max_w(rems(11.0))
        .pl_2p5()
        .pr_3()
        .text_left()
        .text_xs()
        .line_height(rems(1.0))
        .whitespace_nowrap()
}

fn figure_look() -> Look {
    Look::new()
        .flex()
        .h_7()
        .min_w(rems(3.5))
        .items_center()
        .justify_end()
        .rounded(px(5.0))
        .px_2()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
        .transition(Moves::COLORS, 300, Curve::Default)
}

fn group_button_look() -> Look {
    Look::new()
        .ml_neg_1p5()
        .flex()
        .h_7()
        .max_w_full()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .pl_1()
        .pr_2()
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_3p5()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

const NEEDS_FIGURE_LINE: &str =
    "The table needs a figure. Drop Runs, Cost, Tokens or Duration in Values.";

fn count_text_of(value: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &COUNT_FORMAT);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

pub fn format_value(spec: &ValueSpec, value: Option<f64>) -> String {
    let Some(value) = value else {
        return String::new();
    };
    if spec.aggregation == Aggregation::Count {
        return count_text_of(value);
    }
    match spec.measure {
        MeasureId::Cost => format_cost(value),
        MeasureId::Tokens => format_tokens(value),
        MeasureId::Duration => format_duration(value),
        MeasureId::Runs => count_text_of(value),
    }
}

fn heat_look_of(cell: PivotCell) -> Look {
    let Some(heat) = cell.heat else {
        return Look::new();
    };
    let look = HEAT_LOOK.get(heat);
    (look.copied().unwrap_or(Look::new))()
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(90.0);
    }
    Look::new().rotate(0.0)
}

fn indent_of(depth: usize) -> Look {
    if depth > 0 {
        return Look::new().pl_9();
    }
    Look::new()
}

fn pressed_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new().scale(0.97).bg(theme().foreground.opacity(0.07));
    }
    Look::new()
}

fn strong_of(is_strong: bool) -> Look {
    if is_strong {
        return Look::new().font_weight(FontWeight::MEDIUM);
    }
    Look::new()
}

fn plain_of(is_group: bool) -> Look {
    if is_group {
        return Look::new();
    }
    Look::new().font_weight(FontWeight::NORMAL)
}

fn figure_text_of(cell: PivotCell, spec: Option<ValueSpec>) -> String {
    let Some(spec) = spec else {
        return String::new();
    };
    format_value(&spec, cell.value)
}

fn is_group_pressed(pressed: Option<&'static str>, key: &str) -> bool {
    let press_key = format!("group-{key}");
    pressed == Some(press_key.as_str())
}

fn cycled_spec_of(values: &[ValueSpec], index: usize) -> Option<ValueSpec> {
    let count = values.len();
    if count == 0 {
        return None;
    }
    values.get(index % count).copied()
}

struct ValueLabel {
    key: Key,
    label: &'static str,
}

component!(ValueLabel);

impl ValueLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for ValueLabel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, .. } = self;

        let brand = value_brand_of(label);

        div()
            .look(Look::new().flex().min_w_0().items_center().gap_1p5())
            .when_some(brand, |parent, brand| {
                parent.child(BrandTile::new().brand(brand).size(BrandTileSize::Sm))
            })
            .child(div().look(Look::new().truncate()).child(label))
    }
}

struct FigureCell {
    key: Key,
    cell: PivotCell,
    spec: Option<ValueSpec>,
    is_strong: bool,
}

component!(FigureCell);

impl FigureCell {
    #[track_caller]
    pub fn new(cell: PivotCell) -> Self {
        Self {
            key: Key::here(),
            cell,
            spec: None,
            is_strong: false,
        }
    }

    pub fn spec(mut self, spec: Option<ValueSpec>) -> Self {
        self.spec = spec;
        self
    }

    pub fn is_strong(mut self, is_strong: bool) -> Self {
        self.is_strong = is_strong;
        self
    }
}

impl RenderOnce for FigureCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            cell,
            spec,
            is_strong,
            ..
        } = self;

        let text = figure_text_of(cell, spec);
        let is_empty = cell.value.is_none();
        let look = cn([figure_look(), heat_look_of(cell), strong_of(is_strong)]);

        html::table_cell().look(Look::new().p_px()).child(
            div().look(look).child(text).when(is_empty, |parent| {
                parent.child(div().look(Look::new().sr_only()).child("No run"))
            }),
        )
    }
}

struct BodyRow {
    key: Key,
    row: PivotRow,
    values: Vec<ValueSpec>,
    has_columns: bool,
    is_folded: bool,
    is_pressed: bool,
    on_toggle_group: EventHandler<String>,
}

component!(BodyRow);

impl BodyRow {
    #[track_caller]
    pub fn new(row: PivotRow, values: Vec<ValueSpec>) -> Self {
        Self {
            key: Key::here(),
            row,
            values,
            has_columns: false,
            is_folded: false,
            is_pressed: false,
            on_toggle_group: Callback::new(|_| {}),
        }
    }

    pub fn has_columns(mut self, has_columns: bool) -> Self {
        self.has_columns = has_columns;
        self
    }

    pub fn is_folded(mut self, is_folded: bool) -> Self {
        self.is_folded = is_folded;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_toggle_group(mut self, on_toggle_group: impl Fn(String) + 'static) -> Self {
        self.on_toggle_group = Callback::new(on_toggle_group);
        self
    }
}

impl RenderOnce for BodyRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            row,
            values,
            has_columns,
            is_folded,
            is_pressed,
            on_toggle_group,
            ..
        } = self;

        let head_look = cn([
            row_head_look(),
            indent_of(row.depth),
            plain_of(row.is_group),
        ]);
        let button_look = cn([group_button_look(), pressed_of(is_pressed)]);
        let own_chevron_look = cn([chevron_look(), chevron_turn_of(!is_folded)]);
        let is_expanded = (!is_folded).to_string();
        let key = row.key.clone();
        let label = row.label;
        let cells = row.cells.iter().copied().enumerate();
        let totals = row.totals.iter().copied().enumerate();

        html::table_row()
            .look(
                Look::new()
                    .transition(Moves::OPACITY, 300, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .child(
                html::table_cell()
                    .look(head_look)
                    .when(row.is_group, |parent| {
                        parent.child(
                            html::button()
                                .look(button_look)
                                .aria_expanded(is_expanded == "true")
                                .on_click(move |_| on_toggle_group.call(key.clone()))
                                .child(ChevronRightIcon::new().look(own_chevron_look))
                                .child(ValueLabel::new().label(label)),
                        )
                    })
                    .when(!row.is_group, |parent| {
                        parent.child(ValueLabel::new().label(label))
                    }),
            )
            .children(cells.map(|(index, cell)| {
                FigureCell::new(cell)
                    .key(index)
                    .spec(cycled_spec_of(&values, index))
                    .is_strong(row.is_group)
            }))
            .when(has_columns, |parent| {
                parent.children(totals.map(|(index, cell)| {
                    FigureCell::new(cell)
                        .key(format!("total-{index}"))
                        .spec(values.get(index).copied())
                        .is_strong(true)
                }))
            })
    }
}

struct HeadRows {
    key: Key,
    table: PivotTable,
}

component!(HeadRows);

impl HeadRows {
    #[track_caller]
    pub fn new(table: PivotTable) -> Self {
        Self {
            key: Key::here(),
            table,
        }
    }
}

impl RenderOnce for HeadRows {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { table, .. } = self;

        let value_count = table.values.len();
        let has_value_row = table.has_columns && value_count > 1;
        let value_labels: Vec<String> = table.values.iter().map(value_label_of).collect();
        let mut row_span = 1;
        if has_value_row {
            row_span = 2;
        }
        let own_row_head_look = cn([
            row_head_look(),
            Look::new()
                .text_color(theme().muted_foreground)
                .font_weight(FontWeight::MEDIUM),
        ]);
        let total_look = cn([head_cell_look(), Look::new().text_color(theme().foreground)]);
        let value_look = cn([
            head_cell_look(),
            Look::new().font_weight(FontWeight::NORMAL),
        ]);

        html::table_part()
            .child(
                html::table_row()
                    .child(
                        html::table_cell()
                            .look(own_row_head_look)
                            .rowspan(row_span)
                            .child(table.row_header),
                    )
                    .when(!table.has_columns, |parent| {
                        parent.children(value_labels.iter().map(|label| {
                            html::table_cell()
                                .key(label.clone())
                                .look(head_cell_look())
                                .child(label.clone())
                        }))
                    })
                    .when(table.has_columns, |parent| {
                        parent
                            .children(table.column_keys.iter().map(|column_key| {
                                html::table_cell()
                                    .key(*column_key)
                                    .look(head_cell_look())
                                    .colspan(value_count)
                                    .child(*column_key)
                            }))
                            .child(
                                html::table_cell()
                                    .look(total_look)
                                    .colspan(value_count)
                                    .child("Total"),
                            )
                    }),
            )
            .when(has_value_row, |parent| {
                parent.child(
                    html::table_row()
                        .children(table.column_keys.iter().flat_map(|column_key| {
                            Roots::new().children(value_labels.iter().map(|label| {
                                html::table_cell()
                                    .key(format!("{column_key}-{label}"))
                                    .look(value_look.clone())
                                    .child(label.clone())
                            }))
                        }))
                        .children(value_labels.iter().map(|label| {
                            html::table_cell()
                                .key(format!("total-{label}"))
                                .look(value_look.clone())
                                .child(label.clone())
                        })),
                )
            })
    }
}

struct HeatLegend {
    key: Key,
}

component!(HeatLegend);

impl HeatLegend {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for HeatLegend {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .text_size(px(11.0)),
            )
            .child("Low")
            .child(
                div()
                    .look(Look::new().flex().gap_0p5())
                    .data("aria-hidden", true)
                    .children(HEAT_LOOK.into_iter().map(|heat| {
                        div().look(cn([Look::new().size_3().rounded(px(3.0)), heat()]))
                    })),
            )
            .child("High")
    }
}

pub struct PivotTableView {
    key: Key,
    table: PivotTable,
    title: String,
    collapsed: Vec<String>,
    pressed: Option<&'static str>,
    on_action: EventHandler<PivotAction>,
}

component!(PivotTableView);

#[allow(dead_code)]
impl PivotTableView {
    #[track_caller]
    pub fn new(table: PivotTable, collapsed: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            table,
            title: String::new(),
            collapsed,
            pressed: None,
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(PivotAction) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for PivotTableView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            table,
            title,
            collapsed,
            pressed,
            on_action,
            ..
        } = self;

        let has_values = !table.values.is_empty();
        let has_records = table.record_count > 0;
        let empty_look = cn([
            surface_look(),
            Look::new().flex().flex_col().items_start().gap_3().p_4(),
        ]);

        if !has_values {
            return div()
                .look(empty_look)
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_size(px(13.0)),
                        )
                        .child(NEEDS_FIGURE_LINE),
                )
                .child(
                    Button::new()
                        .r#type("button")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click(move |_| {
                            on_action.call(PivotAction::Placed {
                                field: FieldId::Measure(MeasureId::Runs),
                                well: WellId::Values,
                                is_drop: false,
                            })
                        })
                        .child("Count the runs"),
                )
                .into_any_element();
        }

        if !has_records {
            return div()
                .look(empty_look)
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_size(px(13.0)),
                        )
                        .child("No run matches these filters"),
                )
                .child(
                    Button::new()
                        .r#type("button")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click(move |_| on_action.call(PivotAction::FiltersCleared))
                        .child("Remove the filters"),
                )
                .into_any_element();
        }

        let frame_look = cn([
            surface_look(),
            Look::new().relative().overflow_x_scroll().p_1p5(),
        ]);
        let total_look = cn([row_head_look(), Look::new().font_weight(FontWeight::MEDIUM)]);
        let grand_cells = table.grand_cells.iter().copied().enumerate();
        let grand_totals = table.grand_totals.iter().copied().enumerate();

        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div().look(frame_look).child(
                    html::table()
                        .look(Look::new().w_full())
                        .child(html::caption().look(Look::new().sr_only()).child(title))
                        .child(HeadRows::new(table.clone()))
                        .child(html::table_part().children(table.rows.iter().map(|row| {
                            BodyRow::new(row.clone(), table.values.clone())
                                .key(row.key.clone())
                                .has_columns(table.has_columns)
                                .is_folded(collapsed.contains(&row.key))
                                .is_pressed(is_group_pressed(pressed, &row.key))
                                .on_toggle_group({
                                    let on_action = on_action.clone();
                                    move |key: String| {
                                        on_action.call(PivotAction::GroupToggled(key))
                                    }
                                })
                        })))
                        .child(
                            html::table_part().child(
                                html::table_row()
                                    .child(html::table_cell().look(total_look).child("Total"))
                                    .children(grand_cells.map(|(index, cell)| {
                                        FigureCell::new(cell)
                                            .key(index)
                                            .spec(cycled_spec_of(&table.values, index))
                                            .is_strong(true)
                                    }))
                                    .when(table.has_columns, |parent| {
                                        parent.children(grand_totals.map(|(index, cell)| {
                                            FigureCell::new(cell)
                                                .key(format!("total-{index}"))
                                                .spec(table.values.get(index).copied())
                                                .is_strong(true)
                                        }))
                                    }),
                            ),
                        ),
                ),
            )
            .child(HeatLegend::new())
            .into_any_element()
    }
}
