pub mod app_sidebar;
pub mod approval_card;
pub mod chat_header;
pub mod cited_answer;
pub mod composer;
pub mod data;
pub mod model_picker;
pub mod run_details;
pub mod session;
pub mod thinking_block;
pub mod thread;
pub mod work_line;

use dioxus::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::use_session;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::words::count_of;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

use self::app_sidebar::{AppSidebar, rows_of};
use self::chat_header::ChatHeader;
use self::composer::Composer;
use self::data::{
    BRAND_NAME, DECLINED_LINE, LIVE_ID, LIVE_TITLE, ModelId, NEW_CHAT_TITLE, NEW_ID, SOURCES,
    STOPPED_LINE, chat_of,
};
use self::run_details::RunDetails;
use self::session::{
    ChatAction, ChatState, Decision, Stage, is_busy, is_over, is_read_only, sendable_text_of,
    session,
};
use self::thread::Thread;

/// The width of the `@3xl` container variant: under it the chats live in
/// a sheet.
const SIDEBAR_SHEET_BELOW_REM: f64 = 48.0;

/// The width of the `@6xl` container variant: under it the run details
/// live in a sheet.
const DETAILS_SHEET_BELOW_REM: f64 = 72.0;

const SIDEBAR_WIDTH: &str = "16rem";

const PANEL_WIDTH: &str = "21rem";

const GRID: &str = "grid min-h-0 min-w-0 flex-1 grid-cols-1 transition-[grid-template-columns] duration-300 ease-(--ease-drawer) @3xl:grid-cols-[var(--sidebar-w)_minmax(0,1fr)] @3xl:p-2 @6xl:grid-cols-[var(--sidebar-w)_minmax(0,1fr)_var(--panel-w)]";

const MAIN: &str = "bg-background @3xl:hairline-ring @3xl:ring-border flex min-h-0 min-w-0 flex-col overflow-clip @3xl:rounded-xl @3xl:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const PANEL: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex h-full min-h-0 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn width_of(is_shown: bool, width: &'static str) -> &'static str {
    if is_shown {
        return width;
    }
    "0rem"
}

fn layout_style_of(is_sidebar_shown: bool, is_panel_shown: bool) -> String {
    let sidebar_width = width_of(is_sidebar_shown, SIDEBAR_WIDTH);
    let panel_width = width_of(is_panel_shown, PANEL_WIDTH);
    format!("--sidebar-w:{sidebar_width};--panel-w:{panel_width}")
}

fn title_of(state: &ChatState) -> &'static str {
    if state.active_id == LIVE_ID {
        if state.question.is_none() {
            return NEW_CHAT_TITLE;
        }
        return LIVE_TITLE;
    }
    if state.active_id == NEW_ID {
        return NEW_CHAT_TITLE;
    }
    chat_of(state.active_id).title
}

fn placeholder_of(state: &ChatState) -> &'static str {
    if is_read_only(state) {
        return "Start a new chat to write";
    }
    if state.active_id == NEW_ID {
        return "Message Quenby";
    }
    let stage = state.stage;
    if stage == Stage::Idle {
        return "Ask about a shipment";
    }
    if stage == Stage::Asking {
        return "Allow or deny the request above";
    }
    if is_over(stage) {
        return "Ask a follow-up";
    }
    "Quenby is working"
}

fn announcement_of(state: &ChatState) -> String {
    match state.stage {
        Stage::Thinking => String::from("Quenby is thinking"),
        Stage::Asking => {
            String::from("Quenby asks to read the forwarder rate sheet. Allow or deny it")
        }
        Stage::Answering => String::from("Quenby is writing the answer"),
        Stage::Done => {
            let sources = count_of(SOURCES.len(), "source", None);
            format!("The answer is ready, with {sources}")
        }
        Stage::Declined => String::from(DECLINED_LINE),
        Stage::Stopped => String::from(STOPPED_LINE),
        Stage::Idle | Stage::Working => String::new(),
    }
}

fn empty_line_of(state: &ChatState) -> &'static str {
    if state.active_id == LIVE_ID {
        return "The plan, the tool calls and the cost of the run show here once you ask a question.";
    }
    "Nothing runs in this chat. The details of a run show here when the assistant works."
}

fn has_run_in(state: &ChatState) -> bool {
    let is_live_chat = state.active_id == LIVE_ID;
    let has_asked = state.question.is_some();
    is_live_chat && has_asked
}

fn shows_stop_in(state: &ChatState) -> bool {
    let is_live_chat = state.active_id == LIVE_ID;
    is_live_chat && is_busy(state.stage)
}

fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

/// Focuses what the selector finds in the block whose autoplay mark it
/// receives, once the page has drawn the change.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${mark}"] ${selector}`)?.focus();
});
"#;

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

/// A chat assistant that shows its work: chats by day with a search, a
/// thought that streams and folds, a run that plans, calls its tools and
/// asks before it reads a file, a cited answer, and the run's plan, calls
/// and cost in a panel that becomes a sheet on a narrow page.
#[component]
pub fn Application08() -> Element {
    let session = use_session(session());
    // React measures one element at both widths. Each box marks its own
    // element, and the inner frame is exactly as wide as the root.
    let sidebar_box = use_is_narrow(SIDEBAR_SHEET_BELOW_REM);
    let details_box = use_is_narrow(DETAILS_SHEET_BELOW_REM);
    let state = session.state();
    let has_sidebar_sheet = sidebar_box.is_narrow();
    let has_details_sheet = details_box.is_narrow();
    let is_autoplaying = session.is_autoplaying();
    let is_in_view = session.is_in_view();
    let stage = state.stage;
    let has_run = has_run_in(&state);
    let can_send = sendable_text_of(&state).is_some();
    let shows_stop = shows_stop_in(&state);
    let read_only = is_read_only(&state);
    let can_replay = session.is_finished() && !is_autoplaying;
    let is_sidebar_sheet_shown = has_sidebar_sheet && state.is_sidebar_sheet_open;
    let is_details_sheet_shown = has_details_sheet && state.is_details_sheet_open;
    let is_behind_sheet = is_sidebar_sheet_shown || is_details_sheet_shown;
    let is_sidebar_shown = !state.is_sidebar_collapsed;
    let is_panel_shown = state.is_panel_open && !has_details_sheet;
    let can_show_details = has_details_sheet || !is_panel_shown;
    let announcement = announcement_of(&state);
    let message = spoken_unless(is_autoplaying, &announcement).to_string();
    let layout_style = layout_style_of(is_sidebar_shown, is_panel_shown);
    let is_collapsed = state.is_sidebar_collapsed;
    let is_panel_open = state.is_panel_open;
    let rows = rows_of(&state);
    let pressed = session.pressed();
    let is_send_pressed = pressed == Some("send");
    let sheet_label = format!("{BRAND_NAME} chats");

    let send = move |_: ()| {
        if !can_send {
            return;
        }
        session.act(ChatAction::Sent);
    };
    let stop = move |_: ()| session.act(ChatAction::Stopped);
    // The two buttons leave with the request, so the focus goes to what
    // replaces them: the line that says what was decided.
    let decide = move |decision: Decision| {
        session.act(ChatAction::Decided(decision));
        focus_later(session.mark(), "[data-request]");
    };
    let toggle_sidebar = move |_: ()| {
        if has_sidebar_sheet {
            session.act(ChatAction::SidebarSheet(true));
            focus_later(session.mark(), "[data-sheet-close=\"chats\"]");
            return;
        }
        session.act(ChatAction::SidebarCollapsed(!is_collapsed));
    };
    let close_sidebar_sheet = move |_: ()| {
        session.act(ChatAction::SidebarSheet(false));
        focus_later(session.mark(), "[data-sidebar-toggle]");
    };
    let open_details_sheet = move || {
        session.act(ChatAction::DetailsSheet(true));
        focus_later(session.mark(), "[data-sheet-close=\"details\"]");
    };
    let close_details_sheet = move |_: ()| {
        session.act(ChatAction::DetailsSheet(false));
        focus_later(session.mark(), "[data-details-toggle]");
    };
    let toggle_details = move |_: ()| {
        if has_details_sheet {
            open_details_sheet();
            return;
        }
        session.act(ChatAction::Panel(!is_panel_open));
    };
    let show_details = move |_: ()| {
        if has_details_sheet {
            open_details_sheet();
            return;
        }
        session.act(ChatAction::Panel(true));
    };
    let open_chat = move |id: &'static str| {
        session.act(ChatAction::ChatOpened(id));
        focus_later(session.mark(), "[data-composer-field]");
    };
    let start_new_chat = move |_: ()| {
        session.act(ChatAction::NewChat);
        focus_later(session.mark(), "[data-composer-field]");
    };
    let suggest = move |text: &'static str| {
        session.act(ChatAction::Typed(text.to_string()));
        focus_later(session.mark(), "[data-composer-field]");
    };
    let change_search = move |text: String| session.act(ChatAction::Searched(text));
    let change_model = move |next: ModelId| session.act(ChatAction::ModelSet(next));
    let change_draft = move |text: String| session.act(ChatAction::Typed(text));
    let sidebar_of = || {
        rsx! {
            AppSidebar {
                rows: rows.clone(),
                active_id: state.active_id,
                search: state.search.clone(),
                on_search: change_search,
                on_open: open_chat,
                on_new_chat: start_new_chat,
            }
        }
    };
    let wide_sidebar = sidebar_of();
    let sheet_sidebar = sidebar_of();
    let details_of = |class: &'static str| {
        rsx! {
            RunDetails {
                stage,
                plan: state.plan.clone(),
                calls: state.calls.clone(),
                tokens: state.tokens,
                cost_usd: state.cost_usd,
                run_model: state.run_model,
                has_run,
                empty_line: empty_line_of(&state),
                class,
            }
        }
    };
    let wide_details = details_of("w-full");
    let sheet_details = details_of("flex-1");

    rsx! {
        ClockGate { is_active: is_in_view,
            div {
                "data-ndekoui-autoplay": session.mark(),
                "data-ndekoui-narrow": sidebar_box.mark(),
                onmounted: move |event| {
                    sidebar_box.on_mounted(event.clone());
                    session.on_mounted(event);
                },
                class: "bg-sidebar text-foreground @container min-h-dvh w-full",
                div {
                    "data-ndekoui-narrow": details_box.mark(),
                    onmounted: move |event| details_box.on_mounted(event),
                    class: "relative flex h-dvh min-h-[40rem] overflow-hidden",
                    div {
                        inert: inert_of(is_behind_sheet),
                        style: layout_style,
                        class: GRID,
                        aside {
                            aria_label: "Chats",
                            inert: inert_of(is_collapsed),
                            class: "hidden min-h-0 min-w-0 overflow-hidden @3xl:block",
                            div { class: "h-full w-64 pe-2",
                                if !has_sidebar_sheet {
                                    {wide_sidebar}
                                }
                            }
                        }
                        main { class: MAIN,
                            ChatHeader {
                                title: title_of(&state),
                                stage,
                                model: state.model,
                                has_sidebar_sheet,
                                has_details_sheet,
                                is_sidebar_shown,
                                is_details_shown: is_panel_shown,
                                can_replay,
                                on_toggle_sidebar: toggle_sidebar,
                                on_toggle_details: toggle_details,
                                on_model_change: change_model,
                                on_replay: move |_| session.restart(),
                            }
                            Thread {
                                state: state.clone(),
                                pressed,
                                is_active: is_in_view,
                                on_decide: decide,
                                can_show_details,
                                on_show_details: show_details,
                                on_suggest: suggest,
                            }
                            div { class: "mx-auto w-full max-w-2xl shrink-0 px-4 pb-4",
                                Composer {
                                    draft: state.draft.clone(),
                                    placeholder: placeholder_of(&state),
                                    can_send,
                                    is_running: shows_stop,
                                    is_read_only: read_only,
                                    is_send_pressed,
                                    on_draft_change: change_draft,
                                    on_send: send,
                                    on_stop: stop,
                                }
                            }
                        }
                        aside {
                            aria_label: "Run details",
                            inert: inert_of(!is_panel_open),
                            class: "hidden min-h-0 min-w-0 overflow-hidden @6xl:block",
                            div { class: "h-full w-[21rem] ps-2",
                                div { class: PANEL,
                                    if !has_details_sheet {
                                        {wide_details}
                                    }
                                }
                            }
                        }
                    }
                    InlineSheet {
                        name: "chats",
                        label: sheet_label,
                        close_label: "Close the chats",
                        side: InlineSheetSide::Start,
                        is_open: is_sidebar_sheet_shown,
                        class: "@3xl:hidden",
                        panel_class: "bg-sidebar gap-1 p-3",
                        on_close: close_sidebar_sheet,
                        if has_sidebar_sheet {
                            {sheet_sidebar}
                        }
                    }
                    InlineSheet {
                        name: "details",
                        label: "Run details",
                        close_label: "Close the run details",
                        side: InlineSheetSide::Bottom,
                        closer: InlineSheetCloser::Grip,
                        is_open: is_details_sheet_shown,
                        class: "@6xl:hidden",
                        panel_class: "h-[80%] px-4 pb-4",
                        on_close: close_details_sheet,
                        if has_details_sheet {
                            {sheet_details}
                        }
                    }
                    LiveRegion { message }
                }
            }
        }
    }
}
