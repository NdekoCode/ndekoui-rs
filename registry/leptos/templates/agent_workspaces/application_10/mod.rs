pub mod activity_timeline;
pub mod app_header;
pub mod cited_answer;
pub mod composer;
pub mod data;
pub mod memo_panel;
pub mod session;
pub mod share_request;
pub mod thread;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;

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

/// A research agent in a workspace: it plans, searches and reads, writes a
/// memo in its own panel as it goes, answers with sources, and asks before
/// it shares the memo. Nothing calls a network.
#[component]
pub fn Application10() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_in_view = session.is_in_view;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let timeouts = use_timeouts();
    let is_narrow = use_is_narrow(node_ref, SHEET_BELOW_REM);
    let stage = Memo::new(move |_| state.with(|current| current.stage));
    let draft = Memo::new(move |_| state.with(|current| current.draft.clone()));
    let cost_usd = Memo::new(move |_| state.with(|current| current.cost_usd));
    let sections_started = Memo::new(move |_| state.with(|current| current.sections_started));
    let sections_done = Memo::new(move |_| state.with(|current| current.sections_done));
    let folded_sections = Memo::new(move |_| state.with(|current| current.folded_sections.clone()));
    let step_in_progress = Memo::new(move |_| state.with(step_in_progress_of));
    let can_send = Memo::new(move |_| {
        let sendable = state.with(sendable_text_of);
        sendable.is_some()
    });
    let placeholder = Signal::derive(move || placeholder_of(stage.get()).to_string());
    let is_send_pressed = Signal::derive(move || pressed.get() == Some("send"));
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let is_sheet_shown = Signal::derive(move || {
        let is_open = state.with(|current| current.is_sheet_open);
        is_narrow.get() && is_open
    });
    let is_memo_being_written =
        Signal::derive(move || sections_started.get() > sections_done.get());
    let message = Signal::derive(move || {
        let announcement = announcement_of(stage.get());
        let said = spoken_unless(is_autoplaying.get(), &announcement);
        said.to_string()
    });

    let send = Callback::new(move |()| {
        if !can_send.get_untracked() {
            return;
        }
        act.run(ResearchAction::Sent);
    });
    let type_draft = Callback::new(move |text: String| act.run(ResearchAction::Typed(text)));
    // The two buttons leave with the request, so the focus goes to what
    // replaces them: the line that says what was decided.
    let decide = Callback::new(move |decision: Decision| {
        act.run(ResearchAction::Decided(decision));
        focus_later(node_ref, "[data-request]");
        if decision == Decision::Denied {
            return;
        }
        timeouts.schedule(move || act.run(ResearchAction::Shared), SHARE_MS);
    });
    let open_sheet = Callback::new(move |()| {
        act.run(ResearchAction::Sheet(true));
        focus_later(node_ref, "[data-sheet-close=\"memo\"]");
    });
    let close_sheet = Callback::new(move |()| {
        act.run(ResearchAction::Sheet(false));
        focus_later(node_ref, "[data-memo-open]");
    });
    let toggle_section = Callback::new(move |id: &'static str| {
        act.run(ResearchAction::SectionToggled(id));
    });

    let wide_memo = move || {
        let is_wide = !is_narrow.get();
        is_wide.then(|| {
            view! {
                <MemoPanel
                    stage=stage
                    sections_started=sections_started
                    sections_done=sections_done
                    folded_sections=folded_sections
                    step_in_progress=Signal::stored(None)
                    pressed=pressed
                    is_active=is_in_view
                    on_toggle_section=toggle_section
                    class="w-full"
                />
            }
        })
    };
    // The thread is out of sight under the sheet, so the sheet says which
    // step is running.
    let sheet_memo = move || {
        is_narrow.get().then(|| {
            view! {
                <MemoPanel
                    stage=stage
                    sections_started=sections_started
                    sections_done=sections_done
                    folded_sections=folded_sections
                    step_in_progress=step_in_progress
                    pressed=pressed
                    is_active=is_in_view
                    on_toggle_section=toggle_section
                    class="flex-1"
                />
            }
        })
    };

    view! {
        <ClockGate is_active=is_in_view>
            <div
                node_ref=node_ref
                class="bg-background text-foreground @container min-h-dvh w-full"
            >
                <div class="relative flex h-dvh min-h-[40rem] flex-col overflow-hidden">
                    <div inert=move || is_sheet_shown.get() class="flex min-h-0 flex-1 flex-col">
                        <AppHeader
                            stage=stage
                            cost_usd=cost_usd
                            is_memo_being_written=is_memo_being_written
                            can_replay=can_replay
                            on_replay=session.restart
                            on_open_memo=open_sheet
                        />
                        <div class="flex min-h-0 flex-1">
                            <main class="flex min-w-0 flex-1 flex-col">
                                <Thread
                                    state=state
                                    pressed=pressed
                                    is_active=is_in_view
                                    on_decide=decide
                                />
                                <div class="mx-auto w-full max-w-2xl shrink-0 px-4 pb-4">
                                    <Composer
                                        draft=draft
                                        placeholder=placeholder
                                        can_send=can_send
                                        is_send_pressed=is_send_pressed
                                        on_draft_change=type_draft
                                        on_send=send
                                    />
                                </div>
                            </main>
                            <aside
                                aria-label="Memo"
                                class="hidden w-[22rem] shrink-0 pe-3 pb-3 @3xl:flex @4xl:w-[26rem]"
                            >
                                <div class=MEMO_CARD>{wide_memo}</div>
                            </aside>
                        </div>
                    </div>
                    <InlineSheet
                        name="memo"
                        label="Memo"
                        close_label="Close the memo"
                        side=InlineSheetSide::Bottom
                        closer=InlineSheetCloser::Grip
                        is_open=is_sheet_shown
                        class="@3xl:hidden"
                        panel_class="h-[80%] px-4 pb-4"
                        on_close=close_sheet
                    >
                        {sheet_memo}
                    </InlineSheet>
                    <LiveRegion message=message />
                </div>
            </div>
        </ClockGate>
    }
}
