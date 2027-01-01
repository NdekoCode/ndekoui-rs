use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ListFilterIcon, PlusIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuTrigger,
};
use crate::components::ui::empty_state::EmptyState;

use super::parts::cells::{
    cell_look, cell_view, grid_card_look, head_look, hint_look, row_look, toolbar_look,
};
use super::parts::orders::{
    COLUMNS, Column, ORDERS, OWNERS, Order, REGIONS, STATUSES, amount_text, text_of, total_of,
};

const FIELDS: [Column; 4] = [
    Column::Status,
    Column::Region,
    Column::Owner,
    Column::Amount,
];

const BANDS: [&str; 3] = ["Under $2,000", "$2,000 to $5,000", "Over $5,000"];

fn chip_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().border)
        .bg(theme().card)
        .flex()
        .h_7()
        .max_w_full()
        .items_stretch()
        .overflow_hidden()
        .rounded_full()
        .text_xs()
        .line_height(rems(1.0))
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .starting(|look| look.scale(0.95).opacity(0.0))
}

fn chip_part_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .px_2()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.bg(theme().foreground.opacity(0.1)))
}

#[derive(Clone, Debug, PartialEq)]
struct Filter {
    column: Column,
    is_excluding: bool,
    values: Vec<&'static str>,
}

fn first_filters() -> Vec<Filter> {
    vec![Filter {
        column: Column::Status,
        is_excluding: false,
        values: vec!["Packed", "Shipped"],
    }]
}

fn options_of(column: Column) -> Vec<&'static str> {
    match column {
        Column::Status => STATUSES.into_iter().map(|status| status.label()).collect(),
        Column::Region => REGIONS.to_vec(),
        Column::Owner => OWNERS.to_vec(),
        _ => BANDS.to_vec(),
    }
}

fn band_of(amount: u32) -> &'static str {
    match amount {
        0..2000 => BANDS[0],
        2000..=5000 => BANDS[1],
        _ => BANDS[2],
    }
}

fn value_of(order: &Order, column: Column) -> String {
    if column == Column::Amount {
        return band_of(order.amount).to_string();
    }
    text_of(order, column)
}

fn keeps(filter: &Filter, order: &Order) -> bool {
    if filter.values.is_empty() {
        return true;
    }
    let value = value_of(order, filter.column);
    let is_among = filter.values.iter().any(|wanted| *wanted == value);
    is_among != filter.is_excluding
}

fn kept_orders(filters: &[Filter]) -> Vec<Order> {
    let kept = ORDERS
        .into_iter()
        .filter(|order| filters.iter().all(|filter| keeps(filter, order)));
    kept.collect()
}

fn unused_fields(filters: &[Filter]) -> Vec<Column> {
    let used: Vec<Column> = filters.iter().map(|filter| filter.column).collect();
    let unused = FIELDS.into_iter().filter(|column| !used.contains(column));
    unused.collect()
}

fn find_filter(filters: &mut [Filter], column: Column) -> Option<&mut Filter> {
    filters.iter_mut().find(|filter| filter.column == column)
}

fn add_filter(filters: &mut Vec<Filter>, column: Column) {
    filters.push(Filter {
        column,
        is_excluding: false,
        values: vec![options_of(column)[0]],
    });
}

fn flip_filter(filters: &mut [Filter], column: Column) {
    if let Some(filter) = find_filter(filters, column) {
        filter.is_excluding = !filter.is_excluding;
    }
}

fn toggle_value(filters: &mut [Filter], column: Column, value: &'static str) {
    let Some(filter) = find_filter(filters, column) else {
        return;
    };
    if filter.values.contains(&value) {
        filter.values.retain(|kept| *kept != value);
        return;
    }
    filter.values.push(value);
}

fn drop_filter(filters: &mut Vec<Filter>, column: Column) {
    filters.retain(|filter| filter.column != column);
}

fn verb_of(filter: &Filter) -> &'static str {
    if filter.is_excluding {
        return "is not";
    }
    "is"
}

fn values_text_of(filter: &Filter) -> String {
    match filter.values.as_slice() {
        [] => "any".to_string(),
        [only] => (*only).to_string(),
        [first, second] => format!("{first} or {second}"),
        [first, rest @ ..] => format!("{first} and {} more", rest.len()),
    }
}

fn result_text_of(orders: &[Order]) -> String {
    let count = count_of(orders.len(), "order", None);
    let total = amount_text(total_of(orders));
    format!("{count}, {total}")
}

