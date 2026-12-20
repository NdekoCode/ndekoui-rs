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

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;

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

/// A coding agent fixes a bug: it reads the code, proves the bug with a
/// failing test, writes the fix and checks the page, while the diff, the
/// tests and the preview fill their tabs, then asks before it opens a pull
/// request. Nothing calls a network.
#[component]
pub fn Application12() -> impl IntoView {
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
    let tab = Memo::new(move |_| state.with(|current| current.tab));
    let hunks_started = Memo::new(move |_| state.with(|current| current.hunks_started));
    let hunks_done = Memo::new(move |_| state.with(|current| current.hunks_done));
    let test_run = Memo::new(move |_| state.with(|current| current.test_run));
    let page_version = Memo::new(move |_| state.with(|current| current.preview));
    let tokens = Memo::new(move |_| state.with(|current| current.tokens));
    let cost_usd = Memo::new(move |_| state.with(|current| current.cost_usd));
    let can_send = Memo::new(move |_| {
        let sendable = state.with(sendable_text_of);
        sendable.is_some()
    });
    let placeholder = Signal::derive(move || placeholder_of(stage.get()));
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
    let message = Signal::derive(move || {
        let announcement = state.with(announcement_of);
        let said = spoken_unless(is_autoplaying.get(), &announcement);
        said.to_string()
    });

    let send = Callback::new(move |()| {
        if !can_send.get_untracked() {
            return;
        }
        act.run(CodingAction::Sent);
    });
    let type_draft = Callback::new(move |text: String| act.run(CodingAction::Typed(text)));
    // The two buttons leave with the request, so the focus goes to what
    // replaces them: the line that says what was decided.
    let decide = Callback::new(move |decision: Decision| {
        act.run(CodingAction::Decided(decision));
        focus_later(node_ref, "[data-request]");
        if decision == Decision::Denied {
            return;
        }
        timeouts.schedule(move || act.run(CodingAction::Opened), OPEN_MS);
    });
    let open_sheet = Callback::new(move |()| {
        act.run(CodingAction::Sheet(true));
        focus_later(node_ref, "[data-sheet-close=\"work\"]");
    });
    let close_sheet = Callback::new(move |()| {
        act.run(CodingAction::Sheet(false));
        focus_later(node_ref, "[data-work-open]");
    });
    let pick_tab = Callback::new(move |picked: PanelTab| act.run(CodingAction::TabPicked(picked)));
    // A step of the thread points at its tab. On a narrow page that tab is
    // in the sheet, which opens with it.
    let show_tab = Callback::new(move |picked: PanelTab| {
        pick_tab.run(picked);
        if is_narrow.get_untracked() {
            open_sheet.run(());
        }
    });
    let preview = Callback::new(move |view: PageVersion| act.run(CodingAction::Previewed(view)));

    let wide_panel = move || {
        let is_wide = !is_narrow.get();
        is_wide.then(|| {
            view! {
                <WorkPanel
                    tab=tab
                    hunks_started=hunks_started
                    hunks_done=hunks_done
                    test_run=test_run
                    page_version=page_version
                    is_active=is_in_view
                    on_tab_change=pick_tab
                    on_page_version_change=preview
                    class="w-full"
                />
            }
        })
    };
    let sheet_panel = move || {
        is_narrow.get().then(|| {
            view! {
                <WorkPanel
                    tab=tab
                    hunks_started=hunks_started
                    hunks_done=hunks_done
                    test_run=test_run
                    page_version=page_version
                    is_active=is_in_view
                    on_tab_change=pick_tab
                    on_page_version_change=preview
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
                            state=state
                            can_replay=can_replay
                            on_replay=session.restart
                            on_open_work=open_sheet
                        />
                        <div class="flex min-h-0 flex-1">
                            <main class="flex min-w-0 flex-1 flex-col @3xl:w-[24rem] @3xl:flex-none @4xl:w-[27rem]">
                                <Thread
                                    state=state
                                    pressed=pressed
                                    is_active=is_in_view
                                    on_show=show_tab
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
                                aria-label="Diff, tests and preview"
                                class="hidden min-w-0 flex-1 pe-3 pb-3 @3xl:flex"
                            >
                                <div class=WORK_CARD>{wide_panel}</div>
                            </aside>
                        </div>
                        <StatusFooter tokens=tokens cost_usd=cost_usd />
                    </div>
                    <InlineSheet
                        name="work"
                        label="Work of the agent"
                        close_label="Close the work panel"
                        side=InlineSheetSide::Bottom
                        closer=InlineSheetCloser::Grip
                        is_open=is_sheet_shown
                        class="@3xl:hidden"
                        panel_class="h-[80%] px-4 pb-4"
                        on_close=close_sheet
                    >
                        {sheet_panel}
                    </InlineSheet>
                    <LiveRegion message=message />
                </div>
            </div>
        </ClockGate>
    }
}
