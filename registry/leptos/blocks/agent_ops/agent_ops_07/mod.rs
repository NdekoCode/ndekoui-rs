pub mod configure;
pub mod data;
pub mod review_panel;
pub mod session;
pub mod test_chat;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::{BotIcon, RocketIcon};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::Button;
use crate::components::ui::chip::Chip;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

use self::configure::Configure;
use self::review_panel::ReviewPanel;
use self::session::{
    ANSWER_MS, BuilderAction, BuilderState, PUBLISH_MS, PublishStatus, SAMPLE_MS, SAMPLE_TICKS,
    UPLOAD_STEP_MS, UPLOAD_STEPS, View, changes_of, next_sample_file_of, session, view_of,
};
use self::test_chat::TestChat;

const SECTION: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-5 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @xl:p-5";

const AGENT_TILE: &str = "gem-plate inline-flex size-9 shrink-0 items-center justify-center rounded-lg [--gem:var(--primary)]";

const NAME_FIELD: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 -mx-1 field-sizing-content max-w-full min-w-24 rounded-md bg-transparent px-1 text-lg leading-7 font-semibold transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const VERSION_LINE: &str =
    "text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs";

fn view_segments() -> Vec<Segment> {
    let configure = View::Configure;
    let test = View::Test;
    vec![
        Segment::new(configure.value(), "Configure"),
        Segment::new(test.value(), "Test"),
    ]
}

fn draft_line_of(change_count: usize) -> String {
    if change_count == 0 {
        return String::from("No change to publish");
    }
    if change_count == 1 {
        return String::from("1 change in the draft");
    }
    format!("{change_count} changes in the draft")
}

fn publish_line_of(state: &BuilderState, draft_line: &str) -> String {
    if state.publish == PublishStatus::Done {
        return format!("Version {} is live", state.live_version);
    }
    if state.publish == PublishStatus::Failed {
        return String::from("Publishing failed. Nothing changed");
    }
    if state.publish == PublishStatus::Pending {
        return String::from("Publishing");
    }
    draft_line.to_string()
}

fn view_class_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "block";
    }
    "hidden"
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

