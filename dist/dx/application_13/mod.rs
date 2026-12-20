pub mod data;
pub mod glyph_engine;
pub mod glyph_field;
pub mod glyph_paint;
pub mod prompt_box;
pub mod prompt_keys;
pub mod recent_runs;
pub mod session;
pub mod session_sidebar;
pub mod suggestions;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::MenuIcon;

use crate::components::use_is_narrow::use_is_narrow;
use crate::components::use_session::use_session;
use crate::components::use_timeouts::use_timeouts;
use crate::components::demonstration::spoken_unless;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::live_duration::ClockGate;
use crate::components::live_region::LiveRegion;
use crate::components::replay_button::ReplayButton;

use self::data::{Attachment, BRAND_NAME, ModeId, ModelId};
use self::glyph_field::GlyphField;
use self::prompt_box::PromptBox;
use self::recent_runs::RecentRuns;
use self::session::{Decision, RUN_MS, START_MS, StartAction, sent_run_id_of, session};
use self::session_sidebar::SessionSidebar;
use self::suggestions::Suggestions;

/// The width of the `@3xl` container variant: under it the recent sessions
/// live in a sheet.
const SHEET_BELOW_REM: f64 = 48.0;

const MAIN: &str = "bg-background @3xl:hairline-ring @3xl:ring-border relative flex min-w-0 flex-1 flex-col overflow-hidden @3xl:rounded-xl @3xl:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// Focuses what a selector finds in the block, once the page has drawn the
/// change. It takes the block's autoplay mark and the selector.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
  root?.querySelector(selector)?.focus();
});
"#;

/// Focuses the prompt with the caret after its last character, once the
/// page has drawn the change. It takes the block's autoplay mark.
const FOCUS_PROMPT_END: &str = r#"
const mark = await dioxus.recv();
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
  const field = root?.querySelector("[data-prompt-field]");
  if (!field) {
    return;
  }
  const end = field.value.length;
  field.focus();
  field.setSelectionRange(end, end);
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

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(mark: Option<String>, selector: String) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

fn focus_prompt_at_end(mark: Option<String>) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_PROMPT_END);
    let _ = script.send(mark);
}

fn run_selector_of(id: &str) -> String {
    format!("[data-run=\"{id}\"]")
}

