use leptos::prelude::*;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::activity_timeline::ActivityTimeline;
use super::cited_answer::CitedAnswer;
use super::data::{FOLLOW_UP_REPLY, RESEARCHER};
use super::session::{Decision, ResearchState, Stage};
use super::share_request::ShareRequest;

const PERSON_BUBBLE: &str = "bg-foreground/[0.06] max-w-[85%] self-end rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed";

fn researcher_tile() -> impl IntoView {
    let color = series_color_of(RESEARCHER.series);
    view! { <MeshTile seed=RESEARCHER.name color=color size=MeshTileSize::Lg /> }
}

fn numbered(texts: &[String]) -> Vec<(usize, String)> {
    let pairs = texts.iter().cloned().enumerate();
    pairs.collect()
}

fn follow_up_of(text: String) -> impl IntoView {
    view! {
        <p class=PERSON_BUBBLE>{text}</p>
        <div class="flex items-start gap-2.5">
            {researcher_tile()}
            <p class="text-muted-foreground min-w-0 flex-1 pt-1 text-sm leading-relaxed">
                {FOLLOW_UP_REPLY}
            </p>
        </div>
    }
}

/// The conversation: the question, the researcher's steps, its cited
/// answer and its request to share the memo, then any follow-ups. It
/// follows its last line while the person has not scrolled away.
#[component]
pub fn Thread(
    state: Signal<ResearchState>,
    pressed: Signal<Option<&'static str>>,
    is_active: Signal<bool>,
    on_decide: Callback<Decision>,
) -> impl IntoView {
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let stage = Memo::new(move |_| state.with(|state| state.stage));
    let question = Memo::new(move |_| state.with(|state| state.question.clone()));
    let activity = Memo::new(move |_| state.with(|state| state.activity.clone()));
    let started_at = Memo::new(move |_| state.with(|state| state.started_at));
    let ended_at = Memo::new(move |_| state.with(|state| state.ended_at));
    let demo_lit_source = Memo::new(move |_| state.with(|state| state.demo_lit_source));
    let follow_ups = Memo::new(move |_| state.with(|state| numbered(&state.follow_ups)));
    let has_question = Memo::new(move |_| question.with(Option::is_some));
    let shows_answer = move || stage.get() >= Stage::Answering;
    let shows_request = move || stage.get() >= Stage::Asking;
    let is_researching = Signal::derive(move || stage.get() == Stage::Researching);
    let is_streaming = Signal::derive(move || stage.get() == Stage::Answering);
    let question_text = move || question.get().unwrap_or_default();

    view! {
        <div
            node_ref=follow.scroller
            on:scroll=move |_| follow.update_pinned()
            class="min-h-0 flex-1 overflow-y-auto"
        >
            <div
                node_ref=follow.content.node()
                class="mx-auto flex min-h-full w-full max-w-2xl flex-col gap-5 px-4 py-5"
            >
                <Show when=move || !has_question.get()>
                    <p class="text-muted-foreground m-auto max-w-xs text-center text-[13px] leading-relaxed">
                        "Ask a question about the workspace. Each step shows here while the memo is written in its panel."
                    </p>
                </Show>
                <Show when=move || has_question.get()>
                    <p class=PERSON_BUBBLE>{question_text}</p>
                </Show>
                <Show when=move || has_question.get()>
                    <div class="flex items-start gap-2.5">
                        {researcher_tile()}
                        <div class="flex min-w-0 flex-1 flex-col gap-3">
                            <span class="sr-only">{RESEARCHER.name}</span>
                            <ActivityTimeline
                                activity=activity
                                is_researching=is_researching
                                started_at=started_at
                                ended_at=ended_at
                            />
                            <Show when=shows_answer>
                                <CitedAnswer
                                    is_streaming=is_streaming
                                    is_active=is_active
                                    demo_lit_source=demo_lit_source
                                />
                            </Show>
                            <Show when=shows_request>
                                <ShareRequest stage=stage pressed=pressed on_decide=on_decide />
                            </Show>
                        </div>
                    </div>
                </Show>
                <For each=move || follow_ups.get() key=|(index, _)| *index let:entry>
                    {follow_up_of(entry.1)}
                </For>
            </div>
        </div>
    }
}
