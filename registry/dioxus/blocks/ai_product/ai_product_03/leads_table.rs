use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ArrowUpIcon;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::cell_states::{LandedValue, ShimmerBar};
use super::data::{Lead, LeadStatus, owner_of};
use super::session::{
    Cell, Field, LeadsAction, LeadsState, Sort, SortColumn, SortDirection, is_landed,
};

const COLUMN_COUNT: u32 = 8;

const SORT_BUTTON: &str = "group/sort focus-visible:ring-ring/25 hover:bg-foreground/[0.05] hover:text-foreground -mx-1.5 inline-flex h-7 cursor-pointer items-center gap-1 rounded-md px-1.5 transition-[background-color,color,scale] duration-150 outline-none focus-visible:ring-[3px]";

const ARROW: &str = "size-3.5 transition-[opacity,rotate] duration-200 ease-(--ease-out-strong)";

const EMPTY_FRAME: &str = "sticky left-0 w-[100cqw] flex flex-col items-start gap-3 p-4";

fn status_variant_of(status: LeadStatus) -> BadgeVariant {
    match status {
        LeadStatus::New => BadgeVariant::Secondary,
        LeadStatus::Contacted => BadgeVariant::Info,
        LeadStatus::Qualified => BadgeVariant::Success,
    }
}

fn sort_label_of(column: SortColumn) -> &'static str {
    match column {
        SortColumn::Name => "Lead",
        SortColumn::Company => "Company",
        SortColumn::Status => "Status",
        SortColumn::Size => "Employees",
    }
}

/// The direction `column` is sorted in, when the sort is on it.
fn sorted_direction_of(sort: Option<Sort>, column: SortColumn) -> Option<SortDirection> {
    let sort = sort?;
    if sort.column != column {
        return None;
    }
    Some(sort.direction)
}

fn aria_sort_of(direction: Option<SortDirection>) -> &'static str {
    match direction {
        None => "none",
        Some(SortDirection::Asc) => "ascending",
        Some(SortDirection::Desc) => "descending",
    }
}

fn arrow_class_of(direction: Option<SortDirection>) -> &'static str {
    match direction {
        None => "opacity-0 group-hover/sort:opacity-40 group-focus-visible/sort:opacity-40",
        Some(SortDirection::Asc) => "opacity-100",
        Some(SortDirection::Desc) => "rotate-180 opacity-100",
    }
}

fn head_class_of(is_figure: bool) -> &'static str {
    if is_figure {
        return "text-end";
    }
    ""
}

fn order_class_of(is_figure: bool) -> &'static str {
    if is_figure {
        return "flex-row-reverse";
    }
    ""
}

