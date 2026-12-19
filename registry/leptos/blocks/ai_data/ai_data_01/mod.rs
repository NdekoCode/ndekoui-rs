pub mod accounts_table;
pub mod ask;
pub mod ask_bar;
pub mod bulk_bar;
pub mod csv;
pub mod data;
pub mod session;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon};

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
    AccountsAction, BulkMode, LOOP_AFTER_MS, PAGE_SIZE, VIEWS, View, accounts_word_of, initial,
    matching_of, page_count_of, page_rows_of, reducer, resting, result_of, script, view_count_of,
};

const FILE_NAME: &str = "accounts.csv";

const EXPORTED_FOR_MS: u64 = 1600;

const ASK_FIELD: &str = "[data-ask-field]";

const SELECT_PAGE: &str = "[data-select-page]";

const TAB: &str = "transition-[color,background-color,scale]";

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

fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let Ok(Some(target)) = root.query_selector(selector) else {
        return;
    };
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || focus_in(root, &selector));
}

/// An accounts table that a plain question filters: the question becomes
/// chips, saved views count what the chips keep, and the person sorts,
/// selects, assigns owners in a bar at the foot, exports a file and reads
/// a summary written from a row.
#[component]
pub fn AiData01() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let timeouts = use_timeouts();
    let is_exported = RwSignal::new(false);
    let filters = Memo::new(move |_| state.with(|current| current.filters.clone()));
    let view_id = Memo::new(move |_| state.with(|current| current.view));
    let sort = Memo::new(move |_| state.with(|current| current.sort));
    let page = Memo::new(move |_| state.with(|current| current.page));
    let matching = Memo::new(move |_| filters.with(|current| matching_of(current)));
    let result = Memo::new(move |_| {
        let view = view_id.get();
        let order = sort.get();
        filters.with(|current| result_of(current, view, order))
    });
    let rows = Memo::new(move |_| {
        let current_page = page.get();
        result.with(|accounts| page_rows_of(accounts, current_page))
    });
    let total = Memo::new(move |_| result.with(Vec::len));
    let total_value = Signal::derive(move || total.get() as f64);
    let total_word = move || accounts_word_of(total.get());
    let page_count = Memo::new(move |_| page_count_of(total.get()));
    let page_line = move || {
        let page_number = page.get() + 1;
        let count = page_count.get();
        format!("Page {page_number} of {count}")
    };
    let is_first_page = Signal::derive(move || page.get() == 0);
    let is_last_page = Signal::derive(move || {
        let page_number = page.get() + 1;
        page_number == page_count.get()
    });
    let range_line = move || {
        let shown = rows.with(Vec::len);
        range_line_of(page.get(), shown, total.get())
    };
    let message = Signal::derive(move || {
        let spoken = state.with(|current| current.spoken.clone());
        let said = spoken_unless(is_autoplaying.get(), &spoken);
        said.to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let question = Signal::derive(move || state.with(|current| current.question.clone()));
    let has_ask_failed = Signal::derive(move || state.with(|current| current.has_ask_failed));
    let selected_count = Signal::derive(move || state.with(|current| current.selected.len()));
    let bulk_mode = Signal::derive(move || state.with(|current| current.bulk_mode));
    let view_value = Signal::derive(move || view_id.get().value().to_string());
    // The button that removes the filters leaves with the empty state, so
    // the focus goes back to the question box.
    let act_on_table = Callback::new(move |action: AccountsAction| {
        let clears_filters = action == AccountsAction::FiltersCleared;
        act.run(action);
        if clears_filters {
            focus_later(node_ref, ASK_FIELD.to_string());
        }
    });
    let on_type = Callback::new(move |text: String| act.run(AccountsAction::QuestionTyped(text)));
    let on_ask = Callback::new(move |()| act.run(AccountsAction::Asked));
    // A chip that is removed takes its button with it: the focus goes to
    // the chip that takes its place, or to the question box.
    let remove_filter = Callback::new(move |kind: FilterKind| {
        let neighbour = filters.with_untracked(|current| neighbour_of(current, kind));
        act.run(AccountsAction::FilterRemoved(kind));
        let Some(neighbour) = neighbour else {
            focus_later(node_ref, ASK_FIELD.to_string());
            return;
        };
        let selector = format!("[data-filter-remove=\"{}\"]", neighbour.name());
        focus_later(node_ref, selector);
    });
    let clear_filters = Callback::new(move |()| {
        act.run(AccountsAction::FiltersCleared);
        focus_later(node_ref, ASK_FIELD.to_string());
    });
    let pick_view = Callback::new(move |value: String| {
        let picked = VIEWS.iter().find(|candidate| candidate.id.value() == value);
        if let Some(picked) = picked {
            act.run(AccountsAction::ViewPicked(picked.id));
        }
    });
    let show_owners = Callback::new(move |()| {
        act.run(AccountsAction::BulkModeSet(BulkMode::Owners));
        focus_later(node_ref, String::from("[data-bulk-owner]"));
    });
    let hide_owners = Callback::new(move |()| {
        act.run(AccountsAction::BulkModeSet(BulkMode::Actions));
        focus_later(node_ref, String::from("[data-bulk-assign]"));
    });
    // The bar leaves once its accounts have their owner, so the focus goes
    // back to the table.
    let assign = Callback::new(move |owner: OwnerId| {
        act.run(AccountsAction::OwnerAssigned(owner));
        focus_later(node_ref, SELECT_PAGE.to_string());
    });
    let clear_selection = Callback::new(move |()| {
        act.run(AccountsAction::SelectionCleared);
        focus_later(node_ref, SELECT_PAGE.to_string());
    });
    let export_selected = Callback::new(move |()| {
        let chosen = result.with_untracked(|accounts| {
            state.with_untracked(|current| chosen_of(accounts, &current.selected))
        });
        let csv_rows = state.with_untracked(|current| csv_rows_of(&chosen, &current.owners));
        download_csv(FILE_NAME, &csv_rows);
        act.run(AccountsAction::Exported);
        is_exported.set(true);
        timeouts.schedule(move || is_exported.set(false), EXPORTED_FOR_MS);
    });
    let turn_back = move |_: ev::MouseEvent| {
        let previous = page.get_untracked().saturating_sub(1);
        act.run(AccountsAction::PageTurned(previous));
    };
    let turn_on = move |_: ev::MouseEvent| {
        let next = page.get_untracked() + 1;
        act.run(AccountsAction::PageTurned(next));
    };
    let view_tab = move |candidate: &'static View| {
        let id = candidate.id;
        let press_key = format!("view-{}", id.value());
        let tab_class = Signal::derive(move || {
            let is_pressed = pressed.get() == Some(press_key.as_str());
            cn(&[TAB, pressed_quiet_of(is_pressed)])
        });
        let count = Signal::derive(move || {
            let in_view = matching.with(|current| view_count_of(current, id));
            in_view as f64
        });
        view! {
            <TabsTab value=id.value() class=tab_class>
                {candidate.label}
                <span class="text-muted-foreground text-xs">
                    <MotionNumber value=count />
                </span>
            </TabsTab>
        }
    };
    // The panel follows the view, so it is drawn again for each one.
    let panel = move || {
        let value = view_id.get().value();
        view! {
            <TabsPanel value=value class="flex flex-col gap-3">
                <div class="bg-card hairline-ring ring-border @container min-h-[26.5rem] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                    <AccountsTable
                        rows=Signal::from(rows)
                        state=state
                        pressed=pressed
                        on_action=act_on_table
                    />
                </div>
                <Pagination class="items-center justify-between gap-3">
                    <p class="text-muted-foreground text-xs tabular-nums">{range_line}</p>
                    <PaginationContent>
                        <PaginationItem>
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Outline
                                size=ButtonSize::IconSm
                                attr:aria-label="Go to the previous page"
                                disabled=is_first_page
                                focusable_when_disabled=true
                                on_click=turn_back
                            >
                                <ChevronLeftIcon />
                            </Button>
                        </PaginationItem>
                        <PaginationItem>
                            <p class="text-muted-foreground px-1 text-xs tabular-nums">{page_line}</p>
                        </PaginationItem>
                        <PaginationItem>
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Outline
                                size=ButtonSize::IconSm
                                attr:aria-label="Go to the next page"
                                disabled=is_last_page
                                focusable_when_disabled=true
                                on_click=turn_on
                            >
                                <ChevronRightIcon />
                            </Button>
                        </PaginationItem>
                    </PaginationContent>
                </Pagination>
            </TabsPanel>
        }
    };

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=node_ref
                class="bg-background text-foreground @container min-h-dvh w-full"
            >
                <div class="mx-auto flex max-w-6xl flex-col gap-4 p-4 @3xl:gap-5 @3xl:p-8">
                    <header class="flex flex-wrap items-center gap-x-3 gap-y-2">
                        <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                            <h1 class="text-lg font-semibold text-balance">"Accounts"</h1>
                            <p class="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
                                <span class="flex items-baseline gap-1">
                                    <MotionNumber value=total_value />
                                    {total_word}
                                </span>
                                <span aria-hidden="true">"·"</span>
                                "As of "
                                {TODAY_LABEL}
                                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                            </p>
                        </div>
                        <ReplayButton is_shown=can_replay on_replay=session.restart label="Replay" />
                    </header>
                    <AskBar
                        question=question
                        has_ask_failed=has_ask_failed
                        filters=Signal::from(filters)
                        pressed=pressed
                        on_type=on_type
                        on_ask=on_ask
                        on_remove=remove_filter
                        on_clear=clear_filters
                    />
                    <Tabs value=view_value on_value_change=pick_view class="gap-4">
                        <TabsList attr:aria-label="Saved views">
                            {VIEWS.iter().map(view_tab).collect_view()}
                        </TabsList>
                        {panel}
                    </Tabs>
                    <BulkBar
                        count=selected_count
                        mode=bulk_mode
                        is_exported=Signal::from(is_exported)
                        pressed=pressed
                        on_show_owners=show_owners
                        on_hide_owners=hide_owners
                        on_assign=assign
                        on_export=export_selected
                        on_clear=clear_selection
                    />
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
