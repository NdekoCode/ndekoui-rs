use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ArrowUpIcon;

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
    sort: Signal<Option<Sort>>,
    #[prop(optional)] is_figure: bool,
    on_sort: Callback<SortColumn>,
) -> impl IntoView {
    let direction = Memo::new(move |_| sorted_direction_of(sort.get(), column));
    let arrow_class = Signal::derive(move || {
        let state_class = arrow_class_of(direction.get());
        cn(&[ARROW, state_class])
    });
    let order_class = order_class_of(is_figure);
    let button_class = cn(&[SORT_BUTTON, order_class]);
    view! {
        <TableHead attr:aria-sort=move || aria_sort_of(direction.get()) class=head_class_of(is_figure)>
            <button type="button" on:click=move |_| on_sort.run(column) class=button_class>
                {sort_label_of(column)}
                <ArrowUpIcon class=arrow_class />
            </button>
        </TableHead>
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
    cell: Cell,
    state: Signal<LeadsState>,
    is_active: Signal<bool>,
    shimmer_class: &'static str,
    label: &'static str,
    class: &'static str,
    children: ChildrenFn,
) -> impl IntoView {
    let phase = Memo::new(move |_| state.with(|current| phase_of(current, cell)));
    let classes = cn(&["py-0", class]);
    let fetching_line = format!("Fetching {label}");
    let drawn = move || match phase.get() {
        CellPhase::Landed => {
            // The value settles only when it arrives as the cell mounts.
            let is_landing = state.with_untracked(|current| current.settling == Some(cell));
            let content = children.clone();
            view! { <LandedValue is_landing=is_landing>{content()}</LandedValue> }.into_any()
        }
        CellPhase::Fetching => {
            let line = fetching_line.clone();
            view! {
                <ShimmerBar is_active=is_active class=shimmer_class />
                <span class="sr-only">{line}</span>
            }
            .into_any()
        }
        CellPhase::Empty => view! {
            <span aria-hidden="true" class="text-muted-foreground/60">
                "-"
            </span>
            <span class="sr-only">"Not enriched yet"</span>
        }
        .into_any(),
    };
    view! { <TableCell class=classes>{drawn}</TableCell> }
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
    state: Signal<LeadsState>,
    is_active: Signal<bool>,
    on_action: Callback<LeadsAction>,
) -> impl IntoView {
    let owner = owner_of(lead.owner);
    let is_selected = Memo::new(move |_| state.with(|current| current.selected.contains(&lead.id)));
    let is_lit = Memo::new(move |_| state.with(|current| current.lit_id == Some(lead.id)));
    let checked: Signal<bool> = Signal::from(is_selected);
    let select_label = format!("Select {}", lead.name);
    let status_variant = status_variant_of(lead.status);
    let email = Cell {
        id: lead.id,
        field: Field::Email,
    };
    let size = Cell {
        id: lead.id,
        field: Field::Size,
    };
    view! {
        <TableRow
            attr:data-state=move || selected_state_of(is_selected.get())
            attr:data-lit=move || flag_of(is_lit.get())
            class="data-[lit=true]:bg-info/10 h-12"
        >
            <TableCell class="py-0">
                <Checkbox
                    checked=checked
                    on_checked_change=move |_: bool| on_action.run(LeadsAction::RowToggled(lead.id))
                    attr:aria-label=select_label
                    class="transition-[background-color,box-shadow,scale]"
                />
            </TableCell>
            <TableCell class="py-0">
                <span class="flex items-center gap-2.5 whitespace-nowrap">
                    <Avatar seed=lead.name class="size-6" />
                    <span class="font-medium">{lead.name}</span>
                </span>
            </TableCell>
            <TableCell class="py-0">
                <span class="flex items-center gap-2 whitespace-nowrap">
                    <CompanyMark seed=lead.company />
                    {lead.company}
                </span>
            </TableCell>
            <TableCell class="py-0">
                <Badge variant=status_variant>{lead.status.label()}</Badge>
            </TableCell>
            <TableCell class="py-0">
                <span class="flex items-center gap-2 whitespace-nowrap">
                    <Avatar seed=owner.name class="size-5" />
                    {owner.first_name}
                </span>
            </TableCell>
            <TableCell class="text-muted-foreground py-0 whitespace-nowrap">{lead.city}</TableCell>
            <EnrichedCell
                cell=email
                state=state
                is_active=is_active
                shimmer_class="w-40"
                label="the work email"
                class="min-w-56"
            >
                <span class="whitespace-nowrap">{lead.email}</span>
            </EnrichedCell>
            <EnrichedCell
                cell=size
                state=state
                is_active=is_active
                shimmer_class="ms-auto w-8"
                label="the number of employees"
                class="text-end tabular-nums"
            >
                {lead.employees}
            </EnrichedCell>
        </TableRow>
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
    rows: Signal<Vec<&'static Lead>>,
    state: Signal<LeadsState>,
    on_action: Callback<LeadsAction>,
) -> impl IntoView {
    let row_count = Memo::new(move |_| rows.with(Vec::len));
    let selected_on_page = Memo::new(move |_| {
        rows.with(|current| state.with(|now| selected_on_page_of(current, &now.selected)))
    });
    let is_page_selected = Memo::new(move |_| {
        let count = row_count.get();
        let selected = selected_on_page.get();
        is_page_selected_of(count, selected)
    });
    let is_partly_selected = Signal::derive(move || {
        let has_some = selected_on_page.get() > 0;
        let has_all = is_page_selected.get();
        has_some && !has_all
    });
    let is_disabled = Signal::derive(move || row_count.get() == 0);
    let checked: Signal<bool> = Signal::from(is_page_selected);
    view! {
        <Checkbox
            attr:data-select-page="true"
            checked=checked
            indeterminate=is_partly_selected
            disabled=is_disabled
            attr:aria-label="Select the leads of this page"
            on_checked_change=move |_: bool| on_action.run(LeadsAction::PageToggled)
        />
    }
}

/// The leads of the page, with a head that selects and sorts them, and a
/// row that offers to remove the filters when none is left.
#[component]
pub fn LeadsTable(
    rows: Signal<Vec<&'static Lead>>,
    state: Signal<LeadsState>,
    is_active: Signal<bool>,
    on_action: Callback<LeadsAction>,
) -> impl IntoView {
    let sort = Signal::derive(move || state.with(|current| current.sort));
    let is_empty = move || rows.with(Vec::is_empty);
    let sort_by =
        Callback::new(move |column: SortColumn| on_action.run(LeadsAction::Sorted(column)));
    view! {
        <Table class="min-w-[56rem]">
            <caption class="sr-only">"Leads"</caption>
            <TableHeader>
                <TableRow class="hover:bg-transparent">
                    <TableHead>
                        <SelectPageBox rows=rows state=state on_action=on_action />
                    </TableHead>
                    <SortHead column=SortColumn::Name sort=sort on_sort=sort_by />
                    <SortHead column=SortColumn::Company sort=sort on_sort=sort_by />
                    <SortHead column=SortColumn::Status sort=sort on_sort=sort_by />
                    <TableHead>"Owner"</TableHead>
                    <TableHead>"City"</TableHead>
                    <TableHead>"Work email"</TableHead>
                    <SortHead column=SortColumn::Size sort=sort is_figure=true on_sort=sort_by />
                </TableRow>
            </TableHeader>
            <TableBody>
                <For each=move || rows.get() key=|lead| lead.id let:lead>
                    <LeadRow lead=lead state=state is_active=is_active on_action=on_action />
                </For>
                <Show when=is_empty>
                    <TableRow class="hover:bg-transparent">
                        <TableCell attr:colspan=COLUMN_COUNT class="p-0">
                            <div class=EMPTY_FRAME>
                                <p class="text-muted-foreground text-[13px]">
                                    "No lead matches these filters"
                                </p>
                                <Button
                                    r#type="button"
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    on_click=move |_| on_action.run(LeadsAction::FiltersCleared)
                                >
                                    "Remove the filters"
                                </Button>
                            </div>
                        </TableCell>
                    </TableRow>
                </Show>
            </TableBody>
        </Table>
    }
}