/// A column head whose button sorts the table: ascending, descending, then
/// back to the order of the list.
#[component]
fn SortHead(
    column: SortColumn,
    #[props(!optional)] sort: Option<Sort>,
    #[props(default)] is_figure: bool,
    on_sort: EventHandler<SortColumn>,
) -> Element {
    let direction = sorted_direction_of(sort, column);
    let state_class = arrow_class_of(direction);
    let arrow_class = cn(&[ARROW, state_class]);
    let order_class = order_class_of(is_figure);
    let button_class = cn(&[SORT_BUTTON, order_class]);
    let label = sort_label_of(column);
    rsx! {
        TableHead {
            "aria-sort": aria_sort_of(direction),
            class: head_class_of(is_figure),
            button {
                r#type: "button",
                onclick: move |_| on_sort.call(column),
                class: button_class,
                "{label}"
                ArrowUpIcon { class: arrow_class }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CellPhase {
    Empty,
    Fetching,
    Landed,
}

fn phase_of(state: &LeadsState, cell: Cell) -> CellPhase {
    if is_landed(state, cell) {
        return CellPhase::Landed;
    }
    if state.filling == Some(cell) {
        return CellPhase::Fetching;
    }
    CellPhase::Empty
}

/// A cell the agent fills: a dash until it starts, a shimmer while it
/// fetches, then the value.
#[component]
fn EnrichedCell(
    phase: CellPhase,
    is_landing: bool,
    is_active: bool,
    shimmer_class: &'static str,
    label: &'static str,
    class: &'static str,
    children: Element,
) -> Element {
    let classes = cn(&["py-0", class]);
    rsx! {
        TableCell { class: classes,
            if phase == CellPhase::Landed {
                LandedValue { is_landing, {children} }
            }
            if phase == CellPhase::Fetching {
                ShimmerBar { is_active, class: shimmer_class }
                span { class: "sr-only", "Fetching {label}" }
            }
            if phase == CellPhase::Empty {
                span { "aria-hidden": "true", class: "text-muted-foreground/60", "-" }
                span { class: "sr-only", "Not enriched yet" }
            }
        }
    }
}

fn selected_state_of(is_selected: bool) -> Option<&'static str> {
    if is_selected {
        return Some("selected");
    }
    None
}

/// React writes a boolean data attribute as its text.
fn flag_of(is_on: bool) -> &'static str {
    if is_on {
        return "true";
    }
    "false"
}

#[component]
fn LeadRow(
    lead: &'static Lead,
    state: LeadsState,
    is_active: bool,
    on_action: EventHandler<LeadsAction>,
) -> Element {
    let owner = owner_of(lead.owner);
    let is_selected = state.selected.contains(&lead.id);
    let is_lit = state.lit_id == Some(lead.id);
    let email = Cell {
        id: lead.id,
        field: Field::Email,
    };
    let size = Cell {
        id: lead.id,
        field: Field::Size,
    };
    let email_phase = phase_of(&state, email);
    let size_phase = phase_of(&state, size);
    let is_email_landing = state.settling == Some(email);
    let is_size_landing = state.settling == Some(size);
    let status_variant = status_variant_of(lead.status);
    rsx! {
        TableRow {
            "data-state": selected_state_of(is_selected),
            "data-lit": flag_of(is_lit),
            class: "data-[lit=true]:bg-info/10 h-12",
            TableCell { class: "py-0",
                Checkbox {
                    checked: is_selected,
                    aria_label: "Select {lead.name}",
                    on_checked_change: move |_: bool| on_action.call(LeadsAction::RowToggled(lead.id)),
                    class: "transition-[background-color,box-shadow,scale]",
                }
            }
            TableCell { class: "py-0",
                span { class: "flex items-center gap-2.5 whitespace-nowrap",
                    Avatar { seed: lead.name, class: "size-6" }
                    span { class: "font-medium", "{lead.name}" }
                }
            }
            TableCell { class: "py-0",
                span { class: "flex items-center gap-2 whitespace-nowrap",
                    CompanyMark { seed: lead.company }
                    "{lead.company}"
                }
            }
            TableCell { class: "py-0",
                Badge { variant: status_variant, {lead.status.label()} }
            }
            TableCell { class: "py-0",
                span { class: "flex items-center gap-2 whitespace-nowrap",
                    Avatar { seed: owner.name, class: "size-5" }
                    "{owner.first_name}"
                }
            }
            TableCell { class: "text-muted-foreground py-0 whitespace-nowrap", "{lead.city}" }
            EnrichedCell {
                phase: email_phase,
                is_landing: is_email_landing,
                is_active,
                shimmer_class: "w-40",
                label: "the work email",
                class: "min-w-56",
                span { class: "whitespace-nowrap", "{lead.email}" }
            }
            EnrichedCell {
                phase: size_phase,
                is_landing: is_size_landing,
                is_active,
                shimmer_class: "ms-auto w-8",
                label: "the number of employees",
                class: "text-end tabular-nums",
                "{lead.employees}"
            }
        }
    }
}

fn selected_on_page_of(rows: &[&'static Lead], selected: &[&'static str]) -> usize {
    let on_page = rows.iter().filter(|lead| selected.contains(&lead.id));
    on_page.count()
}

fn is_page_selected_of(row_count: usize, selected_on_page: usize) -> bool {
    let has_rows = row_count > 0;
    let is_every_row = selected_on_page == row_count;
    has_rows && is_every_row
}

/// Selects every lead of the page, or none of them once all are selected.
#[component]
fn SelectPageBox(
    rows: Vec<&'static Lead>,
    selected: Vec<&'static str>,
    on_action: EventHandler<LeadsAction>,
) -> Element {
    let row_count = rows.len();
    let selected_on_page = selected_on_page_of(&rows, &selected);
    let is_page_selected = is_page_selected_of(row_count, selected_on_page);
    let has_some = selected_on_page > 0;
    let is_partly_selected = has_some && !is_page_selected;
    let is_disabled = row_count == 0;
    rsx! {
        Checkbox {
            "data-select-page": "true",
            checked: is_page_selected,
            indeterminate: is_partly_selected,
            disabled: is_disabled,
            aria_label: "Select the leads of this page",
            on_checked_change: move |_: bool| on_action.call(LeadsAction::PageToggled),
        }
    }
}

/// The leads of the page, with a head that selects and sorts them, and a
/// row that offers to remove the filters when none is left.
#[component]
pub fn LeadsTable(
    rows: Vec<&'static Lead>,
    state: LeadsState,
    is_active: bool,
    on_action: EventHandler<LeadsAction>,
) -> Element {
    let is_empty = rows.is_empty();
    let sort = state.sort;
    let sort_by = move |column: SortColumn| on_action.call(LeadsAction::Sorted(column));
    rsx! {
        Table { class: "min-w-[56rem]",
            caption { class: "sr-only", "Leads" }
            TableHeader {
                TableRow { class: "hover:bg-transparent",
                    TableHead {
                        SelectPageBox {
                            rows: rows.clone(),
                            selected: state.selected.clone(),
                            on_action,
                        }
                    }
                    SortHead {
                        column: SortColumn::Name,
                        sort,
                        on_sort: sort_by,
                    }
                    SortHead {
                        column: SortColumn::Company,
                        sort,
                        on_sort: sort_by,
                    }
                    SortHead {
                        column: SortColumn::Status,
                        sort,
                        on_sort: sort_by,
                    }
                    TableHead { "Owner" }
                    TableHead { "City" }
                    TableHead { "Work email" }
                    SortHead {
                        column: SortColumn::Size,
                        sort,
                        is_figure: true,
                        on_sort: sort_by,
                    }
                }
            }
            TableBody {
                for lead in rows.iter() {
                    LeadRow {
                        key: "{lead.id}",
                        lead: *lead,
                        state: state.clone(),
                        is_active,
                        on_action,
                    }
                }
                if is_empty {
                    TableRow { class: "hover:bg-transparent",
                        TableCell { colspan: "{COLUMN_COUNT}", class: "p-0",
                            div { class: EMPTY_FRAME,
                                p { class: "text-muted-foreground text-[13px]",
                                    "No lead matches these filters"
                                }
                                Button {
                                    r#type: "button",
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| on_action.call(LeadsAction::FiltersCleared),
                                    "Remove the filters"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
