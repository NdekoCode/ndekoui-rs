use dioxus::prelude::*;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::streamed_text::StreamedText;

use super::data::{ANSWER, CODER, FOLLOW_UP_REPLY, PanelTab};
use super::pull_request::PullRequest;
use super::session::{ANSWER_WORD_MS, CodingState, Decision, Stage, has_reached};
use super::work_steps::WorkSteps;

const PERSON_BUBBLE: &str = "bg-foreground/[0.06] max-w-[85%] self-end rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed";

fn coder_tile() -> Element {
    let color = series_color_of(CODER.series);
    rsx! {
        MeshTile { seed: CODER.name, color, size: MeshTileSize::Lg }
    }
}

/// The conversation: the task, the coder's steps, its answer and its
/// request to open a pull request, then any follow-ups. It follows its last
/// line while the person has not scrolled away.
#[component]
pub fn Thread(
    state: CodingState,
    #[props(!optional)] pressed: Option<&'static str>,
    is_active: bool,
    on_show: EventHandler<PanelTab>,
    on_decide: EventHandler<Decision>,
) -> Element {
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let stage = state.stage;
    let has_task = state.task.is_some();
    let task = state.task.clone().unwrap_or_default();
    let shows_answer = has_reached(stage, Stage::Answering);
    let shows_request = has_reached(stage, Stage::Asking);
    let follow_ups = state.follow_ups.iter().enumerate();

    rsx! {
        div {
            onmounted: move |event| follow.on_mounted(event),
            onscroll: move |event| follow.update_pinned(event),
            class: "min-h-0 flex-1 overflow-y-auto",
            div {
                onresize: move |_| follow.follow(),
                class: "mx-auto flex min-h-full w-full max-w-2xl flex-col gap-5 px-4 py-5",
                if !has_task {
                    p { class: "text-muted-foreground m-auto max-w-xs text-center text-[13px] leading-relaxed",
                        "Describe a bug. The agent reads the code, proves the bug with a failing test, fixes it and asks before it opens a pull request."
                    }
                }
                if has_task {
                    p { class: PERSON_BUBBLE, "{task}" }
                }
                if has_task {
                    div { class: "flex items-start gap-2.5",
                        {coder_tile()}
                        div { class: "flex min-w-0 flex-1 flex-col gap-3 pt-1",
                            span { class: "sr-only", "{CODER.name}" }
                            WorkSteps {
                                steps: state.steps.clone(),
                                files_read: state.files_read,
                                hunks_done: state.hunks_done,
                                is_working: stage == Stage::Working,
                                on_show,
                            }
                            if shows_answer {
                                p { class: "text-sm leading-relaxed",
                                    StreamedText {
                                        text: ANSWER,
                                        is_streaming: stage == Stage::Answering,
                                        is_active,
                                        word_ms: ANSWER_WORD_MS,
                                    }
                                }
                            }
                            if shows_request {
                                PullRequest { stage, pressed, on_decide }
                            }
                        }
                    }
                }
                for (index, text) in follow_ups {
                    Fragment { key: "{index}",
                        p { class: PERSON_BUBBLE, "{text}" }
                        div { class: "flex items-start gap-2.5",
                            {coder_tile()}
                            p { class: "text-muted-foreground min-w-0 flex-1 pt-1 text-sm leading-relaxed",
                                "{FOLLOW_UP_REPLY}"
                            }
                        }
                    }
                }
            }
        }
    }
}
