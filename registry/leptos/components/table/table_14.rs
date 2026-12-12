use std::cmp::Ordering;

use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::parts::employees::{
    DEFAULT_COLUMN_SIZE, EMPLOYEE_COLUMNS, EMPLOYEES, Employee, EmployeeColumn, align_class_of,
    employee_cell, is_figure_column, label_of, performance_rank, status_text,
};
use super::parts::resize_handle::ResizeHandle;
use super::parts::sort_glyph::{SortDirection, SortGlyph, aria_sort_of, next_sort_of};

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

/// Drag a column edge to resize it and click a header to sort.
#[component]
pub fn Table14() -> impl IntoView {
    let sorting = RwSignal::new(INITIAL_SORTING);
    let sizes = EMPLOYEE_COLUMNS.map(|_| RwSignal::new(DEFAULT_COLUMN_SIZE));
    let table_width = move || {
        let mut total = 0.0;
        for size in sizes.iter() {
            total += size.get();
        }
        width_style(total)
    };
    let heads = move || {
        EMPLOYEE_COLUMNS
            .iter()
            .zip(sizes)
            .map(|(column, size)| {
                let column = *column;
                let direction = move || direction_in(sorting.get(), column);
                let toggle_sorting = move |_| {
                    let first = first_sort_of(column);
                    let next = next_sort_of(direction(), first, false);
                    let Some(next) = next else {
                        return;
                    };
                    sorting.set((column, next));
                };
                let head_class = cn(&[HEAD_CLASS, align_class_of(column)]);
                let button_class = cn(&[SORT_BUTTON, sort_button_order_of(column)]);
                view! {
                    <TableHead
                        attr:colspan=1
                        attr:aria-sort=move || aria_sort_of(direction())
                        attr:style=move || width_style(size.get())
                        class=head_class
                    >
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            on_click=toggle_sorting
                            class=button_class
                        >
                            <span class="truncate">{label_of(column)}</span>
                            <SortGlyph direction=Signal::derive(direction) />
                        </Button>
                        <ResizeHandle size=size default_size=DEFAULT_COLUMN_SIZE />
                    </TableHead>
                }
            })
            .collect_view()
    };
    let rows = move || {
        sorted_employees(sorting.get())
            .into_iter()
            .map(|employee| {
                let cells = EMPLOYEE_COLUMNS
                    .iter()
                    .map(|column| {
                        let cell_class = cn(&["truncate", align_class_of(*column)]);
                        view! { <TableCell class=cell_class>{employee_cell(employee, *column)}</TableCell> }
                    })
                    .collect_view();
                view! { <TableRow>{cells}</TableRow> }
            })
            .collect_view()
    };
    view! {
        <div class="w-full">
            <Table class="table-fixed" style=Signal::derive(table_width)>
                <TableHeader>
                    <TableRow class="hover:bg-transparent">{heads}</TableRow>
                </TableHeader>
                <TableBody>{rows}</TableBody>
            </Table>
        </div>
    }
}
