pub mod accounts_table;
pub mod ask;
pub mod ask_bar;
pub mod bulk_bar;
pub mod csv;
pub mod data;
pub mod session;

use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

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

fn tab_look() -> Look {
    Look::new().transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
}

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

fn tab_look_of(pressed: Option<&'static str>, view: ViewId) -> Look {
    let press_key = format!("view-{}", view.value());
    let is_pressed = pressed == Some(press_key.as_str());
    cn([tab_look(), pressed_quiet_of(is_pressed)])
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

pub struct AiData01 {
    key: Key,
}

component!(AiData01);
ndekoui_gpui::default_new!(AiData01);

#[allow(dead_code)]
impl AiData01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiData01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let timeouts = use_timeouts(window, cx);
        let is_exported = use_signal(window, cx, || false);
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
        let act_on_table = {
            let session = session.clone();
            move |action: AccountsAction| {
                let clears_filters = action == AccountsAction::FiltersCleared;
                session.act(action);
                if clears_filters {
                    focus_later(ASK_FIELD);
                }
            }
        };
        let remove_filter = {
            let session = session.clone();
            move |kind: FilterKind| {
                let neighbour = neighbour_of(&filters_now, kind);
                session.act(AccountsAction::FilterRemoved(kind));
                let Some(neighbour) = neighbour else {
                    focus_later(ASK_FIELD);
                    return;
                };
                let selector = format!("[data-filter-remove=\"{}\"]", neighbour.name());
                focus_later(&selector);
            }
        };
        let clear_filters = {
            let session = session.clone();
            move |_: ()| {
                session.act(AccountsAction::FiltersCleared);
                focus_later(ASK_FIELD);
            }
        };
        let pick_view = {
            let session = session.clone();
            move |value: String| {
                let picked = VIEWS.iter().find(|candidate| candidate.id.value() == value);
                if let Some(picked) = picked {
                    session.act(AccountsAction::ViewPicked(picked.id));
                }
            }
        };
        let show_owners = {
            let session = session.clone();
            move |_: ()| {
                session.act(AccountsAction::BulkModeSet(BulkMode::Owners));
                focus_later("[data-bulk-owner]");
            }
        };
        let hide_owners = {
            let session = session.clone();
            move |_: ()| {
                session.act(AccountsAction::BulkModeSet(BulkMode::Actions));
                focus_later("[data-bulk-assign]");
            }
        };
        let assign = {
            let session = session.clone();
            move |owner: OwnerId| {
                session.act(AccountsAction::OwnerAssigned(owner));
                focus_later(SELECT_PAGE);
            }
        };
        let clear_selection = {
            let session = session.clone();
            move |_: ()| {
                session.act(AccountsAction::SelectionCleared);
                focus_later(SELECT_PAGE);
            }
        };
        let export_selected = {
            let is_exported = is_exported.clone();
            let session = session.clone();
            move |_: ()| {
                let csv_rows = csv_rows_of(&chosen, &owners);
                download_csv(FILE_NAME, &csv_rows);
                session.act(AccountsAction::Exported);
                is_exported.set(true);
                timeouts.schedule(
                    {
                        let is_exported = is_exported.clone();
                        move || is_exported.set(false)
                    },
                    EXPORTED_FOR_MS,
                );
            }
        };
        ClockGate::new()
            .is_active(session.is_in_view())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().background)
                            .text_color(theme().foreground)
                            .container()
                            .min_h(vh(100.0))
                            .w_full(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(72.0))
                                    .flex_col()
                                    .gap_4()
                                    .p_4()
                                    .at_container(px(768.0), |look| look.gap_5().p_8()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_3()
                                            .gap_y_2(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_lg()
                                                            .line_height(rems(1.75))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .balance(),
                                                    )
                                                    .child("Accounts"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .flex()
                                                            .flex_wrap()
                                                            .items_center()
                                                            .gap_x_2()
                                                            .gap_y_1()
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().flex().items_baseline().gap_1())
                                                            .child(MotionNumber::new().value(total as f64))
                                                            .child(accounts_word_of(total)),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new())
                                                            .data("aria-hidden", true)
                                                            .child("·"),
                                                    )
                                                    .child(format!("As of {TODAY_LABEL}"))
                                                    .child(
                                                        Badge::new()
                                                            .variant(BadgeVariant::Secondary)
                                                            .child("Illustrative"),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay({
                                                let session = session.clone();
                                                move |_| session.restart()
                                            })
                                            .label("Replay"),
                                    ),
                            )
                            .child(
                                AskBar::new(state.filters.clone())
                                    .question(state.question.clone())
                                    .has_ask_failed(state.has_ask_failed)
                                    .pressed(pressed)
                                    .on_type({
                                        let session = session.clone();
                                        move |text: String| {
                                            session.act(AccountsAction::QuestionTyped(text))
                                        }
                                    })
                                    .on_ask({
                                        let session = session.clone();
                                        move |_| session.act(AccountsAction::Asked)
                                    })
                                    .on_remove(remove_filter)
                                    .on_clear(clear_filters),
                            )
                            .child(
                                Tabs::new()
                                    .look(Look::new().gap_4())
                                    .value(view_value.to_string())
                                    .on_value_change(pick_view)
                                    .child(
                                        TabsList::new()
                                            .aria_label("Saved views")
                                            .children(
                                                VIEWS
                                                    .iter()
                                                    .map(|candidate| {
                                                        TabsTab::new()
                                                            .key(candidate.label)
                                                            .look(tab_look_of(pressed, candidate.id))
                                                            .value(candidate.id.value())
                                                            .child(candidate.label)
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().muted_foreground)
                                                                            .text_xs()
                                                                            .line_height(rems(1.0)),
                                                                    )
                                                                    .child(
                                                                        MotionNumber::new()
                                                                            .value(view_count_of(&matching, candidate.id) as f64),
                                                                    ),
                                                            )
                                                    }),
                                            ),
                                    )
                                    .children(
                                        [view_value]
                                            .into_iter()
                                            .map(|value| {
                                                TabsPanel::new()
                                                    .key(value)
                                                    .look(Look::new().flex().flex_col().gap_3())
                                                    .value(value)
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .bg(theme().card)
                                                                    .ring(theme().hairline, theme().border)
                                                                    .container()
                                                                    .min_h(rems(26.5))
                                                                    .overflow_hidden()
                                                                    .rounded(theme().radius_xl)
                                                                    .shadow_css(
                                                                        &[
                                                                            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                                                                .blur_radius(px(2.0)),
                                                                        ],
                                                                    ),
                                                            )
                                                            .child(
                                                                AccountsTable::new(rows.clone(), state.clone())
                                                                    .pressed(pressed)
                                                                    .on_action(act_on_table),
                                                            ),
                                                    )
                                                    .child(
                                                        Pagination::new()
                                                            .look(Look::new().items_center().justify_between().gap_3())
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().muted_foreground)
                                                                            .text_xs()
                                                                            .line_height(rems(1.0))
                                                                            .tabular(),
                                                                    )
                                                                    .child(range_line.clone()),
                                                            )
                                                            .child(
                                                                PaginationContent::new()
                                                                    .child(
                                                                        PaginationItem::new()
                                                                            .child(
                                                                                Button::new()
                                                                                    .r#type("button")
                                                                                    .variant(ButtonVariant::Outline)
                                                                                    .size(ButtonSize::IconSm)
                                                                                    .aria_label("Go to the previous page")
                                                                                    .disabled(is_first_page)
                                                                                    .focusable_when_disabled(true)
                                                                                    .on_click({
                                                                                        let previous_page = previous_page.clone();
                                                                                        let session = session.clone();
                                                                                        move |_| {
                                                                                            session.act(AccountsAction::PageTurned(previous_page))
                                                                                        }
                                                                                    })
                                                                                    .child(ChevronLeftIcon::new()),
                                                                            ),
                                                                    )
                                                                    .child(
                                                                        PaginationItem::new()
                                                                            .child(
                                                                                div()
                                                                                    .look(
                                                                                        Look::new()
                                                                                            .text_color(theme().muted_foreground)
                                                                                            .px_1()
                                                                                            .text_xs()
                                                                                            .line_height(rems(1.0))
                                                                                            .tabular(),
                                                                                    )
                                                                                    .child(format!("Page {page_number} of {page_count}")),
                                                                            ),
                                                                    )
                                                                    .child(
                                                                        PaginationItem::new()
                                                                            .child(
                                                                                Button::new()
                                                                                    .r#type("button")
                                                                                    .variant(ButtonVariant::Outline)
                                                                                    .size(ButtonSize::IconSm)
                                                                                    .aria_label("Go to the next page")
                                                                                    .disabled(is_last_page)
                                                                                    .focusable_when_disabled(true)
                                                                                    .on_click({
                                                                                        let next_page = next_page.clone();
                                                                                        let session = session.clone();
                                                                                        move |_| session.act(AccountsAction::PageTurned(next_page))
                                                                                    })
                                                                                    .child(ChevronRightIcon::new()),
                                                                            ),
                                                                    ),
                                                            ),
                                                    )
                                            }),
                                    ),
                            )
                            .child(
                                BulkBar::new(state.bulk_mode)
                                    .count(state.selected.len())
                                    .is_exported(is_exported())
                                    .pressed(pressed)
                                    .on_show_owners(show_owners)
                                    .on_hide_owners(hide_owners)
                                    .on_assign(assign)
                                    .on_export(export_selected)
                                    .on_clear(clear_selection),
                            ),
                    )
                    .child(LiveRegion::new().message(message.to_string()))
                    .child(session.probe()),
            )
    }
}
