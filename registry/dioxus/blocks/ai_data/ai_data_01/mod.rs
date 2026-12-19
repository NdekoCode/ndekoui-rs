pub mod accounts_table;
pub mod ask;
pub mod ask_bar;
pub mod bulk_bar;
pub mod csv;
pub mod data;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::pagination::{Pagination, PaginationContent, PaginationItem};
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::tabs::{Tabs, TabsList, TabsPanel, TabsTab};

use self::accounts_table::AccountsTable;
use self::ask::{Filter, FilterKind};
use self::ask_bar::AskBar;
use self::bulk_bar::BulkBar;
use self::csv::{csv_rows_of, download_csv};
use self::data::{Account, OwnerId, TODAY_LABEL};
use self::session::{
    AccountsAction, BulkMode, LOOP_AFTER_MS, PAGE_SIZE, VIEWS, ViewId, accounts_word_of, initial,
    matching_of, page_count_of, page_rows_of, reducer, resting, result_of, script, view_count_of,
};

const FILE_NAME: &str = "accounts.csv";

const EXPORTED_FOR_MS: u64 = 1600;

const ASK_FIELD: &str = "[data-ask-field]";

const SELECT_PAGE: &str = "[data-select-page]";

const TAB: &str = "transition-[color,background-color,scale]";

/// Focuses what the selector finds in the block whose autoplay mark it
/// receives, once the page has drawn the change.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${mark}"] ${selector}`)?.focus();
});
"#;

/// 1 to 8 of 24: the rows on screen out of the rows the filters keep.
fn range_line_of(page: usize, shown: usize, total: usize) -> String {
    if total == 0 {
        return String::from("No account");
    }
    let offset = page * PAGE_SIZE;
    let first = offset + 1;
    let last_offset = shown.saturating_sub(1);
    let last = first + last_offset;
    format!("{first} to {last} of {total}")
}

/// The chip that takes the place of a removed one: the next, or else the
/// one before.
fn neighbour_of(filters: &[Filter], kind: FilterKind) -> Option<FilterKind> {
    let kinds: Vec<FilterKind> = filters.iter().map(Filter::kind).collect();
    let index = kinds.iter().position(|candidate| *candidate == kind);
    let Some(index) = index else {
        return kinds.first().copied();
    };
    let next = kinds.get(index + 1);
    if let Some(next) = next {
        return Some(*next);
    }
    let previous_index = index.checked_sub(1)?;
    kinds.get(previous_index).copied()
}

fn chosen_of(result: &[&'static Account], selected: &[&'static str]) -> Vec<&'static Account> {
    let chosen = result
        .iter()
        .filter(|account| selected.contains(&account.id));
    chosen.copied().collect()
}

fn tab_class_of(pressed: Option<&'static str>, view: ViewId) -> String {
    let press_key = format!("view-{}", view.value());
    let is_pressed = pressed == Some(press_key.as_str());
    cn(&[TAB, pressed_quiet_of(is_pressed)])
}

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

