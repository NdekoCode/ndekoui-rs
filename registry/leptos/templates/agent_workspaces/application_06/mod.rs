pub mod agent_turn;
pub mod approval_card;
pub mod call_row;
pub mod chips;
pub mod composer;
pub mod data;
pub mod effort_ramp;
pub mod queue_tray;
pub mod result_cards;
pub mod session;
pub mod session_header;
pub mod sessions_sidebar;
pub mod thinking_row;
pub mod thread;
pub mod tools_menu;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::use_session;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

use self::composer::{Composer, ReadOnlyNote};
use self::data::{
    Attachment, BRAND, DECLINED_LINE, Effort, LIVE_ID, LIVE_TITLE, NEW_ID, NEW_SESSION_TITLE,
    SkillId, ToolId, UNPAID_TOTAL, past_session_of,
};
use self::session::{
    Decision, TurnStage, WorkspaceAction, WorkspaceState, is_busy, is_read_only, sendable_text_of,
    session,
};
use self::session_header::{SessionHeader, status_word_of};
use self::sessions_sidebar::{SessionsSidebar, rows_of};
use self::thread::Thread;

/// The width of the `@3xl` container variant: under it the sessions live in
/// a sheet.
const SHEET_BELOW_REM: f64 = 48.0;

const MAIN: &str = "bg-background @3xl:hairline-ring @3xl:ring-border flex min-w-0 flex-1 flex-col overflow-clip @3xl:rounded-xl @3xl:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn title_of(state: &WorkspaceState) -> &'static str {
    if state.active_id == LIVE_ID {
        if state.turns.is_empty() {
            return NEW_SESSION_TITLE;
        }
        return LIVE_TITLE;
    }
    if state.active_id == NEW_ID {
        return NEW_SESSION_TITLE;
    }
    let session = past_session_of(state.active_id);
    session.title
}

fn placeholder_of(state: &WorkspaceState) -> &'static str {
    let Some(last) = state.turns.last() else {
        return "Describe the work";
    };
    if state.active_id == NEW_ID {
        return "Describe the work";
    }
    if last.stage == TurnStage::Asking {
        return "Allow or deny the request above, or queue a follow-up";
    }
    if is_busy(state) {
        return "Write a follow-up. It waits until the agent is done";
    }
    "Ask for something else"
}

fn announcement_of(state: &WorkspaceState) -> String {
    let Some(last) = state.turns.last() else {
        return String::new();
    };
    match last.stage {
        TurnStage::Asking => format!(
            "Operator asks to send {} reminders on WhatsApp. Allow or deny it",
            UNPAID_TOTAL.count
        ),
        TurnStage::Declined => DECLINED_LINE.to_string(),
        TurnStage::Done => "Operator is done".to_string(),
        TurnStage::Thinking | TurnStage::Working | TurnStage::Answering => String::new(),
    }
}

fn last_stage_of(state: &WorkspaceState) -> Option<TurnStage> {
    let last = state.turns.last()?;
    Some(last.stage)
}

fn found_in(root: NodeRef<Div>, selector: &str) -> Option<HtmlElement> {
    let root = root.get_untracked()?;
    let found = root.query_selector(selector).ok()?;
    let target = found?;
    target.dyn_into::<HtmlElement>().ok()
}

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(root: NodeRef<Div>, selector: &'static str) {
    request_animation_frame(move || {
        let Some(target) = found_in(root, selector) else {
            return;
        };
        let _ = target.focus();
    });
}

