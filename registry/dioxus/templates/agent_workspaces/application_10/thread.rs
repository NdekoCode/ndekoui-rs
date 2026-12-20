use dioxus::prelude::*;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::activity_timeline::ActivityTimeline;
use super::cited_answer::CitedAnswer;
use super::data::{FOLLOW_UP_REPLY, RESEARCHER};
use super::session::{Decision, ResearchState, Stage};
use super::share_request::ShareRequest;

const PERSON_BUBBLE: &str = "bg-foreground/[0.06] max-w-[85%] self-end rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed";

fn researcher_tile() -> Element {
    let color = series_color_of(RESEARCHER.series);
    rsx! {
        MeshTile { seed: RESEARCHER.name, color, size: MeshTileSize::Lg }
    }
}

/// The conversation: the question, the researcher's steps, its cited
/// answer and its request to share the memo, then any follow-ups. It
/// follows its last line while the person has not scrolled away.
#[component]
pub fn Thread(
    state: ResearchState,
    #[props(!optional)] pressed: Option<&'static str>,
    is_active: bool,
    on_decide: EventHandler<Decision>,
) -> Element {
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let stage = state.stage;
    let has_question = state.question.is_some();
    let question = state.question.clone();
    let question = question.unwrap_or_default();
    let shows_answer = stage >= Stage::Answering;
    let shows_request = stage >= Stage::Asking;
    let follow_ups = state.follow_ups.iter().enumerate();

    rsx! {
        div {
            onmounted: move |event| follow.on_mounted(event),
            onscroll: move |event| follow.update_pinned(event),
            class: "min-h-0 flex-1 overflow-y-auto",
            div {
                onresize: move |_| follow.follow(),
                class: "mx-auto flex min-h-full w-full max-w-2xl flex-col gap-5 px-4 py-5",
                if !has_question {
                    p { class: "text-muted-foreground m-auto max-w-xs text-center text-[13px] leading-relaxed",
                        "Ask a question about the workspace. Each step shows here while the memo is written in its panel."
                    }
                }
                if has_question {
                    p { class: PERSON_BUBBLE, "{question}" }
                }
                if has_question {
                    div { class: "flex items-start gap-2.5",
                        {researcher_tile()}
                        div { class: "flex min-w-0 flex-1 flex-col gap-3",
                            span { class: "sr-only", "{RESEARCHER.name}" }
                            ActivityTimeline {
                                activity: state.activity.clone(),
                                is_researching: stage == Stage::Researching,
                                started_at: state.started_at,
                                ended_at: state.ended_at,
                            }
                            if shows_answer {
                                CitedAnswer {
                                    is_streaming: stage == Stage::Answering,
                                    is_active,
                                    demo_lit_source: state.demo_lit_source,
                                }
                            }
                            if shows_request {
                                ShareRequest { stage, pressed, on_decide }
                            }
                        }
                    }
                }
                for (index, text) in follow_ups {
                    Fragment { key: "{index}",
                        p { class: PERSON_BUBBLE, "{text}" }
                        div { class: "flex items-start gap-2.5",
                            {researcher_tile()}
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
