use std::cmp::Ordering;

use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::parts::employees::{
    DEFAULT_COLUMN_SIZE, EMPLOYEE_COLUMNS, EMPLOYEES, Employee, EmployeeColumn, align_look_of,
    employee_cell, is_figure_column, label_of, performance_rank, status_text,
};
use super::parts::resize_handle::ResizeHandle;
use super::parts::sort_glyph::{SortDirection, SortGlyph, next_sort_of};

fn head_look() -> Look {
    Look::new()
        .relative()
        .select_none()
        .last(|look| look.descendants("div", |look| look.hidden()))
}

fn sort_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .mx_neg_2p5()
        .max_w_calc(1.0, px(20.0))
        .gap_1p5()
        .hover(|look| look.text_color(theme().foreground))
}

type Sorting = (EmployeeColumn, SortDirection);

const INITIAL_SORTING: Sorting = (EmployeeColumn::Name, SortDirection::Ascending);

fn first_sort_of(column: EmployeeColumn) -> SortDirection {
    if is_figure_column(column) {
        return SortDirection::Descending;
    }
    SortDirection::Ascending
}

fn compare_by(column: EmployeeColumn, first: &Employee, second: &Employee) -> Ordering {
    match column {
        EmployeeColumn::Name => first.name.cmp(second.name),
        EmployeeColumn::Email => first.email.cmp(second.email),
        EmployeeColumn::Location => first.location.cmp(second.location),
        EmployeeColumn::Status => status_text(first.status).cmp(status_text(second.status)),
        EmployeeColumn::Balance => first.balance.cmp(&second.balance),
        EmployeeColumn::Department => first.department.cmp(second.department),
        EmployeeColumn::Role => first.role.cmp(second.role),
        EmployeeColumn::JoinDate => first.join_date.cmp(second.join_date),
        EmployeeColumn::LastActive => first.last_active.cmp(second.last_active),
        EmployeeColumn::Performance => {
            let first_rank = performance_rank(first.performance);
            first_rank.cmp(&performance_rank(second.performance))
        }
    }
}

fn ordered_by(order: Ordering, direction: SortDirection) -> Ordering {
    if direction == SortDirection::Descending {
        return order.reverse();
    }
    order
}

fn sorted_employees(sorting: Sorting) -> Vec<&'static Employee> {
    let (column, direction) = sorting;
    let mut rows = EMPLOYEES.iter().collect::<Vec<&'static Employee>>();
    rows.sort_by(|first, second| {
        let order = compare_by(column, first, second);
        ordered_by(order, direction)
    });
    rows
}

fn direction_in(sorting: Sorting, column: EmployeeColumn) -> Option<SortDirection> {
    let (sorted_column, direction) = sorting;
    if sorted_column == column {
        return Some(direction);
    }
    None
}

fn sort_button_order_of(column: EmployeeColumn) -> Look {
    if is_figure_column(column) {
        return Look::new().flex_row_reverse();
    }
    Look::new()
}

fn width_style(size: f64) -> Look {
    Look::new().w(px(size as f32))
}

fn employee_head(
    column: EmployeeColumn,
    size: Signal<f64>,
    sorting: Signal<Sorting>,
) -> AnyElement {
    let direction = direction_in(sorting(), column);
    let toggle_sorting = {
        let column = column.clone();
        let direction = direction.clone();
        move |_| {
            let first = first_sort_of(column);
            let next = next_sort_of(direction, first, false);
            let Some(next) = next else {
                return;
            };
            sorting.set((column, next));
        }
    };
    let own_head_look = cn([head_look(), align_look_of(column)]);
    let button_look = cn([sort_button_look(), sort_button_order_of(column)]);
    TableHead::new()
        .look(cn([width_style(size()), own_head_look]))
        .colspan(1)
        .child(
            Button::new()
                .look(button_look)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(toggle_sorting)
                .child(div().look(Look::new().truncate()).child(label_of(column)))
                .child(
                    SortGlyph::new()
                        .when_some(direction, |parent, direction| parent.direction(direction)),
                ),
        )
        .child(ResizeHandle::new(size).default_size(DEFAULT_COLUMN_SIZE))
        .into_any_element()
}

pub struct Table14 {
    key: Key,
}

component!(Table14);
ndekoui_gpui::default_new!(Table14);

#[allow(dead_code)]
impl Table14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Table14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let sorting = use_signal(window, cx, || INITIAL_SORTING);
        let sizes = EMPLOYEE_COLUMNS.map(|_| use_signal(window, cx, || DEFAULT_COLUMN_SIZE));
        let mut total = 0.0;
        for size in sizes {
            total += size();
        }
        let table_width = width_style(total);
        let rows = sorted_employees(sorting());
        div().look(Look::new().w_full()).child(
            Table::new()
                .data("table-fixed", true)
                .look(cn([Look::new(), table_width]))
                .child(
                    TableHeader::new().child(
                        TableRow::new()
                            .look(Look::new().hover(|look| look.bg(transparent_black())))
                            .children(
                                EMPLOYEE_COLUMNS
                                    .into_iter()
                                    .zip(sizes)
                                    .map(|(column, size)| employee_head(column, size, sorting)),
                            ),
                    ),
                )
                .child(TableBody::new().children(rows.into_iter().map(|employee| {
                    TableRow::new()
                        .key(employee.email)
                        .children(EMPLOYEE_COLUMNS.into_iter().map(|column| {
                            TableCell::new()
                                .key(label_of(column))
                                .look(cn([Look::new().truncate(), align_look_of(column)]))
                                .child(employee_cell(employee, column))
                        }))
                }))),
        )
    }
}
