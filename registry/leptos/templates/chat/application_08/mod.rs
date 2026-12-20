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

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;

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

/// A chat assistant that shows its work: chats by day with a search, a
/// thought that streams and folds, a run that plans, calls its tools and
/// asks before it reads a file, a cited answer, and the run's plan, calls
/// and cost in a panel that becomes a sheet on a narrow page.
#[component]
pub fn Application08() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let is_in_view = session.is_in_view;
    let has_sidebar_sheet = use_is_narrow(node_ref, SIDEBAR_SHEET_BELOW_REM);
    let has_details_sheet = use_is_narrow(node_ref, DETAILS_SHEET_BELOW_REM);
    let stage = Memo::new(move |_| state.with(|state| state.stage));
    let active_id = Memo::new(move |_| state.with(|state| state.active_id));
    let is_sidebar_collapsed = Memo::new(move |_| state.with(|state| state.is_sidebar_collapsed));
    let is_panel_open = Memo::new(move |_| state.with(|state| state.is_panel_open));
    let has_run = Memo::new(move |_| state.with(has_run_in));
    let can_send = Memo::new(move |_| state.with(|state| sendable_text_of(state).is_some()));
    let shows_stop = Memo::new(move |_| state.with(shows_stop_in));
    let read_only = Memo::new(move |_| state.with(is_read_only));
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let is_sidebar_sheet_shown = Signal::derive(move || {
        let is_open = state.with(|state| state.is_sidebar_sheet_open);
        has_sidebar_sheet.get() && is_open
    });
    let is_details_sheet_shown = Signal::derive(move || {
        let is_open = state.with(|state| state.is_details_sheet_open);
        has_details_sheet.get() && is_open
    });
    let is_behind_sheet = move || is_sidebar_sheet_shown.get() || is_details_sheet_shown.get();
    let is_sidebar_shown = Signal::derive(move || !is_sidebar_collapsed.get());
    let is_panel_shown = Signal::derive(move || is_panel_open.get() && !has_details_sheet.get());
    let can_show_details = Signal::derive(move || has_details_sheet.get() || !is_panel_shown.get());
    let message = Signal::derive(move || {
        let announcement = state.with(announcement_of);
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    let layout_style = move || layout_style_of(is_sidebar_shown.get(), is_panel_shown.get());
    let title = Signal::derive(move || state.with(title_of).to_string());
    let placeholder = Signal::derive(move || state.with(placeholder_of).to_string());
    let empty_line = Signal::derive(move || state.with(empty_line_of).to_string());
    let draft = Memo::new(move |_| state.with(|state| state.draft.clone()));
    let model = Memo::new(move |_| state.with(|state| state.model));
    let run_model = Memo::new(move |_| state.with(|state| state.run_model));
    let plan = Memo::new(move |_| state.with(|state| state.plan.clone()));
    let calls = Memo::new(move |_| state.with(|state| state.calls.clone()));
    let tokens = Memo::new(move |_| state.with(|state| state.tokens));
    let cost_usd = Memo::new(move |_| state.with(|state| state.cost_usd));
    let search = Memo::new(move |_| state.with(|state| state.search.clone()));
    let rows = Memo::new(move |_| state.with(rows_of));
    let is_send_pressed = Signal::derive(move || pressed.get() == Some("send"));

    let send = Callback::new(move |()| {
        if !can_send.get_untracked() {
            return;
        }
        act.run(ChatAction::Sent);
    });
    let stop = Callback::new(move |()| act.run(ChatAction::Stopped));
    // The two buttons leave with the request, so the focus goes to what
    // replaces them: the line that says what was decided.
    let decide = Callback::new(move |decision: Decision| {
        act.run(ChatAction::Decided(decision));
        focus_later(node_ref, "[data-request]");
    });
    let toggle_sidebar = Callback::new(move |()| {
        if has_sidebar_sheet.get_untracked() {
            act.run(ChatAction::SidebarSheet(true));
            focus_later(node_ref, "[data-sheet-close=\"chats\"]");
            return;
        }
        let is_collapsed = is_sidebar_collapsed.get_untracked();
        act.run(ChatAction::SidebarCollapsed(!is_collapsed));
    });
    let close_sidebar_sheet = Callback::new(move |()| {
        act.run(ChatAction::SidebarSheet(false));
        focus_later(node_ref, "[data-sidebar-toggle]");
    });
    let open_details_sheet = move || {
        act.run(ChatAction::DetailsSheet(true));
        focus_later(node_ref, "[data-sheet-close=\"details\"]");
    };
    let close_details_sheet = Callback::new(move |()| {
        act.run(ChatAction::DetailsSheet(false));
        focus_later(node_ref, "[data-details-toggle]");
    });
    let toggle_details = Callback::new(move |()| {
        if has_details_sheet.get_untracked() {
            open_details_sheet();
            return;
        }
        let is_open = is_panel_open.get_untracked();
        act.run(ChatAction::Panel(!is_open));
    });
    let show_details = Callback::new(move |()| {
        if has_details_sheet.get_untracked() {
            open_details_sheet();
            return;
        }
        act.run(ChatAction::Panel(true));
    });
    let open_chat = Callback::new(move |id: &'static str| {
        act.run(ChatAction::ChatOpened(id));
        focus_later(node_ref, "[data-composer-field]");
    });
    let start_new_chat = Callback::new(move |()| {
        act.run(ChatAction::NewChat);
        focus_later(node_ref, "[data-composer-field]");
    });
    let suggest = Callback::new(move |text: &'static str| {
        act.run(ChatAction::Typed(text.to_string()));
        focus_later(node_ref, "[data-composer-field]");
    });
    let change_search = Callback::new(move |text: String| act.run(ChatAction::Searched(text)));
    let change_model = Callback::new(move |next: ModelId| act.run(ChatAction::ModelSet(next)));
    let change_draft = Callback::new(move |text: String| act.run(ChatAction::Typed(text)));
    let sidebar = move || {
        view! {
            <AppSidebar
                rows=rows
                active_id=active_id
                search=search
                on_search=change_search
                on_open=open_chat
                on_new_chat=start_new_chat
            />
        }
    };
    let details = move |class: &'static str| {
        view! {
            <RunDetails
                stage=stage
                plan=plan
                calls=calls
                tokens=tokens
                cost_usd=cost_usd
                run_model=run_model
                has_run=has_run
                empty_line=empty_line
                class=class
            />
        }
    };
    let sheet_label = format!("{BRAND_NAME} chats");

    view! {
        <ClockGate is_active=is_in_view>
            <div node_ref=node_ref class="bg-sidebar text-foreground @container min-h-dvh w-full">
                <div class="relative flex h-dvh min-h-[40rem] overflow-hidden">
                    <div inert=is_behind_sheet style=layout_style class=GRID>
                        <aside
                            aria-label="Chats"
                            inert=move || is_sidebar_collapsed.get()
                            class="hidden min-h-0 min-w-0 overflow-hidden @3xl:block"
                        >
                            <div class="h-full w-64 pe-2">
                                <Show when=move || !has_sidebar_sheet.get()>{sidebar}</Show>
                            </div>
                        </aside>
                        <main class=MAIN>
                            <ChatHeader
                                title=title
                                stage=stage
                                model=model
                                has_sidebar_sheet=has_sidebar_sheet
                                has_details_sheet=has_details_sheet
                                is_sidebar_shown=is_sidebar_shown
                                is_details_shown=is_panel_shown
                                can_replay=can_replay
                                on_toggle_sidebar=toggle_sidebar
                                on_toggle_details=toggle_details
                                on_model_change=change_model
                                on_replay=session.restart
                            />
                            <Thread
                                state=state
                                pressed=pressed
                                is_active=is_in_view
                                on_decide=decide
                                can_show_details=can_show_details
                                on_show_details=show_details
                                on_suggest=suggest
                            />
                            <div class="mx-auto w-full max-w-2xl shrink-0 px-4 pb-4">
                                <Composer
                                    draft=draft
                                    placeholder=placeholder
                                    can_send=can_send
                                    is_running=shows_stop
                                    is_read_only=read_only
                                    is_send_pressed=is_send_pressed
                                    on_draft_change=change_draft
                                    on_send=send
                                    on_stop=stop
                                />
                            </div>
                        </main>
                        <aside
                            aria-label="Run details"
                            inert=move || !is_panel_open.get()
                            class="hidden min-h-0 min-w-0 overflow-hidden @6xl:block"
                        >
                            <div class="h-full w-[21rem] ps-2">
                                <div class=PANEL>
                                    <Show when=move || !has_details_sheet.get()>
                                        {details("w-full")}
                                    </Show>
                                </div>
                            </div>
                        </aside>
                    </div>
                    <InlineSheet
                        name="chats"
                        label=sheet_label
                        close_label="Close the chats"
                        side=InlineSheetSide::Start
                        is_open=is_sidebar_sheet_shown
                        class="@3xl:hidden"
                        panel_class="bg-sidebar gap-1 p-3"
                        on_close=close_sidebar_sheet
                    >
                        <Show when=move || has_sidebar_sheet.get()>{sidebar}</Show>
                    </InlineSheet>
                    <InlineSheet
                        name="details"
                        label="Run details"
                        close_label="Close the run details"
                        side=InlineSheetSide::Bottom
                        closer=InlineSheetCloser::Grip
                        is_open=is_details_sheet_shown
                        class="@6xl:hidden"
                        panel_class="h-[80%] px-4 pb-4"
                        on_close=close_details_sheet
                    >
                        <Show when=move || has_details_sheet.get()>{details("flex-1")}</Show>
                    </InlineSheet>
                    <LiveRegion message=message />
                </div>
            </div>
        </ClockGate>
    }
}