/// An agent workspace: past sessions on the side, and a session where a
/// person attaches files, picks the tools and the effort, queues follow-ups
/// and allows or denies what the agent asks. Nothing calls a network.
#[component]
pub fn Application06() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_in_view = session.is_in_view;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let has_sheet = use_is_narrow(node_ref, SHEET_BELOW_REM);
    let title = Signal::derive(move || {
        let title = state.with(title_of);
        title.to_string()
    });
    let stage = Memo::new(move |_| state.with(last_stage_of));
    let status_word = Signal::derive(move || {
        let word = state.with(|current| status_word_of(current.turns.last()));
        word.to_string()
    });
    let cost_usd = Memo::new(move |_| state.with(|current| current.cost_usd));
    let active_id = Memo::new(move |_| state.with(|current| current.active_id));
    let search = Memo::new(move |_| state.with(|current| current.search.clone()));
    let rows = Memo::new(move |_| state.with(rows_of));
    let draft = Memo::new(move |_| state.with(|current| current.draft.clone()));
    let attachments = Memo::new(move |_| state.with(|current| current.attachments.clone()));
    let tool_ids = Memo::new(move |_| state.with(|current| current.tool_ids.clone()));
    let skill_ids = Memo::new(move |_| state.with(|current| current.skill_ids.clone()));
    let effort = Memo::new(move |_| state.with(|current| current.effort));
    let queue = Memo::new(move |_| state.with(|current| current.queue.clone()));
    let hint = Memo::new(move |_| state.with(|current| current.hint));
    let refusals = Memo::new(move |_| state.with(|current| current.refusals));
    let is_busy_now = Memo::new(move |_| state.with(is_busy));
    let is_read_only_now = Memo::new(move |_| state.with(is_read_only));
    let placeholder = Signal::derive(move || {
        let text = state.with(placeholder_of);
        text.to_string()
    });
    let can_send = Memo::new(move |_| {
        let sendable = state.with(sendable_text_of);
        sendable.is_some()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let is_sheet_shown = Signal::derive(move || {
        let is_open = state.with(|current| current.is_sidebar_open);
        has_sheet.get() && is_open
    });
    let message = Signal::derive(move || {
        let announcement = state.with(announcement_of);
        let said = spoken_unless(is_autoplaying.get(), &announcement);
        said.to_string()
    });

    let send = Callback::new(move |()| {
        if !can_send.get_untracked() {
            return;
        }
        act.run(WorkspaceAction::Sent);
    });
    // The two buttons leave with the request, so the focus goes to what
    // replaces them: the line that says what was decided.
    let decide = Callback::new(move |decision: Decision| {
        act.run(WorkspaceAction::Decided(decision));
        focus_later(node_ref, "[data-request]");
    });
    let open_sessions = Callback::new(move |()| {
        act.run(WorkspaceAction::Sidebar(true));
        focus_later(node_ref, "[data-sheet-close=\"sessions\"]");
    });
    let close_sessions = Callback::new(move |()| {
        act.run(WorkspaceAction::Sidebar(false));
        focus_later(node_ref, "[data-sidebar-open]");
    });
    let open_session = Callback::new(move |id: &'static str| {
        act.run(WorkspaceAction::SessionOpened(id));
        focus_later(node_ref, "[data-composer-field]");
    });
    let start_new_session = Callback::new(move |()| {
        act.run(WorkspaceAction::NewSession);
        focus_later(node_ref, "[data-composer-field]");
    });
    let search_sessions =
        Callback::new(move |text: String| act.run(WorkspaceAction::Searched(text)));
    let type_draft = Callback::new(move |text: String| act.run(WorkspaceAction::Typed(text)));
    let attach = Callback::new(move |picked: Vec<Attachment>| {
        act.run(WorkspaceAction::Attached(picked));
    });
    let detach = Callback::new(move |id: String| act.run(WorkspaceAction::Detached(id)));
    let toggle_tool = Callback::new(move |id: ToolId| act.run(WorkspaceAction::ToolToggled(id)));
    let toggle_skill = Callback::new(move |id: SkillId| act.run(WorkspaceAction::SkillToggled(id)));
    let set_effort = Callback::new(move |value: Effort| act.run(WorkspaceAction::EffortSet(value)));
    let remove_queued = Callback::new(move |id: usize| act.run(WorkspaceAction::QueueRemoved(id)));

    let sidebar = move || {
        view! {
            <SessionsSidebar
                rows=rows
                active_id=active_id
                search=search
                on_search=search_sessions
                on_open=open_session
                on_new_session=start_new_session
            />
        }
    };
    let wide_sidebar = move || {
        let is_wide = !has_sheet.get();
        is_wide.then(sidebar)
    };
    let sheet_sidebar = move || has_sheet.get().then(sidebar);
    let composer = move || {
        view! {
            <Composer
                draft=draft
                placeholder=placeholder
                can_send=can_send
                is_busy=is_busy_now
                attachments=attachments
                tool_ids=tool_ids
                skill_ids=skill_ids
                effort=effort
                queue=queue
                hint=hint
                refusals=refusals
                pressed=pressed
                on_draft_change=type_draft
                on_send=send
                on_attach=attach
                on_detach=detach
                on_toggle_tool=toggle_tool
                on_toggle_skill=toggle_skill
                on_effort_change=set_effort
                on_remove_queued=remove_queued
            />
        }
    };
    let sheet_label = format!("{} sessions", BRAND.name);

    view! {
        <ClockGate is_active=is_in_view>
            <div
                node_ref=node_ref
                class="bg-sidebar text-foreground @container min-h-dvh w-full"
            >
                <div class="relative flex h-dvh min-h-[40rem] overflow-hidden">
                    <div inert=move || is_sheet_shown.get() class="flex min-w-0 flex-1 @3xl:p-2">
                        <aside aria-label="Sessions" class="hidden w-64 shrink-0 pe-2 @3xl:flex">
                            {wide_sidebar}
                        </aside>
                        <main class=MAIN>
                            <SessionHeader
                                title=title
                                stage=stage
                                status_word=status_word
                                cost_usd=cost_usd
                                has_sheet=has_sheet
                                can_replay=can_replay
                                on_replay=session.restart
                                on_open_sessions=open_sessions
                            />
                            <Thread
                                state=state
                                pressed=pressed
                                is_active=is_in_view
                                on_decide=decide
                            />
                            <div class="mx-auto w-full max-w-2xl shrink-0 px-4 pb-4">
                                <Show when=move || is_read_only_now.get() fallback=composer>
                                    <ReadOnlyNote on_new_session=start_new_session />
                                </Show>
                            </div>
                        </main>
                    </div>
                    <InlineSheet
                        name="sessions"
                        label=sheet_label
                        close_label="Close the sessions"
                        side=InlineSheetSide::Start
                        is_open=is_sheet_shown
                        class="@3xl:hidden"
                        panel_class="bg-sidebar gap-1 p-3"
                        on_close=close_sessions
                    >
                        {sheet_sidebar}
                    </InlineSheet>
                    <LiveRegion message=message />
                </div>
            </div>
        </ClockGate>
    }
}
