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

use dioxus::prelude::*;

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

/// Focuses what a selector finds in the block, once the page has drawn the
/// change. It takes the block's autoplay mark and the selector.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
  root?.querySelector(selector)?.focus();
});
"#;

/// Dioxus writes `inert="false"` for `false`, which the browser reads as
/// inert too, so a page that is not inert has no attribute at all.
fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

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

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(mark: Option<String>, selector: &'static str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

/// An agent workspace: past sessions on the side, and a session where a
/// person attaches files, picks the tools and the effort, queues follow-ups
/// and allows or denies what the agent asks. Nothing calls a network.
#[component]
pub fn Application06() -> Element {
    let config = session();
    let session = use_session(config);
    let narrow = use_is_narrow(SHEET_BELOW_REM);
    let state = session.state();
    let pressed = session.pressed();
    let is_in_view = session.is_in_view();
    let is_autoplaying = session.is_autoplaying();
    let has_sheet = narrow.is_narrow();
    let has_wide_sidebar = !has_sheet;
    let sendable = sendable_text_of(&state);
    let can_send = sendable.is_some();
    let is_finished = session.is_finished();
    let can_replay = is_finished && !is_autoplaying;
    let is_sheet_shown = has_sheet && state.is_sidebar_open;
    let is_read_only_now = is_read_only(&state);
    let is_busy_now = is_busy(&state);
    let announcement = announcement_of(&state);
    let said = spoken_unless(is_autoplaying, &announcement);
    let message = said.to_string();
    let last = state.turns.last();
    let status_word = status_word_of(last);
    let rows = rows_of(&state);
    let sheet_label = format!("{} sessions", BRAND.name);
    let mount = move |event: MountedEvent| {
        session.on_mounted(event.clone());
        narrow.on_mounted(event);
    };
    let send = move |()| {
        if !can_send {
            return;
        }
        session.act(WorkspaceAction::Sent);
    };
    // The two buttons leave with the request, so the focus goes to what
    // replaces them: the line that says what was decided.
    let decide = move |decision: Decision| {
        session.act(WorkspaceAction::Decided(decision));
        focus_later(session.mark(), "[data-request]");
    };
    let open_sessions = move |()| {
        session.act(WorkspaceAction::Sidebar(true));
        focus_later(session.mark(), "[data-sheet-close=\"sessions\"]");
    };
    let close_sessions = move |()| {
        session.act(WorkspaceAction::Sidebar(false));
        focus_later(session.mark(), "[data-sidebar-open]");
    };
    let open_session = move |id: &'static str| {
        session.act(WorkspaceAction::SessionOpened(id));
        focus_later(session.mark(), "[data-composer-field]");
    };
    let start_new_session = move |()| {
        session.act(WorkspaceAction::NewSession);
        focus_later(session.mark(), "[data-composer-field]");
    };
    let search_sessions = move |text: String| session.act(WorkspaceAction::Searched(text));
    let type_draft = move |text: String| session.act(WorkspaceAction::Typed(text));
    let attach = move |picked: Vec<Attachment>| session.act(WorkspaceAction::Attached(picked));
    let detach = move |id: String| session.act(WorkspaceAction::Detached(id));
    let toggle_tool = move |id: ToolId| session.act(WorkspaceAction::ToolToggled(id));
    let toggle_skill = move |id: SkillId| session.act(WorkspaceAction::SkillToggled(id));
    let set_effort = move |value: Effort| session.act(WorkspaceAction::EffortSet(value));
    let remove_queued = move |id: usize| session.act(WorkspaceAction::QueueRemoved(id));

    rsx! {
        ClockGate { is_active: is_in_view,
            div {
                "data-ndekoui-autoplay": session.mark(),
                "data-ndekoui-narrow": narrow.mark(),
                onmounted: mount,
                class: "bg-sidebar text-foreground @container min-h-dvh w-full",
                div { class: "relative flex h-dvh min-h-[40rem] overflow-hidden",
                    div {
                        inert: inert_of(is_sheet_shown),
                        class: "flex min-w-0 flex-1 @3xl:p-2",
                        aside {
                            "aria-label": "Sessions",
                            class: "hidden w-64 shrink-0 pe-2 @3xl:flex",
                            if has_wide_sidebar {
                                SessionsSidebar {
                                    rows: rows.clone(),
                                    active_id: state.active_id,
                                    search: state.search.clone(),
                                    on_search: search_sessions,
                                    on_open: open_session,
                                    on_new_session: start_new_session,
                                }
                            }
                        }
                        main { class: MAIN,
                            SessionHeader {
                                title: title_of(&state),
                                stage: last_stage_of(&state),
                                status_word,
                                cost_usd: state.cost_usd,
                                has_sheet,
                                can_replay,
                                on_replay: move |()| session.restart(),
                                on_open_sessions: open_sessions,
                            }
                            Thread {
                                state: state.clone(),
                                pressed,
                                is_active: is_in_view,
                                on_decide: decide,
                            }
                            div { class: "mx-auto w-full max-w-2xl shrink-0 px-4 pb-4",
                                if is_read_only_now {
                                    ReadOnlyNote { on_new_session: start_new_session }
                                } else {
                                    Composer {
                                        draft: state.draft.clone(),
                                        placeholder: placeholder_of(&state),
                                        can_send,
                                        is_busy: is_busy_now,
                                        attachments: state.attachments.clone(),
                                        tool_ids: state.tool_ids.clone(),
                                        skill_ids: state.skill_ids.clone(),
                                        effort: state.effort,
                                        queue: state.queue.clone(),
                                        hint: state.hint,
                                        refusals: state.refusals,
                                        pressed,
                                        on_draft_change: type_draft,
                                        on_send: send,
                                        on_attach: attach,
                                        on_detach: detach,
                                        on_toggle_tool: toggle_tool,
                                        on_toggle_skill: toggle_skill,
                                        on_effort_change: set_effort,
                                        on_remove_queued: remove_queued,
                                    }
                                }
                            }
                        }
                    }
                    InlineSheet {
                        name: "sessions",
                        label: sheet_label,
                        close_label: "Close the sessions",
                        side: InlineSheetSide::Start,
                        is_open: is_sheet_shown,
                        class: "@3xl:hidden",
                        panel_class: "bg-sidebar gap-1 p-3",
                        on_close: close_sessions,
                        if has_sheet {
                            SessionsSidebar {
                                rows,
                                active_id: state.active_id,
                                search: state.search.clone(),
                                on_search: search_sessions,
                                on_open: open_session,
                                on_new_session: start_new_session,
                            }
                        }
                    }
                    LiveRegion { message }
                }
            }
        }
    }
}
