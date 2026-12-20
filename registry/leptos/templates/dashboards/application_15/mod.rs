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

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, ScrollBehavior, ScrollToOptions};
use ndekoui_leptos::use_prefers_reduced_motion;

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

fn scroll_behavior_of(should_reduce_motion: bool) -> ScrollBehavior {
    if should_reduce_motion {
        return ScrollBehavior::Auto;
    }
    ScrollBehavior::Smooth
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

/// Focuses the element `selector` finds in the page, once the page has drawn the change.
fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || focus_in(root, &selector));
}

/// Scrolls the page to the section of `id`, a little above its top.
fn scroll_to_section(
    root: NodeRef<Div>,
    scroller: NodeRef<Div>,
    id: SectionId,
    should_reduce_motion: bool,
) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let Some(scroller) = scroller.get_untracked() else {
        return;
    };
    let selector = format!("[data-section=\"{}\"]", id.value());
    let Ok(Some(target)) = root.query_selector(&selector) else {
        return;
    };
    let scroller_top = scroller.get_bounding_client_rect().top();
    let target_top = target.get_bounding_client_rect().top();
    let scrolled = f64::from(scroller.scroll_top());
    let offset = target_top - scroller_top + scrolled;
    let lifted = offset - SCROLL_MARGIN_PX;
    let top = lifted.max(0.0);
    let behavior = scroll_behavior_of(should_reduce_motion);
    let options = ScrollToOptions::new();
    options.set_top(top);
    options.set_behavior(behavior);
    scroller.scroll_to_with_scroll_to_options(&options);
}

