pub mod account_graph;
pub mod agent_runs;
pub mod app_sidebar;
pub mod count_up;
pub mod data;
pub mod day_strip;
pub mod figure_band;
pub mod graph_engine;
pub mod graph_layouts;
pub mod graph_node;
pub mod lead_trend;
pub mod morph_path;
pub mod page_header;
pub mod pipeline_funnel;
pub mod roving;
pub mod session;
pub mod todo_list;

use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

use self::account_graph::AccountGraph;
use self::agent_runs::AgentRuns;
use self::app_sidebar::AppSidebar;
use self::data::{RunId, SectionId};
use self::day_strip::DayStrip;
use self::figure_band::FigureBand;
use self::graph_layouts::LayoutId;
use self::lead_trend::LeadTrend;
use self::page_header::PageHeader;
use self::pipeline_funnel::PipelineFunnel;
use self::session::{
    CrmAction, Decision, LOOP_AFTER_MS, initial, open_task_count, reducer, resting, script,
};
use self::todo_list::TodoList;

/// The width of the `@3xl` container variant: under it the sections live in a sheet.
const SHEET_BELOW_REM: f64 = 48.0;

const SCROLL_MARGIN_PX: f64 = 16.0;

const SHEET_CLOSE: &str = "[data-sheet-close=\"sections\"]";

const MENU_OPEN: &str = "[data-menu-open]";

const MAIN: &str = "bg-background @3xl:hairline-ring @3xl:ring-border flex min-w-0 flex-1 flex-col overflow-hidden @3xl:rounded-xl @3xl:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// Focuses what the selector finds in the block whose autoplay mark it receives, once the page
/// has drawn the change.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${mark}"] ${selector}`)?.focus();
});
"#;

/// Scrolls the page of the block to a section, which lands a margin under the top of the page.
/// It takes the block's autoplay mark, the section's id, the scroll behaviour and the margin.
/// The page is the `div` of `main` that scrolls.
const SCROLL_TO_SECTION: &str = r#"
const [mark, sectionId, behavior, margin] = await dioxus.recv();
const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
const scroller = root ? root.querySelector("main > div") : null;
const target = root ? root.querySelector(`[data-section="${sectionId}"]`) : null;
if (!scroller || !target) {
  return;
}
const scrollerTop = scroller.getBoundingClientRect().top;
const targetTop = target.getBoundingClientRect().top;
const offset = targetTop - scrollerTop + scroller.scrollTop;
const top = Math.max(offset - margin, 0);
scroller.scrollTo({ top, behavior });
"#;

/// Dioxus writes `inert="false"` for `false`, which the browser reads as inert too, so a page
/// that is not inert has no attribute at all.
fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
}

/// Focuses the element `selector` finds in the block, once the page has drawn the change.
fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

fn scroll_to_section(mark: Option<String>, id: SectionId, should_reduce_motion: bool) {
    let Some(mark) = mark else {
        return;
    };
    let behavior = scroll_behavior_of(should_reduce_motion);
    let script = document::eval(SCROLL_TO_SECTION);
    let _ = script.send((mark, id.value(), behavior, SCROLL_MARGIN_PX));
}

fn run_selector_of(id: RunId) -> String {
    format!("[data-run=\"{}\"]", id.value())
}

/// The node to pick next: none when the node picked is pressed again.
fn node_after(selected_id: Option<&'static str>, id: &'static str) -> Option<&'static str> {
    if selected_id == Some(id) {
        return None;
    }
    Some(id)
}

/// The day to pick next: none when the day picked is pressed again.
fn day_after(day_index: Option<usize>, index: usize) -> Option<usize> {
    if day_index == Some(index) {
        return None;
    }
    Some(index)
}

