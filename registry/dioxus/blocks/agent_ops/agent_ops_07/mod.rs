pub mod configure;
pub mod data;
pub mod review_panel;
pub mod session;
pub mod test_chat;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BotIcon, RocketIcon};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${mark}"] ${selector}`)?.focus();
});
"#;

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

/// An agent builder: the draft's name, model, instructions, tools and
/// files, a chat that tests it, and a review that runs sample prompts
/// before a new version goes live, the first attempt failing so the retry
/// shows.
#[component]
pub fn AgentOps07() -> Element {
    let session = use_session(session());
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let state = session.state();
    let pressed = session.pressed();
    let is_in_view = session.is_in_view();
    let is_autoplaying = session.is_autoplaying();
    let change_count = changes_of(&state).len();
    let draft_line = draft_line_of(change_count);
    let publish_line = publish_line_of(&state, &draft_line);
    let message = spoken_unless(is_autoplaying, &publish_line).to_string();
    let is_finished = session.is_finished();
    let can_replay = is_finished && !is_autoplaying;
    let is_configuring = state.view == View::Configure;
    let configure_class = view_class_of(is_configuring);
    let test_class = view_class_of(!is_configuring);
    let page_inert = inert_of(state.is_review_open);
    let live_version = f64::from(state.live_version);
    let is_review_pressed = pressed == Some("review");
    let review_class = pressed_solid_of(is_review_pressed);
    let next_file = next_sample_file_of(&state);
    let act = move |action: BuilderAction| session.act(action);
    let pick_view = move |value: String| {
        let Some(picked) = view_of(&value) else {
            return;
        };
        session.act(BuilderAction::View(picked));
    };
    let add_file = move |_: ()| {
        let Some(file) = next_file else {
            return;
        };
        session.act(BuilderAction::FileAdded);
        let id = file.id;
        let mut delay = 0;
        for progress in UPLOAD_STEPS {
            delay += u64::from(UPLOAD_STEP_MS);
            let report = move || session.act(BuilderAction::FileProgress { id, progress });
            timeouts.schedule(report, delay);
        }
    };
    let send = move |_: ()| {
        session.act(BuilderAction::ChatSent);
        let answer = move || session.act(BuilderAction::Answered);
        timeouts.schedule(answer, u64::from(ANSWER_MS));
    };
    let open_review = move |_: MouseEvent| {
        session.act(BuilderAction::ReviewOpened);
        let mut delay = 0;
        for _ in 0..SAMPLE_TICKS {
            delay += u64::from(SAMPLE_MS);
            let tick = move || session.act(BuilderAction::SampleRan);
            timeouts.schedule(tick, delay);
        }
        focus_later(session.mark(), "[data-review-first]");
    };
    let close_review = move |_: ()| {
        session.act(BuilderAction::ReviewClosed);
        focus_later(session.mark(), "[data-review]");
    };
    let publish = move |_: ()| {
        session.act(BuilderAction::Publish);
        let settle = move || {
            session.act(BuilderAction::PublishSettled);
            focus_later(session.mark(), "[data-review-first]");
        };
        timeouts.schedule(settle, u64::from(PUBLISH_MS));
    };

    rsx! {
        ClockGate { is_active: is_in_view,
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container relative h-dvh min-h-[44rem] w-full overflow-hidden",
                div { inert: page_inert, class: "h-full overflow-y-auto",
                    div { class: "mx-auto flex max-w-2xl flex-col gap-3 p-4 @3xl:p-8",
                        section { aria_label: "Agent", class: SECTION,
                            header { class: "flex flex-wrap items-center gap-x-3 gap-y-3",
                                span { "aria-hidden": "true", class: AGENT_TILE,
                                    BotIcon { class: "size-5" }
                                }
                                div { class: "flex min-w-40 flex-1 flex-col gap-1",
                                    input {
                                        value: "{state.name}",
                                        aria_label: "Agent name",
                                        autocomplete: "off",
                                        spellcheck: "false",
                                        oninput: move |event| session.act(BuilderAction::Named(event.value())),
                                        class: NAME_FIELD,
                                    }
                                    p { class: VERSION_LINE,
                                        Chip { color: "var(--success)",
                                            MotionNumber {
                                                value: live_version,
                                                prefix: "v",
                                            }
                                            "live"
                                        }
                                        WordRoll { text: draft_line }
                                    }
                                }
                                ReplayButton {
                                    is_shown: can_replay,
                                    on_replay: move |_| session.restart(),
                                    label: "Replay the setup",
                                }
                                Button {
                                    r#type: "button",
                                    "data-review": "true",
                                    onclick: open_review,
                                    class: review_class,
                                    RocketIcon {}
                                    "Publish"
                                }
                            }

                            Segments {
                                value: state.view.value(),
                                segments: view_segments(),
                                on_value_change: pick_view,
                                label: "View",
                                class: "w-full @sm:w-56",
                            }

                            AnimatedSize {
                                div { class: configure_class,
                                    Configure {
                                        state: state.clone(),
                                        pressed,
                                        on_action: act,
                                        on_add_file: add_file,
                                    }
                                }
                                div { class: test_class,
                                    TestChat {
                                        agent_name: state.name.clone(),
                                        turns: state.turns.clone(),
                                        draft: state.draft.clone(),
                                        is_answering: state.is_answering,
                                        is_active: is_in_view,
                                        should_reduce_motion: should_reduce_motion(),
                                        pressed,
                                        on_draft_change: move |text: String| session.act(BuilderAction::ChatTyped(text)),
                                        on_send: send,
                                    }
                                }
                            }
                        }
                    }
                }

                ReviewPanel {
                    state: state.clone(),
                    pressed,
                    on_publish: publish,
                    on_close: close_review,
                }
                LiveRegion { message }
            }
        }
    }
}
