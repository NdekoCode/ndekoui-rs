use std::cmp::Ordering;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::parts::employees::{
    DEFAULT_COLUMN_SIZE, EMPLOYEE_COLUMNS, EMPLOYEES, Employee, EmployeeColumn, align_class_of,
    employee_cell, is_figure_column, label_of, performance_rank, status_text,
};
use self::parts::resize_handle::ResizeHandle;
use self::parts::sort_glyph::{SortDirection, SortGlyph, aria_sort_of, next_sort_of};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

const HEAD_CLASS: &str = "relative select-none last:[&>div]:hidden";

const SORT_BUTTON: &str =
    "text-muted-foreground hover:text-foreground -mx-2.5 max-w-[calc(100%+1.25rem)] gap-1.5";

/// The sorted column and its direction. This table always sorts by one.
type Sorting = (EmployeeColumn, SortDirection);

const INITIAL_SORTING: Sorting = (EmployeeColumn::Name, SortDirection::Ascending);

/// The direction a first click gives: figures start with the largest.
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

/// The employees in the order of `sorting`; equal rows keep their order.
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

fn sort_button_order_of(column: EmployeeColumn) -> &'static str {
    if is_figure_column(column) {
        return "flex-row-reverse";
    }
    ""
}

fn width_style(size: f64) -> String {
    format!("width:{size}px")
}

/// The head of a column: a button that sorts by it, and its resize edge.
fn employee_head(
    column: EmployeeColumn,
    size: Signal<f64>,
    mut sorting: Signal<Sorting>,
) -> Element {
    let direction = direction_in(sorting(), column);
    let toggle_sorting = move |_| {
        let first = first_sort_of(column);
        let next = next_sort_of(direction, first, false);
        let Some(next) = next else {
            return;
        };
        sorting.set((column, next));
    };
    let head_class = cn(&[HEAD_CLASS, align_class_of(column)]);
    let button_class = cn(&[SORT_BUTTON, sort_button_order_of(column)]);
    rsx! {
        TableHead {
            colspan: "1",
            "aria-sort": aria_sort_of(direction),
            style: width_style(size()),
            class: head_class,
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: toggle_sorting,
                class: button_class,
                span { class: "truncate", {label_of(column)} }
                SortGlyph { direction }
            }
            ResizeHandle { size, default_size: DEFAULT_COLUMN_SIZE }
        }
    }
}

/// Drag a column edge to resize it and click a header to sort.
#[component]
pub fn Table14() -> Element {
    let sorting = use_signal(|| INITIAL_SORTING);
    let sizes = EMPLOYEE_COLUMNS.map(|_| use_signal(|| DEFAULT_COLUMN_SIZE));
    let mut total = 0.0;
    for size in sizes {
        total += size();
    }
    let table_width = width_style(total);
    let rows = sorted_employees(sorting());
    rsx! {
        div { class: "w-full",
            Table { class: "table-fixed", style: table_width,
                TableHeader {
                    TableRow { class: "hover:bg-transparent",
                        for (column, size) in EMPLOYEE_COLUMNS.into_iter().zip(sizes) {
                            {employee_head(column, size, sorting)}
                        }
                    }
                }
                TableBody {
                    for employee in rows {
                        TableRow { key: "{employee.email}",
                            for column in EMPLOYEE_COLUMNS {
                                TableCell {
                                    key: "{label_of(column)}",
                                    class: cn(&["truncate", align_class_of(column)]),
                                    {employee_cell(employee, column)}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
