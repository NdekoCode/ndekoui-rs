pub mod agent_parts;
pub mod approval_block;
pub mod board;
pub mod budget;
pub mod data;
pub mod fleet;
pub mod graph;
pub mod model;
pub mod monitor;
pub mod page_header;
pub mod panel;
pub mod session;
pub mod waterfall;

use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_session::use_session;
use crate::components::lib::agent_run::{
    ApprovalDecision, RunSnapshot, RunStatus, pending_approvals_of,
};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

use self::board::Board;
use self::budget::Budget;
use self::data::{DECLINED_LINE, POSTED_LINE};
use self::fleet::Fleet;
use self::graph::Graph;
use self::monitor::Monitor;
use self::page_header::{PageHeader, SlimBar, use_condensed_header};
use self::session::{OpsAction, ScrollTarget, session};
use self::waterfall::Waterfall;

/// The slim bar covers the top of the page once it has condensed: a panel
/// brought into view stops below it.
const SCROLL_MARGIN_PX: f64 = 64.0;

/// One column under 48rem, two from there, three from 64rem. The grid
/// names the places of the panels, so their order in the page stays the
/// order a phone reads them in.
const PANELS: &str = "grid grid-cols-1 gap-4 @3xl:grid-cols-2 @3xl:[grid-template-areas:'monitor_budget'_'graph_graph'_'fleet_fleet'_'waterfall_waterfall'_'board_board'] @5xl:grid-cols-3 @5xl:[grid-template-areas:'monitor_graph_graph'_'budget_waterfall_waterfall'_'fleet_board_board']";

/// Scrolls the block's scroller, the inner div of its frame, to the top or
/// to the fleet panel. It takes the block's autoplay mark, the target, the
/// scroll behaviour and the height the slim bar covers.
const SCROLL_TO: &str = r#"
const [mark, target, behavior, margin] = await dioxus.recv();
const scroller = document.querySelector(`[data-ndekoui-autoplay="${mark}"] > div > div`);
if (!scroller) {
  return;
}
let top = 0;
const panel = scroller.querySelector('[data-panel="fleet"]');
if (target === "fleet" && panel) {
  const panelTop = panel.getBoundingClientRect().top;
  const scrollerTop = scroller.getBoundingClientRect().top;
  const offset = panelTop - scrollerTop + scroller.scrollTop;
  top = Math.max(0, offset - margin);
}
scroller.scrollTo({ top, behavior });
"#;

/// Focuses what the selector finds in the block whose autoplay mark it
/// receives, once the page has drawn the change.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
  root?.querySelector(selector)?.focus();
});
"#;

fn target_name_of(target: ScrollTarget) -> &'static str {
    match target {
        ScrollTarget::Top => "top",
        ScrollTarget::Fleet => "fleet",
    }
}

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
}

/// Scrolls the block `mark` names to `target`.
fn scroll_to(mark: Option<String>, target: ScrollTarget, should_reduce_motion: bool) {
    let Some(mark) = mark else {
        return;
    };
    let name = target_name_of(target);
    let behavior = scroll_behavior_of(should_reduce_motion);
    let script = document::eval(SCROLL_TO);
    let _ = script.send((mark, name, behavior, SCROLL_MARGIN_PX));
}

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(mark: Option<String>, selector: &'static str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

fn announcement_of(run: &RunSnapshot) -> String {
    let pending = pending_approvals_of(run);
    if let Some(first) = pending.first() {
        return format!("{}. Allow or deny it", first.title);
    }
    if run.status == RunStatus::Done {
        return format!("The run is done. {POSTED_LINE}");
    }
    if run.status == RunStatus::Cancelled {
        return DECLINED_LINE.to_string();
    }
    String::new()
}

/// A run of five agents closing a month of accounts, on one page: what
/// each does, what it spends, where the plan stands, and the one request
/// that waits on a person. Nothing calls a network.
#[component]
pub fn Application07() -> Element {
    let session = use_session(session());
    let should_reduce_motion = use_prefers_reduced_motion();
    let mark = session.mark();
    let is_condensed = use_condensed_header(mark.clone());
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let can_replay = session.is_finished() && !is_autoplaying;
    let announcement = announcement_of(&state.run);
    let message = spoken_unless(is_autoplaying, &announcement).to_string();
    let reduce = should_reduce_motion();
    // Effects run once the page has the render, and never on the server.
    let scroll = use_reactive((&state.scroll_target, &reduce), move |(target, reduce)| {
        scroll_to(session.mark(), target, reduce);
    });
    use_effect(scroll);
    // The two buttons leave with the request, so the focus goes to what
    // replaces them: the line that says what was decided.
    let decide = move |decision: ApprovalDecision| {
        session.act(OpsAction::Decided(decision));
        focus_later(session.mark(), "[data-request]");
    };
    let pick_agent = move |id: String| {
        let current = session.state();
        let is_picked = current.focus_agent_id.as_deref() == Some(id.as_str());
        if is_picked {
            session.act(OpsAction::Focused(None));
            return;
        }
        session.act(OpsAction::Focused(Some(id)));
    };
    let review = move |()| focus_later(session.mark(), "[data-approval]");
    let run = state.run;
    let focus = state.focus_agent_id;

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": mark,
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "relative h-dvh min-h-[40rem] overflow-hidden",
                    div {
                        onwheel: move |_| session.take_over(),
                        class: "relative h-full overflow-y-auto",
                        SlimBar {
                            run: run.clone(),
                            is_condensed: is_condensed(),
                            can_replay,
                            on_replay: move |()| session.restart(),
                        }
                        div { class: "mx-auto flex w-full max-w-[90rem] flex-col gap-5 px-3 pb-8 @xl:px-5",
                            PageHeader {
                                run: run.clone(),
                                can_replay,
                                on_replay: move |()| session.restart(),
                            }
                            div { class: PANELS,
                                Monitor {
                                    run: run.clone(),
                                    focus_agent_id: focus.clone(),
                                    pressed,
                                    on_decide: decide,
                                    class: "@3xl:[grid-area:monitor]",
                                }
                                Budget {
                                    run: run.clone(),
                                    focus_agent_id: focus.clone(),
                                    class: "@3xl:[grid-area:budget]",
                                }
                                Graph {
                                    run: run.clone(),
                                    focus_agent_id: focus.clone(),
                                    on_focus_agent: pick_agent,
                                    class: "@3xl:[grid-area:graph]",
                                }
                                Fleet {
                                    run: run.clone(),
                                    focus_agent_id: focus.clone(),
                                    pressed,
                                    on_focus_agent: pick_agent,
                                    class: "@3xl:[grid-area:fleet]",
                                }
                                Waterfall {
                                    run: run.clone(),
                                    focus_agent_id: focus.clone(),
                                    class: "@3xl:[grid-area:waterfall]",
                                }
                                Board {
                                    run: run.clone(),
                                    focus_agent_id: focus.clone(),
                                    on_review: review,
                                    class: "@3xl:[grid-area:board]",
                                }
                            }
                        }
                    }
                    LiveRegion { message }
                }
            }
        }
    }
}