fn chip_view(filter: Filter, filters: Signal<Vec<Filter>>) -> AnyElement {
    let column = filter.column;
    let label = column.label();
    div()
        .id(label)
        .look(chip_look())
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .flex()
                        .items_center()
                        .pl_3()
                        .pr_1(),
                )
                .child(label),
        )
        .child(
            html::button()
                .look(cn([
                    chip_part_look(),
                    Look::new().text_color(theme().muted_foreground).px_1p5(),
                ]))
                .aria_label(format!("{label} {}, switch", verb_of(&filter)))
                .on_click({
                    let column = column.clone();
                    let filters = filters.clone();
                    move |_| flip_filter(&mut filters.write(), column)
                })
                .child(verb_of(&filter)),
        )
        .child(
            DropdownMenu::new()
                .child(
                    DropdownMenuTrigger::new()
                        .look(cn([
                            chip_part_look(),
                            Look::new().font_weight(FontWeight::MEDIUM),
                        ]))
                        .aria_label(format!("Values for {label}"))
                        .child(
                            div()
                                .look(Look::new().truncate())
                                .child(values_text_of(&filter)),
                        ),
                )
                .child(
                    DropdownMenuContent::new().children(options_of(column).into_iter().map(
                        |value| {
                            DropdownMenuCheckboxItem::new()
                                .key(value)
                                .checked(filter.values.contains(&value))
                                .on_checked_change({
                                    let column = column.clone();
                                    let filters = filters.clone();
                                    let value = value;
                                    move |_| toggle_value(&mut filters.write(), column, value)
                                })
                                .child(value)
                        },
                    )),
                ),
        )
        .child(
            html::button()
                .look(cn([
                    chip_part_look(),
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .pr_2p5()
                        .pl_1p5()
                        .hover(|look| look.text_color(theme().foreground))
                        .svg_look(|look| look.size_3()),
                ]))
                .aria_label(format!("Remove the {label} filter"))
                .on_click(move |_| drop_filter(&mut filters.write(), column))
                .child(XIcon::new()),
        )
        .into_any_element()
}

fn order_row(order: Order) -> AnyElement {
    html::table_row()
        .key(order.id.to_string())
        .look(row_look())
        .children(COLUMNS.into_iter().map(|column| {
            html::table_cell()
                .key(column.label())
                .look(cn([cell_look(), column.align_look()]))
                .child(cell_view(order, column))
        }))
        .into_any_element()
}

pub struct DataGrid07 {
    key: Key,
}

component!(DataGrid07);
ndekoui_gpui::default_new!(DataGrid07);

#[allow(dead_code)]
impl DataGrid07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DataGrid07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let filters = use_signal(window, cx, first_filters);
        let orders = kept_orders(&filters.read());
        let unused = unused_fields(&filters.read());
        let has_filters = !filters.read().is_empty();
        div()
            .look(cn([grid_card_look(), Look::new().max_w(rems(56.0))]))
            .role(Role::Region)
            .aria_label("Orders with filters")
            .child(
                div()
                    .look(toolbar_look())
                    .when(has_filters, |parent| {
                        parent.child(
                            html::tag()
                                .look(Look::new().flex().flex_wrap().items_center().gap_2())
                                .role(Role::List)
                                .aria_label("Filters")
                                .children(
                                    filters()
                                        .into_iter()
                                        .map(|filter| chip_view(filter, filters)),
                                ),
                        )
                    })
                    .when(!unused.is_empty(), |parent| {
                        parent.child(
                            DropdownMenu::new()
                                .child(
                                    DropdownMenuTrigger::new()
                                        .look(button_variants(ButtonVariant::Ghost, ButtonSize::Sm))
                                        .child(PlusIcon::new())
                                        .child("Add filter"),
                                )
                                .child(DropdownMenuContent::new().children(
                                    unused.into_iter().map(|column| {
                                        DropdownMenuItem::new()
                                            .key(column.label())
                                            .on_click({
                                                let column = column.clone();
                                                let filters = filters.clone();
                                                move |_| add_filter(&mut filters.write(), column)
                                            })
                                            .child(column.label())
                                    }),
                                )),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().ml_auto().flex().items_center().gap_1())
                            .child(
                                div()
                                    .look(cn([hint_look(), Look::new().tabular()]))
                                    .role(Role::Status)
                                    .child(result_text_of(&orders)),
                            )
                            .when(has_filters, |parent| {
                                parent.child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click({
                                            let filters = filters.clone();
                                            move |_| filters.set(Vec::new())
                                        })
                                        .child("Clear all"),
                                )
                            }),
                    ),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .min_h_80()
                            .overflow_x_scroll()
                            .focus_visible(|look| {
                                look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset()
                            }),
                    )
                    .role(Role::Group)
                    .tabindex(0)
                    .aria_label("Orders")
                    .child(
                        html::table()
                            .look(Look::new().w_full().min_w(rems(42.0)))
                            .child(html::table_part().child(html::table_row().children(
                                COLUMNS.into_iter().map(|column| {
                                    html::table_cell()
                                        .key(column.label())
                                        .look(cn([head_look(), column.align_look()]))
                                        .child(column.label())
                                }),
                            )))
                            .child(
                                html::table_part()
                                    .children(orders.iter().map(|order| order_row(*order))),
                            ),
                    )
                    .when(orders.is_empty(), |parent| {
                        parent.child(
                            EmptyState::new()
                                .title("No order matches")
                                .description(
                                    "Loosen one of the filters above, or start again without any.",
                                )
                                .icon(ListFilterIcon::new().into_any_element())
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Outline)
                                        .on_click(move |_| filters.set(Vec::new()))
                                        .child("Clear filters"),
                                ),
                        )
                    }),
            )
    }
}