/// A sales overview for a small CRM team: key figures that count up, a graph of accounts and
/// their people that changes layout, the agent's runs with a request to answer, the tasks, the
/// pipeline, new leads by week and the next fourteen days. Under the `@3xl` step the sections
/// live in a sheet.
#[component]
pub fn Application15() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let shell = use_is_narrow(SHEET_BELOW_REM);
    let mut active_id = use_signal(|| SectionId::Overview);
    let should_reduce_motion = use_prefers_reduced_motion();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let is_narrow = shell.is_narrow();
    let is_sheet_shown = is_narrow && state.is_sidebar_open;
    let can_replay = session.is_finished() && !is_autoplaying;
    let message = spoken_unless(is_autoplaying, &state.spoken);
    let open_count = open_task_count(&state);
    let selected_id = state.selected_id;
    let day_index = state.day_index;
    let page_inert = inert_of(is_sheet_shown);
    let open_sidebar = move |_: ()| {
        session.act(CrmAction::Sidebar(true));
        focus_later(session.mark(), SHEET_CLOSE);
    };
    let close_sidebar = move |_: ()| {
        session.act(CrmAction::Sidebar(false));
        focus_later(session.mark(), MENU_OPEN);
    };
    let navigate = move |id: SectionId| {
        active_id.set(id);
        scroll_to_section(session.mark(), id, should_reduce_motion());
        if is_sheet_shown {
            close_sidebar(());
        }
    };
    let change_layout = move |layout: LayoutId| session.act(CrmAction::LayoutSet(layout));
    let select_node = move |id: &'static str| {
        let next = node_after(selected_id, id);
        session.act(CrmAction::NodeSelected(next));
    };
    let clear_node = move |_: ()| session.act(CrmAction::NodeSelected(None));
    let select_day = move |index: usize| {
        let next = day_after(day_index, index);
        session.act(CrmAction::DaySelected(next));
    };
    let toggle_task = move |id: &'static str| session.act(CrmAction::TaskToggled(id));
    // The two buttons leave the row, so the focus goes to the row, which now says what was
    // decided.
    let decide = move |(id, decision): (RunId, Decision)| {
        session.act(CrmAction::Decided(id, decision));
        let selector = run_selector_of(id);
        focus_later(session.mark(), &selector);
    };
    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                "data-ndekoui-narrow": shell.mark(),
                onmounted: move |event| {
                    session.on_mounted(event.clone());
                    shell.on_mounted(event);
                },
                class: "bg-sidebar text-foreground @container min-h-dvh w-full",
                div { class: "relative flex h-dvh min-h-[40rem] overflow-hidden",
                    div {
                        inert: page_inert,
                        class: "flex min-w-0 flex-1 @3xl:p-2",
                        aside {
                            "aria-label": "Sections",
                            class: "hidden w-56 shrink-0 pe-2 @3xl:flex",
                            if !is_narrow {
                                AppSidebar {
                                    active_id: active_id(),
                                    on_navigate: navigate,
                                }
                            }
                        }
                        main { class: MAIN,
                            PageHeader {
                                can_replay,
                                on_replay: move |_| session.restart(),
                                on_open_menu: open_sidebar,
                            }
                            div { class: "@container/page min-h-0 flex-1 overflow-y-auto",
                                div { class: "mx-auto flex w-full max-w-6xl flex-col gap-4 px-3 pt-1 pb-6 @3xl/page:px-4",
                                    div { class: "grid gap-4 @4xl/page:grid-cols-[minmax(0,1fr)_21rem]",
                                        div { class: "flex min-w-0 flex-col gap-4",
                                            FigureBand { is_loaded: state.is_loaded }
                                            AccountGraph {
                                                layout: state.layout,
                                                selected_id,
                                                pressed: session.pressed(),
                                                is_active: session.is_in_view(),
                                                on_layout_change: change_layout,
                                                on_select: select_node,
                                                on_clear: clear_node,
                                            }
                                        }
                                        div { class: "flex min-w-0 flex-col gap-4",
                                            AgentRuns {
                                                runs: state.runs,
                                                pressed: session.pressed(),
                                                on_decide: decide,
                                            }
                                            TodoList {
                                                task_ids: state.task_ids.clone(),
                                                done_task_ids: state.done_task_ids.clone(),
                                                open_count,
                                                pressed: session.pressed(),
                                                on_toggle: toggle_task,
                                            }
                                        }
                                    }
                                    div { class: "grid gap-4 @2xl/page:grid-cols-2",
                                        PipelineFunnel { counts: state.stage_counts }
                                        LeadTrend {}
                                    }
                                    DayStrip {
                                        day_index,
                                        pressed: session.pressed(),
                                        on_select: select_day,
                                    }
                                }
                            }
                        }
                    }
                    InlineSheet {
                        name: "sections",
                        label: "Sections of the overview",
                        close_label: "Close the sections",
                        side: InlineSheetSide::Start,
                        is_open: is_sheet_shown,
                        class: "@3xl:hidden",
                        panel_class: "bg-sidebar gap-1 p-3",
                        on_close: close_sidebar,
                        if is_narrow {
                            AppSidebar { active_id: active_id(), on_navigate: navigate }
                        }
                    }
                    LiveRegion { message }
                }
            }
        }
    }
}