/// An agent builder: the draft's name, model, instructions, tools and
/// files, a chat that tests it, and a review that runs sample prompts
/// before a new version goes live, the first attempt failing so the retry
/// shows.
#[component]
pub fn AgentOps07() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_in_view = session.is_in_view;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let change_count = Memo::new(move |_| state.with(|state| changes_of(state).len()));
    let draft_line = Signal::derive(move || draft_line_of(change_count.get()));
    let message = Signal::derive(move || {
        let line = draft_line.get();
        let publish_line = state.with(|state| publish_line_of(state, &line));
        spoken_unless(is_autoplaying.get(), &publish_line).to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let view = Memo::new(move |_| state.with(|state| state.view));
    let view_value = Signal::derive(move || view.get().value().to_string());
    let configure_class = move || view_class_of(view.get() == View::Configure);
    let test_class = move || view_class_of(view.get() != View::Configure);
    let is_review_open = move || state.with(|state| state.is_review_open);
    let name = Memo::new(move |_| state.with(|state| state.name.clone()));
    let starting_name = name.get_untracked();
    let live_version = Signal::derive(move || state.with(|state| f64::from(state.live_version)));
    let turns = Memo::new(move |_| state.with(|state| state.turns.clone()));
    let draft = Memo::new(move |_| state.with(|state| state.draft.clone()));
    let is_answering = Memo::new(move |_| state.with(|state| state.is_answering));
    let review_class = Signal::derive(move || {
        let is_review_pressed = pressed.get() == Some("review");
        pressed_solid_of(is_review_pressed).to_string()
    });
    let type_name = move |event: ev::Event| {
        let text = event_target_value(&event);
        act.run(BuilderAction::Named(text));
    };
    let pick_view = Callback::new(move |value: String| {
        let Some(picked) = view_of(&value) else {
            return;
        };
        act.run(BuilderAction::View(picked));
    });
    let type_draft = Callback::new(move |text: String| act.run(BuilderAction::ChatTyped(text)));
    let add_file = Callback::new(move |_: ()| {
        let next = state.with_untracked(next_sample_file_of);
        let Some(file) = next else {
            return;
        };
        act.run(BuilderAction::FileAdded);
        let id = file.id;
        let mut delay = 0;
        for progress in UPLOAD_STEPS {
            delay += u64::from(UPLOAD_STEP_MS);
            let report = move || act.run(BuilderAction::FileProgress { id, progress });
            timeouts.schedule(report, delay);
        }
    });
    let send = Callback::new(move |_: ()| {
        act.run(BuilderAction::ChatSent);
        let answer = move || act.run(BuilderAction::Answered);
        timeouts.schedule(answer, u64::from(ANSWER_MS));
    });
    let open_review = move |_: ev::MouseEvent| {
        act.run(BuilderAction::ReviewOpened);
        let mut delay = 0;
        for _ in 0..SAMPLE_TICKS {
            delay += u64::from(SAMPLE_MS);
            let tick = move || act.run(BuilderAction::SampleRan);
            timeouts.schedule(tick, delay);
        }
        focus_later(node_ref, "[data-review-first]");
    };
    let close_review = Callback::new(move |_: ()| {
        act.run(BuilderAction::ReviewClosed);
        focus_later(node_ref, "[data-review]");
    });
    let publish = Callback::new(move |_: ()| {
        act.run(BuilderAction::Publish);
        let settle = move || {
            act.run(BuilderAction::PublishSettled);
            focus_later(node_ref, "[data-review-first]");
        };
        timeouts.schedule(settle, u64::from(PUBLISH_MS));
    });

    view! {
        <ClockGate is_active=is_in_view>
            <div
                node_ref=node_ref
                class="bg-background text-foreground @container relative h-dvh min-h-[44rem] w-full overflow-hidden"
            >
                <div inert=is_review_open class="h-full overflow-y-auto">
                    <div class="mx-auto flex max-w-2xl flex-col gap-3 p-4 @3xl:p-8">
                        <section aria-label="Agent" class=SECTION>
                            <header class="flex flex-wrap items-center gap-x-3 gap-y-3">
                                <span aria-hidden="true" class=AGENT_TILE>
                                    <BotIcon class="size-5" />
                                </span>
                                <div class="flex min-w-40 flex-1 flex-col gap-1">
                                    <input
                                        value=starting_name
                                        prop:value=move || name.get()
                                        aria-label="Agent name"
                                        autocomplete="off"
                                        spellcheck="false"
                                        on:input=type_name
                                        class=NAME_FIELD
                                    />
                                    <p class=VERSION_LINE>
                                        <Chip color="var(--success)">
                                            <MotionNumber value=live_version prefix="v" />
                                            "live"
                                        </Chip>
                                        <WordRoll text=draft_line />
                                    </p>
                                </div>
                                <ReplayButton
                                    is_shown=can_replay
                                    on_replay=session.restart
                                    label="Replay the setup"
                                />
                                <Button
                                    r#type="button"
                                    attr:data-review="true"
                                    on_click=open_review
                                    class=review_class
                                >
                                    <RocketIcon />
                                    "Publish"
                                </Button>
                            </header>

                            <Segments
                                value=view_value
                                segments=view_segments()
                                on_value_change=pick_view
                                label="View"
                                class="w-full @sm:w-56"
                            />

                            <AnimatedSize>
                                <div class=configure_class>
                                    <Configure
                                        state=state
                                        pressed=pressed
                                        on_action=act
                                        on_add_file=add_file
                                    />
                                </div>
                                <div class=test_class>
                                    <TestChat
                                        agent_name=name
                                        turns=turns
                                        draft=draft
                                        is_answering=is_answering
                                        is_active=is_in_view
                                        should_reduce_motion=should_reduce_motion
                                        pressed=pressed
                                        on_draft_change=type_draft
                                        on_send=send
                                    />
                                </div>
                            </AnimatedSize>
                        </section>
                    </div>
                </div>

                <ReviewPanel
                    state=state
                    pressed=pressed
                    on_publish=publish
                    on_close=close_review
                />
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
