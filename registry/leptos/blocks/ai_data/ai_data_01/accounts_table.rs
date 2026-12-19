use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowUpIcon, TextQuoteIcon};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::streamed_text::StreamedInk;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::data::{Account, Health, OwnerId, owner_of, renewal_label_of, summary_of};
use super::session::{AccountsAction, AccountsState, Sort, SortColumn, SortDirection, owner_id_of};

const COLUMN_COUNT: &str = "9";

/// How long one word of a summary takes to follow the one before it.
const WORD_MS: u32 = 45;

const SORT_BUTTON: &str = "group/sort focus-visible:ring-ring/25 hover:bg-foreground/[0.05] hover:text-foreground -mx-1.5 inline-flex h-7 cursor-pointer items-center gap-1 rounded-md px-1.5 transition-[background-color,color,scale] duration-150 outline-none focus-visible:ring-[3px]";

const ARROW: &str = "size-3.5 transition-[opacity,rotate] duration-200 ease-(--ease-out-strong)";

/// The table scrolls sideways inside its frame on a narrow page. What
/// belongs to a whole row (its summary, the empty state) stays as wide as
/// the frame and holds to its left edge, so it is read without scrolling.
const FRAME_WIDE: &str = "sticky left-0 w-[100cqw]";

const EMPTY_FRAME: &str = "sticky left-0 w-[100cqw] flex flex-col items-start gap-3 p-4";

const SUMMARY_NOTE: &str =
    "bg-foreground/[0.03] my-1 flex flex-col gap-1.5 rounded-md px-3 py-2.5 @3xl:ps-[3.25rem]";

fn health_variant_of(health: Health) -> BadgeVariant {
    match health {
        Health::Healthy => BadgeVariant::Success,
        Health::Watch => BadgeVariant::Warning,
        Health::Risk => BadgeVariant::Destructive,
    }
}

fn aria_sort_of(is_sorted: bool, direction: SortDirection) -> &'static str {
    if !is_sorted {
        return "none";
    }
    if direction == SortDirection::Asc {
        return "ascending";
    }
    "descending"
}

fn arrow_class_of(is_sorted: bool, direction: SortDirection) -> &'static str {
    if !is_sorted {
        return "opacity-0 group-hover/sort:opacity-40 group-focus-visible/sort:opacity-40";
    }
    if direction == SortDirection::Asc {
        return "opacity-100";
    }
    "rotate-180 opacity-100"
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

/// A column head whose button sorts the table: from the first direction of
/// the column, then the other way.
#[component]
fn SortHead(
    column: SortColumn,
    sort: Signal<Sort>,
    pressed: Signal<Option<&'static str>>,
    /// A column of figures: the label ends where the figures end, the arrow
    /// sits before it.
    #[prop(optional)]
    is_figure: bool,
    on_action: Callback<AccountsAction>,
) -> impl IntoView {
    let is_sorted = Memo::new(move |_| sort.get().column == column);
    let direction = Memo::new(move |_| sort.get().direction);
    let press_key = format!("sort-{}", column.key());
    let button_class = move || {
        let is_pressed = pressed.get() == Some(press_key.as_str());
        let order_class = order_class_of(is_figure);
        cn(&[SORT_BUTTON, order_class, pressed_quiet_of(is_pressed)])
    };
    let arrow_class = Signal::derive(move || {
        let state_class = arrow_class_of(is_sorted.get(), direction.get());
        cn(&[ARROW, state_class])
    });
    let aria_sort = move || aria_sort_of(is_sorted.get(), direction.get());
    view! {
        <TableHead attr:aria-sort=aria_sort class=head_class_of(is_figure)>
            <button
                type="button"
                on:click=move |_| on_action.run(AccountsAction::Sorted(column))
                class=button_class
            >
                {column.label()}
                <ArrowUpIcon class=arrow_class />
            </button>
        </TableHead>
    }
}

fn selected_state_of(is_selected: bool) -> Option<&'static str> {
    if is_selected {
        return Some("selected");
    }
    None
}

/// A row that arrives after the first change of the list fades in. Nothing
/// fades when the page loads.
fn arrival_of(has_changed: bool) -> &'static str {
    if has_changed {
        return "transition-[background-color,opacity] duration-[150ms,300ms] starting:opacity-0";
    }
    ""
}

fn last_line_of(ends_the_list: bool) -> &'static str {
    if ends_the_list {
        return "border-0";
    }
    ""
}

fn summary_line_of(has_line_under_summary: bool) -> &'static str {
    if has_line_under_summary {
        return "hairline-b border-border";
    }
    ""
}