/// A sales overview: key figures, a map of the accounts and their people, an agent whose runs
/// wait on the person's answer, a to do list, the pipeline, the new leads and the next fourteen
/// days. Nothing calls a network.
#[component]
pub fn Application15() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_in_view = session.is_in_view;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let scroller_ref = NodeRef::<Div>::new();
    let active_id = RwSignal::new(SectionId::Overview);
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_narrow = use_is_narrow(node_ref, SHEET_BELOW_REM);
    let is_sidebar_open = Memo::new(move |_| state.with(|current| current.is_sidebar_open));
    let is_sheet_shown = Signal::derive(move || {
        let narrow = is_narrow.get();
        narrow && is_sidebar_open.get()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let message = Signal::derive(move || {
        let spoken = state.with(|current| current.spoken.clone());
        let said = spoken_unless(is_autoplaying.get(), &spoken);
        said.to_string()
    });
    let is_loaded = Memo::new(move |_| state.with(|current| current.is_loaded));
    let layout = Memo::new(move |_| state.with(|current| current.layout));
    let selected_id = Memo::new(move |_| state.with(|current| current.selected_id));
    let runs = Memo::new(move |_| state.with(|current| current.runs));
    let task_ids = Memo::new(move |_| state.with(|current| current.task_ids.clone()));
    let done_task_ids = Memo::new(move |_| state.with(|current| current.done_task_ids.clone()));
    let open_count = Memo::new(move |_| state.with(open_task_count));
    let stage_counts = Memo::new(move |_| state.with(|current| current.stage_counts));
    let day_index = Memo::new(move |_| state.with(|current| current.day_index));

    let close_sidebar = Callback::new(move |_: ()| {
        act.run(CrmAction::Sidebar(false));
        focus_later(node_ref, MENU_OPEN.to_string());
    });
    let open_sidebar = Callback::new(move |_: ()| {
        act.run(CrmAction::Sidebar(true));
        focus_later(node_ref, SHEET_CLOSE.to_string());
    });
    let navigate = Callback::new(move |id: SectionId| {
        active_id.set(id);
        let should_reduce = should_reduce_motion.get_untracked();
        scroll_to_section(node_ref, scroller_ref, id, should_reduce);
        if is_sheet_shown.get_untracked() {
            close_sidebar.run(());
        }
    });
    let change_layout = Callback::new(move |next: LayoutId| act.run(CrmAction::LayoutSet(next)));
    let select_node = Callback::new(move |id: &'static str| {
        let is_selected = selected_id.get_untracked() == Some(id);
        if is_selected {
            act.run(CrmAction::NodeSelected(None));
            return;
        }
        act.run(CrmAction::NodeSelected(Some(id)));
    });
    let clear_node = Callback::new(move |_: ()| act.run(CrmAction::NodeSelected(None)));
    let select_day = Callback::new(move |index: usize| {
        let is_selected = day_index.get_untracked() == Some(index);
        if is_selected {
            act.run(CrmAction::DaySelected(None));
            return;
        }
        act.run(CrmAction::DaySelected(Some(index)));
    });
    let toggle_task = Callback::new(move |id: &'static str| act.run(CrmAction::TaskToggled(id)));
    // The two buttons leave the row, so the focus goes to the row, which now says what was
    // decided.
    let decide = Callback::new(move |(id, decision): (RunId, Decision)| {
        act.run(CrmAction::Decided(id, decision));
        let selector = format!("[data-run=\"{}\"]", id.value());
        focus_later(node_ref, selector);
    });
    let wide_sidebar = move || {
        let is_shown = !is_narrow.get();
        is_shown.then(|| view! { <AppSidebar active_id=active_id on_navigate=navigate /> })
    };
    let sheet_sidebar = move || {
        let is_shown = is_narrow.get();
        is_shown.then(|| view! { <AppSidebar active_id=active_id on_navigate=navigate /> })
    };

    view! {
        <ClockGate is_active=is_in_view>
            <div node_ref=node_ref class="bg-sidebar text-foreground @container min-h-dvh w-full">
                <div class="relative flex h-dvh min-h-[40rem] overflow-hidden">
                    <div inert=move || is_sheet_shown.get() class="flex min-w-0 flex-1 @3xl:p-2">
                        <aside aria-label="Sections" class="hidden w-56 shrink-0 pe-2 @3xl:flex">
                            {wide_sidebar}
                        </aside>
                        <main class="bg-background @3xl:hairline-ring @3xl:ring-border flex min-w-0 flex-1 flex-col overflow-hidden @3xl:rounded-xl @3xl:shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                            <PageHeader
                                can_replay=can_replay
                                on_replay=restart
                                on_open_menu=open_sidebar
                            />
                            <div
                                node_ref=scroller_ref
                                class="@container/page min-h-0 flex-1 overflow-y-auto"
                            >
                                <div class="mx-auto flex w-full max-w-6xl flex-col gap-4 px-3 pt-1 pb-6 @3xl/page:px-4">
                                    <div class="grid gap-4 @4xl/page:grid-cols-[minmax(0,1fr)_21rem]">
                                        <div class="flex min-w-0 flex-col gap-4">
                                            <FigureBand is_loaded=is_loaded />
                                            <AccountGraph
                                                layout=layout
                                                selected_id=selected_id
                                                pressed=pressed
                                                is_active=is_in_view
                                                on_layout_change=change_layout
                                                on_select=select_node
                                                on_clear=clear_node
                                            />
                                        </div>
                                        <div class="flex min-w-0 flex-col gap-4">
                                            <AgentRuns runs=runs pressed=pressed on_decide=decide />
                                            <TodoList
                                                task_ids=task_ids
                                                done_task_ids=done_task_ids
                                                open_count=open_count
                                                pressed=pressed
                                                on_toggle=toggle_task
                                            />
                                        </div>
                                    </div>
                                    <div class="grid gap-4 @2xl/page:grid-cols-2">
                                        <PipelineFunnel counts=stage_counts />
                                        <LeadTrend />
                                    </div>
                                    <DayStrip
                                        day_index=day_index
                                        pressed=pressed
                                        on_select=select_day
                                    />
                                </div>
                            </div>
                        </main>
                    </div>
                    <InlineSheet
                        name="sections"
                        label="Sections of the overview"
                        close_label="Close the sections"
                        side=InlineSheetSide::Start
                        is_open=is_sheet_shown
                        class="@3xl:hidden"
                        panel_class="bg-sidebar gap-1 p-3"
                        on_close=close_sidebar
                    >
                        {sheet_sidebar}
                    </InlineSheet>
                    <LiveRegion message=message />
                </div>
            </div>
        </ClockGate>
    }
}
