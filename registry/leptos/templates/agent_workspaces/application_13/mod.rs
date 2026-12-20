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

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, HtmlTextAreaElement};
use ndekoui_leptos::icons::MenuIcon;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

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

const PROMPT_FIELD: &str = "[data-prompt-field]";

fn found_in(root: NodeRef<Div>, selector: &str) -> Option<HtmlElement> {
    let root = root.get_untracked()?;
    let found = root.query_selector(selector).ok()?;
    let target = found?;
    target.dyn_into::<HtmlElement>().ok()
}

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || {
        let Some(target) = found_in(root, &selector) else {
            return;
        };
        let _ = target.focus();
    });
}

/// Focuses the prompt with the caret after its last character, once the
/// page has drawn the change.
fn focus_prompt_at_end(root: NodeRef<Div>) {
    request_animation_frame(move || {
        let Some(field) = found_in(root, PROMPT_FIELD) else {
            return;
        };
        let Ok(field) = field.dyn_into::<HtmlTextAreaElement>() else {
            return;
        };
        let value = field.value();
        let end = value.encode_utf16().count() as u32;
        let _ = field.focus();
        let _ = field.set_selection_range(end, end);
    });
}

fn run_selector_of(id: &str) -> String {
    format!("[data-run=\"{id}\"]")
}

