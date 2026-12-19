use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowUpIcon, TextQuoteIcon};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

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
    sort: Sort,
    #[props(!optional)] pressed: Option<&'static str>,
    /// A column of figures: the label ends where the figures end, the arrow
    /// sits before it.
    #[props(default)]
    is_figure: bool,
    on_action: EventHandler<AccountsAction>,
) -> Element {
    let is_sorted = sort.column == column;
    let press_key = format!("sort-{}", column.key());
    let is_pressed = pressed == Some(press_key.as_str());
    let order_class = order_class_of(is_figure);
    let button_class = cn(&[SORT_BUTTON, order_class, pressed_quiet_of(is_pressed)]);
    let arrow_state = arrow_class_of(is_sorted, sort.direction);
    let arrow_class = cn(&[ARROW, arrow_state]);
    rsx! {
        TableHead {
            "aria-sort": aria_sort_of(is_sorted, sort.direction),
            class: head_class_of(is_figure),
            button {
                r#type: "button",
                onclick: move |_| on_action.call(AccountsAction::Sorted(column)),
                class: button_class,
                {column.label()}
                ArrowUpIcon { class: arrow_class }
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
fn OwnerCell(owner_id: OwnerId) -> Element {
    let owner = owner_of(owner_id);
    rsx! {
        Swap { swap_key: owner.key,
            span { class: "flex items-center gap-2 whitespace-nowrap",
                Avatar { seed: owner.name, class: "size-5" }
                span { class: "@5xl:hidden", "{owner.first_name}" }
                span { class: "hidden @5xl:inline", "{owner.name}" }
            }
        }
    }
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
    owner_id: OwnerId,
    is_selected: bool,
    is_summary_open: bool,
    is_summary_written: bool,
    is_summary_streaming: bool,
    is_last: bool,
    has_changed: bool,
    #[props(!optional)] pressed: Option<&'static str>,
    on_action: EventHandler<AccountsAction>,
) -> Element {
    let id = account.id;
    let summary_id = use_id();
    let controls_id = summary_id.clone();
    let select_key = format!("select-{id}");
    let is_select_pressed = pressed == Some(select_key.as_str());
    let summarize_key = format!("summarize-{id}");
    let is_summarize_pressed = pressed == Some(summarize_key.as_str());
    let ends_the_list = is_last && !is_summary_open;
    let has_line_under_summary = is_summary_open && !is_last;
    let row_class = cn(&["h-12", arrival_of(has_changed), last_line_of(ends_the_list)]);
    let summary_row_class = cn(&[summary_line_of(has_line_under_summary)]);
    let select_class = cn(&[
        "transition-[background-color,box-shadow,scale]",
        pressed_quiet_of(is_select_pressed),
    ]);
    let summarize_class = cn(&[
        "text-muted-foreground",
        pressed_quiet_of(is_summarize_pressed),
    ]);
    let summary_frame_class = cn(&[FRAME_WIDE, "px-1"]);
    let summary_text = summary_of(account);
    let renewal = renewal_label_of(account.renewal);
    rsx! {
        TableRow { "data-state": selected_state_of(is_selected), class: row_class,
            TableCell { class: "py-0",
                Checkbox {
                    checked: is_selected,
                    aria_label: "Select {account.name}",
                    on_checked_change: move |_: bool| on_action.call(AccountsAction::RowToggled(id)),
                    class: select_class,
                }
            }
            TableCell { class: "w-full max-w-0 py-0",
                span { class: "flex min-w-0 items-center gap-2.5",
                    CompanyMark { seed: account.name }
                    span { class: "truncate font-medium", "{account.name}" }
                }
            }
            TableCell { class: "py-0 whitespace-nowrap", {account.plan.label()} }
            TableCell { class: "text-muted-foreground hidden py-0 whitespace-nowrap @4xl:table-cell",
                {account.region.label()}
            }
            TableCell { class: "py-0 text-end tabular-nums", "{account.seats}" }
            TableCell { class: "py-0 whitespace-nowrap tabular-nums", "{renewal}" }
            TableCell { class: "py-0",
                Badge { variant: health_variant_of(account.health), {account.health.label()} }
            }
            TableCell { class: "py-0",
                OwnerCell { owner_id }
            }
            TableCell { class: "py-0 ps-0",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    aria_label: "Summarize {account.name}",
                    aria_expanded: "{is_summary_open}",
                    aria_controls: controls_id,
                    onclick: move |_| on_action.call(AccountsAction::SummaryToggled(id)),
                    class: summarize_class,
                    TextQuoteIcon {}
                    span { class: "hidden @3xl:inline", "Summarize" }
                }
            }
        }
        tr { class: summary_row_class,
            td { colspan: "{COLUMN_COUNT}", class: "p-0",
                div { class: summary_frame_class,
                    Fold { open: is_summary_open, id: summary_id,
                        if is_summary_written {
                            div { class: SUMMARY_NOTE,
                                p { class: "max-w-prose text-[13px] leading-relaxed",
                                    StreamedInk {
                                        text: summary_text,
                                        is_streaming: is_summary_streaming,
                                        word_ms: WORD_MS,
                                    }
                                }
                                p { class: "text-muted-foreground text-xs", "Written from this row" }
                            }
                        }
                    }
                }
            }
        }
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
    rows: Vec<&'static Account>,
    selected: Vec<&'static str>,
    on_action: EventHandler<AccountsAction>,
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
            aria_label: "Select the accounts of this page",
            on_checked_change: move |_: bool| on_action.call(AccountsAction::PageToggled),
        }
    }
}

/// The accounts of the page, with a head that selects and sorts them, a
/// summary that folds open under each row, and a row that offers to remove
/// the filters when none is left.
#[component]
pub fn AccountsTable(
    rows: Vec<&'static Account>,
    state: AccountsState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_action: EventHandler<AccountsAction>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let streaming_id = streaming_id_of(state.streaming_summary, should_reduce_motion());
    let last_index = rows.len().checked_sub(1);
    let is_empty = rows.is_empty();
    let has_changed = state.revision > 0;
    let sort = state.sort;
    rsx! {
        Table { class: "min-w-[44rem]",
            caption { class: "sr-only", "Customer accounts" }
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
                        pressed,
                        on_action,
                    }
                    SortHead {
                        column: SortColumn::Plan,
                        sort,
                        pressed,
                        on_action,
                    }
                    TableHead { class: "hidden @4xl:table-cell", "Region" }
                    SortHead {
                        column: SortColumn::Seats,
                        sort,
                        pressed,
                        is_figure: true,
                        on_action,
                    }
                    SortHead {
                        column: SortColumn::Renewal,
                        sort,
                        pressed,
                        on_action,
                    }
                    TableHead { "Health" }
                    TableHead { "Owner" }
                    TableHead { class: "ps-0",
                        span { class: "sr-only", "Summary" }
                    }
                }
            }
            TableBody {
                for (index, account) in rows.iter().enumerate() {
                    AccountRow {
                        key: "{account.id}",
                        account: *account,
                        owner_id: owner_id_of(&state.owners, account),
                        is_selected: state.selected.contains(&account.id),
                        is_summary_open: state.open_summaries.contains(&account.id),
                        is_summary_written: state.written_summaries.contains(&account.id),
                        is_summary_streaming: streaming_id == Some(account.id),
                        is_last: last_index == Some(index),
                        has_changed,
                        pressed,
                        on_action,
                    }
                }
                if is_empty {
                    TableRow { class: "hover:bg-transparent",
                        TableCell { colspan: "{COLUMN_COUNT}", class: "p-0",
                            div { class: EMPTY_FRAME,
                                p { class: "text-muted-foreground text-[13px]",
                                    "No account matches these filters"
                                }
                                Button {
                                    r#type: "button",
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| on_action.call(AccountsAction::FiltersCleared),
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
