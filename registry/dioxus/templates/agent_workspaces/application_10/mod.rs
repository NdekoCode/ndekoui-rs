pub mod activity_timeline;
pub mod app_header;
pub mod cited_answer;
pub mod composer;
pub mod data;
pub mod memo_panel;
pub mod session;
pub mod share_request;
pub mod thread;

use dioxus::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::CallStatus;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

use self::app_header::AppHeader;
use self::composer::Composer;
use self::data::{KEPT_LINE, RECEIVERS, SHARED_LINE, seed_of};
use self::memo_panel::MemoPanel;
use self::session::{
    Decision, ResearchAction, ResearchState, SHARE_MS, Stage, is_over, sendable_text_of, session,
};
use self::share_request::people_of;
use self::thread::Thread;

/// The width of the `@3xl` container variant: under it the memo lives in a
/// sheet.
const SHEET_BELOW_REM: f64 = 48.0;

const MEMO_CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex min-h-0 flex-1 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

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

fn placeholder_of(stage: Stage) -> &'static str {
    if stage == Stage::Idle {
        return "Ask a question about your workspace";
    }
    if stage == Stage::Asking {
        return "Allow or deny the request above";
    }
    if is_over(stage) {
        return "Ask a follow-up";
    }
    "Researcher is working"
}

fn announcement_of(stage: Stage) -> String {
    match stage {
        Stage::Researching => "Researcher is reading the workspace".to_string(),
        Stage::Answered => "The answer and the memo are ready".to_string(),
        Stage::Asking => {
            let people = people_of(RECEIVERS.len());
            format!("Researcher asks to share the memo with {people}. Allow or deny it")
        }
        Stage::Shared => SHARED_LINE.to_string(),
        Stage::Kept => KEPT_LINE.to_string(),
        _ => String::new(),
    }
}

/// The step that runs now, said in the sheet while the thread is out of
/// sight under it.
fn step_in_progress_of(state: &ResearchState) -> Option<&'static str> {
    let mut runs = state.activity.iter();
    let running = runs.find(|run| run.status == CallStatus::Running)?;
    let seed = seed_of(running.id);
    Some(seed.title)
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

/// A research agent in a workspace: it plans, searches and reads, writes a
/// memo in its own panel as it goes, answers with sources, and asks before
/// it shares the memo. Nothing calls a network.
#[component]
pub fn Application10() -> Element {
    let config = session();
    let session = use_session(config);
    let timeouts = use_timeouts();
    let narrow = use_is_narrow(SHEET_BELOW_REM);
    let state = session.state();
    let pressed = session.pressed();
    let is_in_view = session.is_in_view();
    let is_autoplaying = session.is_autoplaying();
    let is_narrow = narrow.is_narrow();
    let stage = state.stage;
    let sendable = sendable_text_of(&state);
    let can_send = sendable.is_some();
    let is_finished = session.is_finished();
    let can_replay = is_finished && !is_autoplaying;
    let is_sheet_shown = is_narrow && state.is_sheet_open;
    let is_memo_being_written = state.sections_started > state.sections_done;
    let announcement = announcement_of(stage);
    let said = spoken_unless(is_autoplaying, &announcement);
    let message = said.to_string();
    let is_send_pressed = pressed == Some("send");
    let step_in_progress = step_in_progress_of(&state);
    let mount = move |event: MountedEvent| {
        session.on_mounted(event.clone());
        narrow.on_mounted(event);
    };
    let send = move |()| {
        if !can_send {
            return;
        }
        session.act(ResearchAction::Sent);
    };
    let type_draft = move |text: String| session.act(ResearchAction::Typed(text));
    // The two buttons leave with the request, so the focus goes to what
    // replaces them: the line that says what was decided.
    let decide = move |decision: Decision| {
        session.act(ResearchAction::Decided(decision));
        focus_later(session.mark(), "[data-request]");
        if decision == Decision::Denied {
            return;
        }
        timeouts.schedule(move || session.act(ResearchAction::Shared), SHARE_MS);
    };
    let open_sheet = move |()| {
        session.act(ResearchAction::Sheet(true));
        focus_later(session.mark(), "[data-sheet-close=\"memo\"]");
    };
    let close_sheet = move |()| {
        session.act(ResearchAction::Sheet(false));
        focus_later(session.mark(), "[data-memo-open]");
    };
    let toggle_section = move |id: &'static str| session.act(ResearchAction::SectionToggled(id));

    rsx! {
        ClockGate { is_active: is_in_view,
            div {
                "data-ndekoui-autoplay": session.mark(),
                "data-ndekoui-narrow": narrow.mark(),
                onmounted: mount,
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "relative flex h-dvh min-h-[40rem] flex-col overflow-hidden",
                    div {
                        inert: inert_of(is_sheet_shown),
                        class: "flex min-h-0 flex-1 flex-col",
                        AppHeader {
                            stage,
                            cost_usd: state.cost_usd,
                            is_memo_being_written,
                            can_replay,
                            on_replay: move |()| session.restart(),
                            on_open_memo: open_sheet,
                        }
                        div { class: "flex min-h-0 flex-1",
                            main { class: "flex min-w-0 flex-1 flex-col",
                                Thread {
                                    state: state.clone(),
                                    pressed,
                                    is_active: is_in_view,
                                    on_decide: decide,
                                }
                                div { class: "mx-auto w-full max-w-2xl shrink-0 px-4 pb-4",
                                    Composer {
                                        draft: state.draft.clone(),
                                        placeholder: placeholder_of(stage),
                                        can_send,
                                        is_send_pressed,
                                        on_draft_change: type_draft,
                                        on_send: send,
                                    }
                                }
                            }
                            aside {
                                "aria-label": "Memo",
                                class: "hidden w-[22rem] shrink-0 pe-3 pb-3 @3xl:flex @4xl:w-[26rem]",
                                div { class: MEMO_CARD,
                                    if !is_narrow {
                                        MemoPanel {
                                            stage,
                                            sections_started: state.sections_started,
                                            sections_done: state.sections_done,
                                            folded_sections: state.folded_sections.clone(),
                                            step_in_progress: None,
                                            pressed,
                                            is_active: is_in_view,
                                            on_toggle_section: toggle_section,
                                            class: "w-full",
                                        }
                                    }
                                }
                            }
                        }
                    }
                    InlineSheet {
                        name: "memo",
                        label: "Memo",
                        close_label: "Close the memo",
                        side: InlineSheetSide::Bottom,
                        closer: InlineSheetCloser::Grip,
                        is_open: is_sheet_shown,
                        class: "@3xl:hidden",
                        panel_class: "h-[80%] px-4 pb-4",
                        on_close: close_sheet,
                        // The thread is out of sight under the sheet, so the
                        // sheet says which step is running.
                        if is_narrow {
                            MemoPanel {
                                stage,
                                sections_started: state.sections_started,
                                sections_done: state.sections_done,
                                folded_sections: state.folded_sections.clone(),
                                step_in_progress,
                                pressed,
                                is_active: is_in_view,
                                on_toggle_section: toggle_section,
                                class: "flex-1",
                            }
                        }
                    }
                    LiveRegion { message }
                }
            }
        }
    }
}