/// The start screen of an agent workspace: a prompt with files, a model
/// and a mode, tasks to start from, the runs under way and the past
/// sessions. Nothing calls a network: a real agent plugs in where a prompt
/// is sent and where a run that waits is answered.
#[component]
pub fn Application13() -> Element {
    let config = session();
    let session = use_session(config);
    let timeouts = use_timeouts();
    let narrow = use_is_narrow(SHEET_BELOW_REM);
    let state = session.state();
    let pressed = session.pressed();
    let is_in_view = session.is_in_view();
    let is_autoplaying = session.is_autoplaying();
    let is_finished = session.is_finished();
    let is_narrow = narrow.is_narrow();
    let is_sidebar_shown = is_narrow && state.is_sidebar_open;
    let can_replay = is_finished && !is_autoplaying;
    let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
    let mount = move |event: MountedEvent| {
        session.on_mounted(event.clone());
        narrow.on_mounted(event);
    };
    // The run of a sent prompt starts, then ends: a backend would send
    // these two events itself.
    let send = move |()| {
        let current = session.state();
        session.act(StartAction::Sent);
        let is_empty = current.draft.trim().is_empty();
        if is_empty {
            return;
        }
        let id = sent_run_id_of(current.sent_count + 1);
        let finished_id = id.clone();
        let ends_after = START_MS + RUN_MS;
        timeouts.schedule(move || session.act(StartAction::RunStarted(id)), START_MS);
        timeouts.schedule(
            move || session.act(StartAction::RunFinished(finished_id)),
            ends_after,
        );
    };
    let close_sidebar = move |()| {
        session.act(StartAction::Sidebar(false));
        focus_later(session.mark(), "[data-sidebar-open]".to_string());
    };
    let open_sidebar = move |_: MouseEvent| {
        session.act(StartAction::Sidebar(true));
        focus_later(
            session.mark(),
            "[data-sheet-close=\"sessions\"]".to_string(),
        );
    };
    let fill_prompt = move |prompt: String| {
        session.act(StartAction::Picked(prompt));
        if is_sidebar_shown {
            session.act(StartAction::Sidebar(false));
        }
        focus_prompt_at_end(session.mark());
    };
    let start_new_session = move |()| fill_prompt(String::new());
    // The two buttons leave the row, so the focus goes to the row, which
    // now says what was decided.
    let decide = move |(id, decision): (String, Decision)| {
        session.act(StartAction::Decided(id.clone(), decision));
        focus_later(session.mark(), run_selector_of(&id));
        if decision == Decision::Denied {
            return;
        }
        timeouts.schedule(move || session.act(StartAction::RunStarted(id)), START_MS);
    };
    let type_prompt = move |text: String| session.act(StartAction::Typed(text));
    let attach = move |added: Vec<Attachment>| session.act(StartAction::Attached(added));
    let detach = move |id: String| session.act(StartAction::Detached(id));
    let set_model = move |next: ModelId| session.act(StartAction::ModelSet(next));
    let set_mode = move |next: ModeId| session.act(StartAction::ModeSet(next));

    rsx! {
        ClockGate { is_active: is_in_view,
            div {
                "data-ndekoui-autoplay": session.mark(),
                "data-ndekoui-narrow": narrow.mark(),
                onmounted: mount,
                class: "bg-sidebar text-foreground @container min-h-dvh w-full",
                div { class: "relative flex h-dvh min-h-[40rem] overflow-hidden",
                    div {
                        inert: inert_of(is_sidebar_shown),
                        class: "flex min-w-0 flex-1 @3xl:p-2",
                        aside {
                            aria_label: "Sessions",
                            class: "hidden w-60 shrink-0 pe-2 @3xl:flex",
                            if !is_narrow {
                                SessionSidebar {
                                    sessions: state.sessions.clone(),
                                    on_new_session: start_new_session,
                                    on_ask_again: fill_prompt,
                                }
                            }
                        }
                        main { class: MAIN,
                            GlyphField {
                                is_active: is_in_view,
                                demo_lens: state.demo_lens,
                                demo_ripples: state.demo_ripples,
                            }
                            div { class: "relative flex min-h-0 flex-1 flex-col overflow-y-auto",
                                div { class: "flex h-12 shrink-0 items-center gap-2 px-3",
                                    Button {
                                        r#type: "button",
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::IconSm,
                                        "data-sidebar-open": "true",
                                        aria_label: "Open the recent sessions",
                                        aria_haspopup: "dialog",
                                        onclick: open_sidebar,
                                        class: "text-muted-foreground @3xl:hidden",
                                        MenuIcon {}
                                    }
                                    span { class: "text-[13px] font-semibold @3xl:hidden",
                                        "{BRAND_NAME}"
                                    }
                                    span { class: "ms-auto",
                                        ReplayButton {
                                            is_shown: can_replay,
                                            on_replay: move |()| session.restart(),
                                            label: "Replay",
                                        }
                                    }
                                }
                                div { class: "mx-auto flex w-full max-w-2xl flex-col gap-8 px-4 pt-4 pb-10 @3xl:pt-8",
                                    header { class: "flex flex-col gap-1.5",
                                        h1 { class: "text-xl font-semibold text-balance @md:text-2xl",
                                            "Start a session"
                                        }
                                        p { class: "text-muted-foreground text-sm text-balance",
                                            "Say what you need, attach what it takes and choose how far the agent may go on its own"
                                        }
                                    }
                                    div { class: "flex flex-col gap-3",
                                        PromptBox {
                                            draft: state.draft.clone(),
                                            attachments: state.attachments.clone(),
                                            model: state.model,
                                            mode: state.mode,
                                            hint: state.hint,
                                            refusals: state.refusals,
                                            pressed,
                                            on_type: type_prompt,
                                            on_send: send,
                                            on_attach: attach,
                                            on_detach: detach,
                                            on_model_change: set_model,
                                            on_mode_change: set_mode,
                                        }
                                        Suggestions {
                                            draft: state.draft.clone(),
                                            pressed,
                                            on_pick: fill_prompt,
                                        }
                                    }
                                    RecentRuns {
                                        runs: state.runs.clone(),
                                        pressed,
                                        on_decide: decide,
                                    }
                                }
                            }
                        }
                    }
                    InlineSheet {
                        name: "sessions",
                        label: "Recent sessions",
                        close_label: "Close the recent sessions",
                        side: InlineSheetSide::Start,
                        is_open: is_sidebar_shown,
                        class: "@3xl:hidden",
                        panel_class: "bg-sidebar gap-1 p-3",
                        on_close: close_sidebar,
                        if is_narrow {
                            SessionSidebar {
                                sessions: state.sessions.clone(),
                                on_new_session: start_new_session,
                                on_ask_again: fill_prompt,
                            }
                        }
                    }
                    LiveRegion { message }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