/// An accounts table that a plain question filters: the question becomes
/// chips, saved views count what the chips keep, and the person sorts,
/// selects, assigns owners in a bar at the foot, exports a file and reads
/// a summary written from a row.
#[component]
pub fn AiData01() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let timeouts = use_timeouts();
    let mut is_exported = use_signal(|| false);
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let matching = matching_of(&state.filters);
    let result = result_of(&state.filters, state.view, state.sort);
    let page = state.page;
    let rows = page_rows_of(&result, page);
    let total = result.len();
    let page_count = page_count_of(total);
    let page_number = page + 1;
    let is_first_page = page == 0;
    let is_last_page = page_number == page_count;
    let previous_page = page.saturating_sub(1);
    let next_page = page + 1;
    let range_line = range_line_of(page, rows.len(), total);
    let message = spoken_unless(is_autoplaying, &state.spoken);
    let can_replay = session.is_finished() && !is_autoplaying;
    let view_value = state.view.value();
    let filters_now = state.filters.clone();
    let chosen = chosen_of(&result, &state.selected);
    let owners = state.owners.clone();
    // The button that removes the filters leaves with the empty state, so
    // the focus goes back to the question box.
    let act_on_table = move |action: AccountsAction| {
        let clears_filters = action == AccountsAction::FiltersCleared;
        session.act(action);
        if clears_filters {
            focus_later(session.mark(), ASK_FIELD);
        }
    };
    // A chip that is removed takes its button with it: the focus goes to
    // the chip that takes its place, or to the question box.
    let remove_filter = move |kind: FilterKind| {
        let neighbour = neighbour_of(&filters_now, kind);
        session.act(AccountsAction::FilterRemoved(kind));
        let Some(neighbour) = neighbour else {
            focus_later(session.mark(), ASK_FIELD);
            return;
        };
        let selector = format!("[data-filter-remove=\"{}\"]", neighbour.name());
        focus_later(session.mark(), &selector);
    };
    let clear_filters = move |_: ()| {
        session.act(AccountsAction::FiltersCleared);
        focus_later(session.mark(), ASK_FIELD);
    };
    let pick_view = move |value: String| {
        let picked = VIEWS.iter().find(|candidate| candidate.id.value() == value);
        if let Some(picked) = picked {
            session.act(AccountsAction::ViewPicked(picked.id));
        }
    };
    let show_owners = move |_: ()| {
        session.act(AccountsAction::BulkModeSet(BulkMode::Owners));
        focus_later(session.mark(), "[data-bulk-owner]");
    };
    let hide_owners = move |_: ()| {
        session.act(AccountsAction::BulkModeSet(BulkMode::Actions));
        focus_later(session.mark(), "[data-bulk-assign]");
    };
    // The bar leaves once its accounts have their owner, so the focus goes
    // back to the table.
    let assign = move |owner: OwnerId| {
        session.act(AccountsAction::OwnerAssigned(owner));
        focus_later(session.mark(), SELECT_PAGE);
    };
    let clear_selection = move |_: ()| {
        session.act(AccountsAction::SelectionCleared);
        focus_later(session.mark(), SELECT_PAGE);
    };
    let export_selected = move |_: ()| {
        let csv_rows = csv_rows_of(&chosen, &owners);
        download_csv(FILE_NAME, &csv_rows);
        session.act(AccountsAction::Exported);
        is_exported.set(true);
        timeouts.schedule(move || is_exported.set(false), EXPORTED_FOR_MS);
    };
    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "mx-auto flex max-w-6xl flex-col gap-4 p-4 @3xl:gap-5 @3xl:p-8",
                    header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                        div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                            h1 { class: "text-lg font-semibold text-balance", "Accounts" }
                            p { class: "text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs",
                                span { class: "flex items-baseline gap-1",
                                    MotionNumber { value: total as f64 }
                                    {accounts_word_of(total)}
                                }
                                span { aria_hidden: "true", "·" }
                                "As of {TODAY_LABEL}"
                                Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                            }
                        }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Replay",
                        }
                    }
                    AskBar {
                        question: state.question.clone(),
                        has_ask_failed: state.has_ask_failed,
                        filters: state.filters.clone(),
                        pressed,
                        on_type: move |text: String| session.act(AccountsAction::QuestionTyped(text)),
                        on_ask: move |_| session.act(AccountsAction::Asked),
                        on_remove: remove_filter,
                        on_clear: clear_filters,
                    }
                    Tabs {
                        value: view_value.to_string(),
                        on_value_change: pick_view,
                        class: "gap-4",
                        TabsList { aria_label: "Saved views",
                            for candidate in VIEWS.iter() {
                                TabsTab {
                                    key: "{candidate.label}",
                                    value: candidate.id.value(),
                                    class: tab_class_of(pressed, candidate.id),
                                    "{candidate.label}"
                                    span { class: "text-muted-foreground text-xs",
                                        MotionNumber { value: view_count_of(&matching, candidate.id) as f64 }
                                    }
                                }
                            }
                        }
                        // The panel follows the view, so it is drawn again for
                        // each one.
                        for value in [view_value] {
                            TabsPanel {
                                key: "{value}",
                                value,
                                class: "flex flex-col gap-3",
                                div { class: "bg-card hairline-ring ring-border @container min-h-[26.5rem] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                                    AccountsTable {
                                        rows: rows.clone(),
                                        state: state.clone(),
                                        pressed,
                                        on_action: act_on_table,
                                    }
                                }
                                Pagination { class: "items-center justify-between gap-3",
                                    p { class: "text-muted-foreground text-xs tabular-nums",
                                        "{range_line}"
                                    }
                                    PaginationContent {
                                        PaginationItem {
                                            Button {
                                                r#type: "button",
                                                variant: ButtonVariant::Outline,
                                                size: ButtonSize::IconSm,
                                                aria_label: "Go to the previous page",
                                                disabled: is_first_page,
                                                focusable_when_disabled: true,
                                                onclick: move |_| session.act(AccountsAction::PageTurned(previous_page)),
                                                ChevronLeftIcon {}
                                            }
                                        }
                                        PaginationItem {
                                            p { class: "text-muted-foreground px-1 text-xs tabular-nums",
                                                "Page {page_number} of {page_count}"
                                            }
                                        }
                                        PaginationItem {
                                            Button {
                                                r#type: "button",
                                                variant: ButtonVariant::Outline,
                                                size: ButtonSize::IconSm,
                                                aria_label: "Go to the next page",
                                                disabled: is_last_page,
                                                focusable_when_disabled: true,
                                                onclick: move |_| session.act(AccountsAction::PageTurned(next_page)),
                                                ChevronRightIcon {}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    BulkBar {
                        count: state.selected.len(),
                        mode: state.bulk_mode,
                        is_exported: is_exported(),
                        pressed,
                        on_show_owners: show_owners,
                        on_hide_owners: hide_owners,
                        on_assign: assign,
                        on_export: export_selected,
                        on_clear: clear_selection,
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