/// The start screen of an agent workspace: a prompt with files, a model
/// and a mode, tasks to start from, the runs under way and the past
/// sessions. Nothing calls a network: a real agent plugs in where a prompt
/// is sent and where a run that waits is answered.
#[component]
pub fn Application13() -> impl IntoView {
    let config = session();
    let session = use_session::<Div, _, _>(config);
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_in_view = session.is_in_view;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let timeouts = use_timeouts();
    let is_narrow = use_is_narrow(node_ref, SHEET_BELOW_REM);
    let draft = Memo::new(move |_| state.with(|current| current.draft.clone()));
    let attachments = Memo::new(move |_| state.with(|current| current.attachments.clone()));
    let model = Memo::new(move |_| state.with(|current| current.model));
    let mode = Memo::new(move |_| state.with(|current| current.mode));
    let hint = Memo::new(move |_| state.with(|current| current.hint));
    let refusals = Memo::new(move |_| state.with(|current| current.refusals));
    let runs = Memo::new(move |_| state.with(|current| current.runs.clone()));
    let sessions = Memo::new(move |_| state.with(|current| current.sessions.clone()));
    let demo_lens = Memo::new(move |_| state.with(|current| current.demo_lens));
    let demo_ripples = Memo::new(move |_| state.with(|current| current.demo_ripples));
    let is_sidebar_shown = Signal::derive(move || {
        let is_open = state.with(|current| current.is_sidebar_open);
        is_narrow.get() && is_open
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
    // The run of a sent prompt starts, then ends: a backend would send
    // these two events itself.
    let send = Callback::new(move |()| {
        let current = state.with_untracked(|current| (current.draft.clone(), current.sent_count));
        let (text, sent_count) = current;
        act.run(StartAction::Sent);
        let is_empty = text.trim().is_empty();
        if is_empty {
            return;
        }
        let id = sent_run_id_of(sent_count + 1);
        let finished_id = id.clone();
        let ends_after = START_MS + RUN_MS;
        timeouts.schedule(move || act.run(StartAction::RunStarted(id)), START_MS);
        timeouts.schedule(
            move || act.run(StartAction::RunFinished(finished_id)),
            ends_after,
        );
    });
    let close_sidebar = Callback::new(move |()| {
        act.run(StartAction::Sidebar(false));
        focus_later(node_ref, "[data-sidebar-open]".to_string());
    });
    let open_sidebar = move |_: leptos::ev::MouseEvent| {
        act.run(StartAction::Sidebar(true));
        focus_later(node_ref, "[data-sheet-close=\"sessions\"]".to_string());
    };
    let fill_prompt = Callback::new(move |prompt: String| {
        let was_sidebar_shown = is_sidebar_shown.get_untracked();
        act.run(StartAction::Picked(prompt));
        if was_sidebar_shown {
            act.run(StartAction::Sidebar(false));
        }
        focus_prompt_at_end(node_ref);
    });
    let start_new_session = Callback::new(move |()| fill_prompt.run(String::new()));
    // The two buttons leave the row, so the focus goes to the row, which
    // now says what was decided.
    let decide = Callback::new(move |(id, decision): (String, Decision)| {
        act.run(StartAction::Decided(id.clone(), decision));
        focus_later(node_ref, run_selector_of(&id));
        if decision == Decision::Denied {
            return;
        }
        timeouts.schedule(move || act.run(StartAction::RunStarted(id)), START_MS);
    });
    let type_prompt = Callback::new(move |text: String| act.run(StartAction::Typed(text)));
    let attach = Callback::new(move |added: Vec<Attachment>| act.run(StartAction::Attached(added)));
    let detach = Callback::new(move |id: String| act.run(StartAction::Detached(id)));
    let set_model = Callback::new(move |next: ModelId| act.run(StartAction::ModelSet(next)));
    let set_mode = Callback::new(move |next: ModeId| act.run(StartAction::ModeSet(next)));
    let sidebar = move || {
        view! {
            <SessionSidebar
                sessions=sessions
                on_new_session=start_new_session
                on_ask_again=fill_prompt
            />
        }
    };
    let wide_sidebar = move || {
        let is_wide = !is_narrow.get();
        is_wide.then(sidebar)
    };
    let sheet_sidebar = move || {
        let is_sheet = is_narrow.get();
        is_sheet.then(sidebar)
    };

    view! {
        <ClockGate is_active=is_in_view>
            <div node_ref=node_ref class="bg-sidebar text-foreground @container min-h-dvh w-full">
                <div class="relative flex h-dvh min-h-[40rem] overflow-hidden">
                    <div inert=move || is_sidebar_shown.get() class="flex min-w-0 flex-1 @3xl:p-2">
                        <aside aria-label="Sessions" class="hidden w-60 shrink-0 pe-2 @3xl:flex">
                            {wide_sidebar}
                        </aside>
                        <main class=MAIN>
                            <GlyphField
                                is_active=is_in_view
                                demo_lens=demo_lens
                                demo_ripples=demo_ripples
                            />
                            <div class="relative flex min-h-0 flex-1 flex-col overflow-y-auto">
                                <div class="flex h-12 shrink-0 items-center gap-2 px-3">
                                    <Button
                                        r#type="button"
                                        variant=ButtonVariant::Ghost
                                        size=ButtonSize::IconSm
                                        attr:data-sidebar-open="true"
                                        attr:aria-label="Open the recent sessions"
                                        attr:aria-haspopup="dialog"
                                        on_click=open_sidebar
                                        class="text-muted-foreground @3xl:hidden"
                                    >
                                        <MenuIcon />
                                    </Button>
                                    <span class="text-[13px] font-semibold @3xl:hidden">
                                        {BRAND_NAME}
                                    </span>
                                    <span class="ms-auto">
                                        <ReplayButton
                                            is_shown=can_replay
                                            on_replay=session.restart
                                            label="Replay"
                                        />
                                    </span>
                                </div>
                                <div class="mx-auto flex w-full max-w-2xl flex-col gap-8 px-4 pt-4 pb-10 @3xl:pt-8">
                                    <header class="flex flex-col gap-1.5">
                                        <h1 class="text-xl font-semibold text-balance @md:text-2xl">
                                            "Start a session"
                                        </h1>
                                        <p class="text-muted-foreground text-sm text-balance">
                                            "Say what you need, attach what it takes and choose how far the agent may go on its own"
                                        </p>
                                    </header>
                                    <div class="flex flex-col gap-3">
                                        <PromptBox
                                            draft=draft
                                            attachments=attachments
                                            model=model
                                            mode=mode
                                            hint=hint
                                            refusals=refusals
                                            pressed=pressed
                                            on_type=type_prompt
                                            on_send=send
                                            on_attach=attach
                                            on_detach=detach
                                            on_model_change=set_model
                                            on_mode_change=set_mode
                                        />
                                        <Suggestions draft=draft pressed=pressed on_pick=fill_prompt />
                                    </div>
                                    <RecentRuns runs=runs pressed=pressed on_decide=decide />
                                </div>
                            </div>
                        </main>
                    </div>
                    <InlineSheet
                        name="sessions"
                        label="Recent sessions"
                        close_label="Close the recent sessions"
                        side=InlineSheetSide::Start
                        is_open=is_sidebar_shown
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
