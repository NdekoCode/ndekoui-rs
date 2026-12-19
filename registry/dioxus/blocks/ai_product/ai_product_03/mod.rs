pub mod cell_states;
pub mod data;
pub mod leads_table;
pub mod session;
pub mod toolbar;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::pagination::{Pagination, PaginationContent, PaginationItem};
use crate::components::ui::replay_button::ReplayButton;

use self::data::{AGENT, PASS_IDS, lead_of};
use self::leads_table::LeadsTable;
use self::session::{
    LOOP_AFTER_MS, LeadsAction, LeadsState, PAGE_SIZE, TOTAL, enriched_count_of, initial,
    page_count_of, page_rows_of, reducer, resting, result_of, script,
};
use self::toolbar::Toolbar;

const SEARCH_FIELD: &str = "[data-leads-search]";

const SELECT_PAGE: &str = "[data-select-page]";

/// Focuses what the selector finds in the block whose autoplay mark it
/// receives, once the page has drawn the change.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${mark}"] ${selector}`)?.focus();
});
"#;

fn range_line_of(page: usize, shown: usize, total: usize) -> String {
    if total == 0 {
        return String::from("No lead");
    }
    let offset = page * PAGE_SIZE;
    let first = offset + 1;
    let last_offset = shown.saturating_sub(1);
    let last = first + last_offset;
    format!("{first} to {last} of {total}")
}

fn leads_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "lead";
    }
    "leads"
}

fn pass_line_of(state: &LeadsState, enriched: usize) -> String {
    if let Some(id) = state.lit_id {
        let lead = lead_of(id);
        let name = lead.map_or("a lead", |lead| lead.name);
        return format!("Working on {name}");
    }
    if enriched == 0 {
        return String::from("Ready to start");
    }
    if enriched >= PASS_IDS.len() {
        return String::from("Pass finished");
    }
    String::from("Moving to the next lead")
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

/// A leads table an agent enriches row by row: it lights the lead it works
/// on, shimmers the cell it fetches and settles each value as it lands,
/// while the person searches, filters by status and owner, sorts, selects
/// and turns pages.
#[component]
pub fn AiProduct03() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let kept = use_kept_height();
    let state = session.state();
    let is_in_view = session.is_in_view();
    let is_autoplaying = session.is_autoplaying();
    let result = result_of(&state);
    let page = state.page;
    let rows = page_rows_of(&result, page);
    let total = result.len();
    let page_count = page_count_of(total);
    let page_number = page + 1;
    let is_first_page = page == 0;
    let is_last_page = page_number >= page_count;
    let previous_page = page.saturating_sub(1);
    let next_page = page + 1;
    let range_line = range_line_of(page, rows.len(), total);
    let enriched = enriched_count_of(&state);
    let pass_line = pass_line_of(&state, enriched);
    let selected_count = state.selected.len();
    let has_selection = selected_count > 0;
    let message = spoken_unless(is_autoplaying, &state.spoken);
    let can_replay = session.is_finished() && !is_autoplaying;
    let agent_color = series_color_of(AGENT.series);
    // The button of the empty state leaves with it, so the focus goes back
    // to the search field.
    let act_on_table = move |action: LeadsAction| {
        let clears_filters = action == LeadsAction::FiltersCleared;
        session.act(action);
        if clears_filters {
            focus_later(session.mark(), SEARCH_FIELD);
        }
    };
    let clear_selection = move |_: MouseEvent| {
        session.act(LeadsAction::SelectionCleared);
        focus_later(session.mark(), SELECT_PAGE);
    };
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "bg-background text-foreground @container min-h-[52rem] w-full @3xl:min-h-[46rem]",
            div { class: "mx-auto flex max-w-6xl flex-col gap-4 p-4 @3xl:p-8",
                header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                    div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                        h2 { class: "text-lg font-semibold text-balance", "Leads" }
                        p { class: "text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs",
                            span { class: "flex items-baseline gap-1",
                                MotionNumber { value: total as f64 }
                                {leads_word_of(total)}
                            }
                            Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                        }
                    }
                    ReplayButton {
                        is_shown: can_replay,
                        on_replay: move |_| session.restart(),
                        label: "Replay",
                    }
                }
                section {
                    aria_label: "Agent pass",
                    class: "bg-foreground/[0.04] flex flex-wrap items-center gap-x-3 gap-y-1 rounded-lg px-3 py-2",
                    MeshTile {
                        seed: AGENT.name,
                        color: agent_color,
                        size: MeshTileSize::Md,
                    }
                    p { class: "flex items-baseline gap-1 text-[13px]",
                        "{AGENT.name} enriched"
                        MotionNumber { value: enriched as f64, class: "font-medium" }
                        "of {TOTAL} leads"
                    }
                    span { class: "text-muted-foreground ms-auto text-xs",
                        Swap { swap_key: pass_line.clone(), "{pass_line}" }
                    }
                }
                Toolbar {
                    query: state.query.clone(),
                    status: state.status,
                    owner: state.owner,
                    on_query: move |text: String| session.act(LeadsAction::QueryTyped(text)),
                    on_status: move |picked| session.act(LeadsAction::StatusPicked(picked)),
                    on_owner: move |picked| session.act(LeadsAction::OwnerPicked(picked)),
                }
                Fold { open: has_selection,
                    div { class: "flex items-center gap-2 text-[13px]",
                        span { class: "tabular-nums", "{selected_count} selected" }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            onclick: clear_selection,
                            class: "text-muted-foreground",
                            "Clear selection"
                        }
                    }
                }
                div { class: "bg-card hairline-ring ring-border @container min-h-[26.5rem] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                    LeadsTable {
                        rows,
                        state: state.clone(),
                        is_active: is_in_view,
                        on_action: act_on_table,
                    }
                }
                Pagination { class: "items-center justify-between gap-3",
                    p { class: "text-muted-foreground text-xs tabular-nums", "{range_line}" }
                    PaginationContent {
                        PaginationItem {
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::IconSm,
                                aria_label: "Go to the previous page",
                                disabled: is_first_page,
                                focusable_when_disabled: true,
                                onclick: move |_| session.act(LeadsAction::PageTurned(previous_page)),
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
                                onclick: move |_| session.act(LeadsAction::PageTurned(next_page)),
                                ChevronRightIcon {}
                            }
                        }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