/// A gradient alone names nobody: the first name sits beside it, the full
/// name once the table has room.
#[component]
fn OwnerCell(owner_id: Signal<OwnerId>) -> impl IntoView {
    let owner_key = Signal::derive(move || {
        let owner = owner_of(owner_id.get());
        owner.key.to_string()
    });
    let owner_line = move || {
        let owner = owner_of(owner_id.get());
        view! {
            <span class="flex items-center gap-2 whitespace-nowrap">
                <Avatar seed=owner.name class="size-5" />
                <span class="@5xl:hidden">{owner.first_name}</span>
                <span class="hidden @5xl:inline">{owner.name}</span>
            </span>
        }
    };
    view! { <Swap swap_key=owner_key>{owner_line}</Swap> }
}

fn is_last_of(rows: &[&'static Account], id: &str) -> bool {
    let last = rows.last();
    last.is_some_and(|account| account.id == id)
}

/// Under reduced motion a summary is there at once.
fn streaming_id_of(
    streaming_summary: Option<&'static str>,
    should_reduce_motion: bool,
) -> Option<&'static str> {
    if should_reduce_motion {
        return None;
    }
    streaming_summary
}

#[component]
fn AccountRow(
    account: &'static Account,
    rows: Signal<Vec<&'static Account>>,
    state: Signal<AccountsState>,
    pressed: Signal<Option<&'static str>>,
    on_action: Callback<AccountsAction>,
) -> impl IntoView {
    let id = account.id;
    let should_reduce_motion = use_prefers_reduced_motion();
    let summary_id = use_id();
    let controls_id = summary_id.clone();
    let owner_id =
        Signal::derive(move || state.with(|current| owner_id_of(&current.owners, account)));
    let is_selected = Memo::new(move |_| state.with(|current| current.selected.contains(&id)));
    let is_summary_open =
        Memo::new(move |_| state.with(|current| current.open_summaries.contains(&id)));
    let is_summary_written =
        Memo::new(move |_| state.with(|current| current.written_summaries.contains(&id)));
    let is_summary_streaming = Signal::derive(move || {
        let streaming = state.with(|current| current.streaming_summary);
        let streaming_id = streaming_id_of(streaming, should_reduce_motion.get());
        streaming_id == Some(id)
    });
    let is_last = Memo::new(move |_| rows.with(|current| is_last_of(current, id)));
    let has_changed = Memo::new(move |_| state.with(|current| current.revision > 0));
    let row_class = Signal::derive(move || {
        let ends_the_list = is_last.get() && !is_summary_open.get();
        let arrival = arrival_of(has_changed.get());
        cn(&["h-12", arrival, last_line_of(ends_the_list)])
    });
    let summary_row_class = move || {
        let has_line_under_summary = is_summary_open.get() && !is_last.get();
        cn(&[summary_line_of(has_line_under_summary)])
    };
    let select_key = format!("select-{id}");
    let select_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(select_key.as_str());
        cn(&[
            "transition-[background-color,box-shadow,scale]",
            pressed_quiet_of(is_pressed),
        ])
    });
    let summarize_key = format!("summarize-{id}");
    let summarize_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(summarize_key.as_str());
        cn(&["text-muted-foreground", pressed_quiet_of(is_pressed)])
    });
    let select_label = format!("Select {}", account.name);
    let summarize_label = format!("Summarize {}", account.name);
    let summary_text = summary_of(account);
    let summary_frame_class = cn(&[FRAME_WIDE, "px-1"]);
    let summary_note = move || {
        let is_written = is_summary_written.get();
        let text = summary_text.clone();
        is_written.then(|| {
            view! {
                <div class=SUMMARY_NOTE>
                    <p class="max-w-prose text-[13px] leading-relaxed">
                        <StreamedInk text=text is_streaming=is_summary_streaming word_ms=WORD_MS />
                    </p>
                    <p class="text-muted-foreground text-xs">"Written from this row"</p>
                </div>
            }
        })
    };
    let is_expanded = move || is_summary_open.get().to_string();
    view! {
        <TableRow attr:data-state=move || selected_state_of(is_selected.get()) class=row_class>
            <TableCell class="py-0">
                <Checkbox
                    checked=is_selected
                    attr:aria-label=select_label
                    on_checked_change=move |_: bool| on_action.run(AccountsAction::RowToggled(id))
                    class=select_class
                />
            </TableCell>
            <TableCell class="w-full max-w-0 py-0">
                <span class="flex min-w-0 items-center gap-2.5">
                    <CompanyMark seed=account.name />
                    <span class="truncate font-medium">{account.name}</span>
                </span>
            </TableCell>
            <TableCell class="py-0 whitespace-nowrap">{account.plan.label()}</TableCell>
            <TableCell class="text-muted-foreground hidden py-0 whitespace-nowrap @4xl:table-cell">
                {account.region.label()}
            </TableCell>
            <TableCell class="py-0 text-end tabular-nums">{account.seats}</TableCell>
            <TableCell class="py-0 whitespace-nowrap tabular-nums">
                {renewal_label_of(account.renewal)}
            </TableCell>
            <TableCell class="py-0">
                <Badge variant=health_variant_of(account.health)>{account.health.label()}</Badge>
            </TableCell>
            <TableCell class="py-0">
                <OwnerCell owner_id=owner_id />
            </TableCell>
            <TableCell class="py-0 ps-0">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:aria-label=summarize_label
                    attr:aria-expanded=is_expanded
                    attr:aria-controls=controls_id
                    on_click=move |_| on_action.run(AccountsAction::SummaryToggled(id))
                    class=summarize_class
                >
                    <TextQuoteIcon />
                    <span class="hidden @3xl:inline">"Summarize"</span>
                </Button>
            </TableCell>
        </TableRow>
        <tr class=summary_row_class>
            <td colspan=COLUMN_COUNT class="p-0">
                <div class=summary_frame_class>
                    <Fold open=is_summary_open id=summary_id>
                        {summary_note}
                    </Fold>
                </div>
            </td>
        </tr>
    }
}

