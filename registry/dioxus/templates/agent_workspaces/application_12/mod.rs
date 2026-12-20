pub mod app_header;
pub mod composer;
pub mod data;
pub mod diff_view;
pub mod preview_view;
pub mod pull_request;
pub mod session;
pub mod status_footer;
pub mod tests_view;
pub mod thread;
pub mod work_panel;
pub mod work_steps;

use dioxus::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

use self::app_header::AppHeader;
use self::composer::Composer;
use self::data::{DECLINED_LINE, OPENED_LINE, PULL_REQUEST_TITLE, PanelTab, TEST_COUNT};
use self::session::{
    CodingAction, CodingState, Decision, OPEN_MS, PageVersion, Stage, TestRun, is_over,
    sendable_text_of, session,
};
use self::status_footer::StatusFooter;
use self::thread::Thread;
use self::work_panel::WorkPanel;

const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${mark}"] ${selector}`)?.focus();
});
"#;

/// The width of the `@3xl` container variant: under it the diff, the tests
/// and the preview live in a sheet.
const SHEET_BELOW_REM: f64 = 48.0;

const WORK_CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex min-h-0 min-w-0 flex-1 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn placeholder_of(stage: Stage) -> &'static str {
    if stage == Stage::Idle {
        return "Describe a bug to fix";
    }
    if stage == Stage::Asking {
        return "Allow or deny the request above";
    }
    if is_over(stage) {
        return "Ask for something else";
    }
    "Coder is working"
}

/// One line for each change a person cannot see at a glance: the two test
/// results, the request and its outcome.
fn announcement_of(state: &CodingState) -> String {
    if state.stage == Stage::Asking {
        return format!(
            "Coder asks to open the pull request {PULL_REQUEST_TITLE}. Allow or deny it"
        );
    }
    if state.stage == Stage::Opened {
        return OPENED_LINE.to_string();
    }
    if state.stage == Stage::Declined {
        return DECLINED_LINE.to_string();
    }
    if state.test_run == TestRun::Passed {
        return format!("All {TEST_COUNT} tests pass");
    }
    if state.test_run == TestRun::Failed {
        return format!("1 of {TEST_COUNT} tests fails: the bug is reproduced");
    }
    String::new()
}

/// Dioxus writes `inert="false"` for `false`, which the browser reads as
/// inert too, so a page that is not inert has no attribute at all.
fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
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

/// A coding agent fixes a bug: it reads the code, proves the bug with a
/// failing test, writes the fix and checks the page, while the diff, the
/// tests and the preview fill their tabs, then asks before it opens a pull
/// request. Nothing calls a network.
#[component]
pub fn Application12() -> Element {
    let session = use_session(session());
    let shell = use_is_narrow(SHEET_BELOW_REM);
    let timeouts = use_timeouts();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let is_in_view = session.is_in_view();
    let pressed = session.pressed();
    let is_narrow = shell.is_narrow();
    let stage = state.stage;
    let sendable = sendable_text_of(&state);
    let can_send = sendable.is_some();
    let can_replay = session.is_finished() && !is_autoplaying;
    let is_sheet_shown = is_narrow && state.is_sheet_open;
    let page_inert = inert_of(is_sheet_shown);
    let announcement = announcement_of(&state);
    let message = spoken_unless(is_autoplaying, &announcement);
    let message = message.to_string();
    let is_send_pressed = pressed == Some("send");
    let placeholder = placeholder_of(stage);

    let send = move |_| {
        if !can_send {
            return;
        }
        session.act(CodingAction::Sent);
    };
    // The two buttons leave with the request, so the focus goes to what
    // replaces them: the line that says what was decided.
    let decide = move |decision: Decision| {
        session.act(CodingAction::Decided(decision));
        focus_later(session.mark(), "[data-request]");
        if decision == Decision::Denied {
            return;
        }
        timeouts.schedule(move || session.act(CodingAction::Opened), OPEN_MS);
    };
    let open_sheet = move |_| {
        session.act(CodingAction::Sheet(true));
        focus_later(session.mark(), "[data-sheet-close=\"work\"]");
    };
    let close_sheet = move |_| {
        session.act(CodingAction::Sheet(false));
        focus_later(session.mark(), "[data-work-open]");
    };
    let pick_tab = move |picked: PanelTab| session.act(CodingAction::TabPicked(picked));
    // A step of the thread points at its tab. On a narrow page that tab is
    // in the sheet, which opens with it.
    let show_tab = move |picked: PanelTab| {
        session.act(CodingAction::TabPicked(picked));
        if is_narrow {
            open_sheet(());
        }
    };
    let preview = move |view: PageVersion| session.act(CodingAction::Previewed(view));

    rsx! {
        ClockGate { is_active: is_in_view,
            div {
                "data-ndekoui-autoplay": session.mark(),
                "data-ndekoui-narrow": shell.mark(),
                onmounted: move |event| {
                    session.on_mounted(event.clone());
                    shell.on_mounted(event);
                },
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "relative flex h-dvh min-h-[40rem] flex-col overflow-hidden",
                    div {
                        inert: page_inert,
                        class: "flex min-h-0 flex-1 flex-col",
                        AppHeader {
                            state: state.clone(),
                            can_replay,
                            on_replay: move |_| session.restart(),
                            on_open_work: open_sheet,
                        }
                        div { class: "flex min-h-0 flex-1",
                            main { class: "flex min-w-0 flex-1 flex-col @3xl:w-[24rem] @3xl:flex-none @4xl:w-[27rem]",
                                Thread {
                                    state: state.clone(),
                                    pressed,
                                    is_active: is_in_view,
                                    on_show: show_tab,
                                    on_decide: decide,
                                }
                                div { class: "mx-auto w-full max-w-2xl shrink-0 px-4 pb-4",
                                    Composer {
                                        draft: state.draft.clone(),
                                        placeholder,
                                        can_send,
                                        is_send_pressed,
                                        on_draft_change: move |text: String| session.act(CodingAction::Typed(text)),
                                        on_send: send,
                                    }
                                }
                            }
                            aside {
                                "aria-label": "Diff, tests and preview",
                                class: "hidden min-w-0 flex-1 pe-3 pb-3 @3xl:flex",
                                div { class: WORK_CARD,
                                    if !is_narrow {
                                        WorkPanel {
                                            tab: state.tab,
                                            hunks_started: state.hunks_started,
                                            hunks_done: state.hunks_done,
                                            test_run: state.test_run,
                                            page_version: state.preview,
                                            is_active: is_in_view,
                                            on_tab_change: pick_tab,
                                            on_page_version_change: preview,
                                            class: "w-full",
                                        }
                                    }
                                }
                            }
                        }
                        StatusFooter { tokens: state.tokens, cost_usd: state.cost_usd }
                    }
                    InlineSheet {
                        name: "work",
                        label: "Work of the agent",
                        close_label: "Close the work panel",
                        side: InlineSheetSide::Bottom,
                        closer: InlineSheetCloser::Grip,
                        is_open: is_sheet_shown,
                        class: "@3xl:hidden",
                        panel_class: "h-[80%] px-4 pb-4",
                        on_close: close_sheet,
                        if is_narrow {
                            WorkPanel {
                                tab: state.tab,
                                hunks_started: state.hunks_started,
                                hunks_done: state.hunks_done,
                                test_run: state.test_run,
                                page_version: state.preview,
                                is_active: is_in_view,
                                on_tab_change: pick_tab,
                                on_page_version_change: preview,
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
