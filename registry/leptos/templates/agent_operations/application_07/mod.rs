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

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlDivElement, HtmlElement, ScrollBehavior, ScrollToOptions};
use ndekoui_leptos::use_prefers_reduced_motion;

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

const FLEET_PANEL: &str = "[data-panel=\"fleet\"]";

fn scroll_top_of(scroller: &HtmlDivElement, target: ScrollTarget) -> f64 {
    if target == ScrollTarget::Top {
        return 0.0;
    }
    let Ok(Some(panel)) = scroller.query_selector(FLEET_PANEL) else {
        return 0.0;
    };
    let panel_top = panel.get_bounding_client_rect().top();
    let scroller_top = scroller.get_bounding_client_rect().top();
    let scrolled = f64::from(scroller.scroll_top());
    let from_scroller = panel_top - scroller_top;
    let offset = from_scroller + scrolled;
    let below_bar = offset - SCROLL_MARGIN_PX;
    below_bar.max(0.0)
}

fn scroll_behavior_of(should_reduce_motion: bool) -> ScrollBehavior {
    if should_reduce_motion {
        return ScrollBehavior::Auto;
    }
    ScrollBehavior::Smooth
}

fn scroll_frame(scroller: &HtmlDivElement, top: f64, behavior: ScrollBehavior) {
    let options = ScrollToOptions::new();
    options.set_top(top);
    options.set_behavior(behavior);
    scroller.scroll_to_with_scroll_to_options(&options);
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
fn focus_later(root: NodeRef<Div>, selector: &'static str) {
    request_animation_frame(move || focus_in(root, selector));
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
pub fn Application07() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let take_over = session.take_over;
    let root = session.node_ref;
    let scroller = NodeRef::<Div>::new();
    let (sentinel, is_condensed) = use_condensed_header(scroller);
    let should_reduce_motion = use_prefers_reduced_motion();
    let run = Memo::new(move |_| state.with(|state| state.run.clone()));
    let focus = Memo::new(move |_| state.with(|state| state.focus_agent_id.clone()));
    let scroll_target = Memo::new(move |_| state.with(|state| state.scroll_target));
    let run = Signal::from(run);
    let focus: Signal<Option<String>> = Signal::from(focus);
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let message = Signal::derive(move || {
        let line = run.with(announcement_of);
        spoken_unless(is_autoplaying.get(), &line).to_string()
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let target = scroll_target.get();
        let reduce = should_reduce_motion.get();
        let Some(frame) = scroller.get_untracked() else {
            return;
        };
        let top = scroll_top_of(&frame, target);
        let behavior = scroll_behavior_of(reduce);
        scroll_frame(&frame, top, behavior);
    });
    let take_wheel = move |_: ev::WheelEvent| take_over.run(());
    // The two buttons leave with the request, so the focus goes to what
    // replaces them: the line that says what was decided.
    let decide = Callback::new(move |decision: ApprovalDecision| {
        act.run(OpsAction::Decided(decision));
        focus_later(root, "[data-request]");
    });
    let pick_agent = Callback::new(move |id: String| {
        let is_picked = focus.with_untracked(|focus| focus.as_deref() == Some(id.as_str()));
        if is_picked {
            act.run(OpsAction::Focused(None));
            return;
        }
        act.run(OpsAction::Focused(Some(id)));
    });
    let review = Callback::new(move |()| focus_later(root, "[data-approval]"));

    view! {
        <ClockGate is_active=session.is_in_view>
            <div node_ref=root class="bg-background text-foreground @container min-h-dvh w-full">
                <div class="relative h-dvh min-h-[40rem] overflow-hidden">
                    <div
                        node_ref=scroller
                        on:wheel=take_wheel
                        class="relative h-full overflow-y-auto"
                    >
                        <SlimBar
                            run=run
                            is_condensed=is_condensed
                            can_replay=can_replay
                            on_replay=restart
                        />
                        <div class="mx-auto flex w-full max-w-[90rem] flex-col gap-5 px-3 pb-8 @xl:px-5">
                            <PageHeader
                                run=run
                                sentinel=sentinel
                                can_replay=can_replay
                                on_replay=restart
                            />
                            <div class=PANELS>
                                <Monitor
                                    run=run
                                    focus_agent_id=focus
                                    pressed=pressed
                                    on_decide=decide
                                    class="@3xl:[grid-area:monitor]"
                                />
                                <Budget
                                    run=run
                                    focus_agent_id=focus
                                    class="@3xl:[grid-area:budget]"
                                />
                                <Graph
                                    run=run
                                    focus_agent_id=focus
                                    on_focus_agent=pick_agent
                                    class="@3xl:[grid-area:graph]"
                                />
                                <Fleet
                                    run=run
                                    focus_agent_id=focus
                                    pressed=pressed
                                    on_focus_agent=pick_agent
                                    class="@3xl:[grid-area:fleet]"
                                />
                                <Waterfall
                                    run=run
                                    focus_agent_id=focus
                                    class="@3xl:[grid-area:waterfall]"
                                />
                                <Board
                                    run=run
                                    focus_agent_id=focus
                                    on_review=review
                                    class="@3xl:[grid-area:board]"
                                />
                            </div>
                        </div>
                    </div>
                    <LiveRegion message=message />
                </div>
            </div>
        </ClockGate>
    }
}