fn selected_on_page_of(rows: &[&'static Account], selected: &[&'static str]) -> usize {
    let on_page = rows.iter().filter(|account| selected.contains(&account.id));
    on_page.count()
}

fn is_page_selected_of(row_count: usize, selected_on_page: usize) -> bool {
    let has_rows = row_count > 0;
    let is_every_row = selected_on_page == row_count;
    has_rows && is_every_row
}

/// Selects every account of the page, or none of them once all are
/// selected.
#[component]
fn SelectPageBox(
    rows: Signal<Vec<&'static Account>>,
    state: Signal<AccountsState>,
    on_action: Callback<AccountsAction>,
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
    view! {
        <Checkbox
            attr:data-select-page="true"
            checked=is_page_selected
            indeterminate=is_partly_selected
            disabled=is_disabled
            attr:aria-label="Select the accounts of this page"
            on_checked_change=move |_: bool| on_action.run(AccountsAction::PageToggled)
        />
    }
}

/// The accounts of the page, with a head that selects and sorts them, a
/// summary that folds open under each row, and a row that offers to remove
/// the filters when none is left.
#[component]
pub fn AccountsTable(
    rows: Signal<Vec<&'static Account>>,
    state: Signal<AccountsState>,
    pressed: Signal<Option<&'static str>>,
    on_action: Callback<AccountsAction>,
) -> impl IntoView {
    let sort = Signal::derive(move || state.with(|current| current.sort));
    let is_empty = move || rows.with(Vec::is_empty);
    view! {
        <Table class="min-w-[44rem]">
            <caption class="sr-only">"Customer accounts"</caption>
            <TableHeader>
                <TableRow class="hover:bg-transparent">
                    <TableHead>
                        <SelectPageBox rows=rows state=state on_action=on_action />
                    </TableHead>
                    <SortHead column=SortColumn::Name sort=sort pressed=pressed on_action=on_action />
                    <SortHead column=SortColumn::Plan sort=sort pressed=pressed on_action=on_action />
                    <TableHead class="hidden @4xl:table-cell">"Region"</TableHead>
                    <SortHead
                        column=SortColumn::Seats
                        sort=sort
                        pressed=pressed
                        is_figure=true
                        on_action=on_action
                    />
                    <SortHead
                        column=SortColumn::Renewal
                        sort=sort
                        pressed=pressed
                        on_action=on_action
                    />
                    <TableHead>"Health"</TableHead>
                    <TableHead>"Owner"</TableHead>
                    <TableHead class="ps-0">
                        <span class="sr-only">"Summary"</span>
                    </TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                <For each=move || rows.get() key=|account| account.id let:account>
                    <AccountRow
                        account=account
                        rows=rows
                        state=state
                        pressed=pressed
                        on_action=on_action
                    />
                </For>
                <Show when=is_empty>
                    <TableRow class="hover:bg-transparent">
                        <TableCell attr:colspan=COLUMN_COUNT class="p-0">
                            <div class=EMPTY_FRAME>
                                <p class="text-muted-foreground text-[13px]">
                                    "No account matches these filters"
                                </p>
                                <Button
                                    r#type="button"
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    on_click=move |_| on_action.run(AccountsAction::FiltersCleared)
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
