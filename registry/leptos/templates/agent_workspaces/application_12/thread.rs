use leptos::prelude::*;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::streamed_text::StreamedText;

use super::data::{ANSWER, CODER, FOLLOW_UP_REPLY, PanelTab};
use super::pull_request::PullRequest;
use super::session::{ANSWER_WORD_MS, CodingState, Decision, Stage, has_reached};
use super::work_steps::WorkSteps;

const PERSON_BUBBLE: &str = "bg-foreground/[0.06] max-w-[85%] self-end rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed";

fn coder_tile() -> impl IntoView {
    let color = series_color_of(CODER.series);
    view! { <MeshTile seed=CODER.name color=color size=MeshTileSize::Lg /> }
}

fn numbered(texts: &[String]) -> Vec<(usize, String)> {
    let pairs = texts.iter().cloned().enumerate();
    pairs.collect()
}

fn follow_up_of(text: String) -> impl IntoView {
    view! {
        <p class=PERSON_BUBBLE>{text}</p>
        <div class="flex items-start gap-2.5">
            {coder_tile()}
            <p class="text-muted-foreground min-w-0 flex-1 pt-1 text-sm leading-relaxed">
                {FOLLOW_UP_REPLY}
            </p>
        </div>
    }
}

/// The conversation: the task, the coder's steps, its answer and its
/// request to open a pull request, then any follow-ups. It follows its last
/// line while the person has not scrolled away.
#[component]
pub fn Thread(
    state: Signal<CodingState>,
    pressed: Signal<Option<&'static str>>,
    is_active: Signal<bool>,
    on_show: Callback<PanelTab>,
    on_decide: Callback<Decision>,
) -> impl IntoView {
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let stage = Memo::new(move |_| state.with(|state| state.stage));
    let task = Memo::new(move |_| state.with(|state| state.task.clone()));
    let steps = Memo::new(move |_| state.with(|state| state.steps.clone()));
    let files_read = Memo::new(move |_| state.with(|state| state.files_read));
    let hunks_done = Memo::new(move |_| state.with(|state| state.hunks_done));
    let follow_ups = Memo::new(move |_| state.with(|state| numbered(&state.follow_ups)));
    let has_task = Memo::new(move |_| task.with(Option::is_some));
    let shows_answer = move || has_reached(stage.get(), Stage::Answering);
    let shows_request = move || has_reached(stage.get(), Stage::Asking);
    let is_working = Signal::derive(move || stage.get() == Stage::Working);
    let is_streaming = Signal::derive(move || stage.get() == Stage::Answering);
    let task_text = move || task.get().unwrap_or_default();
    let answer = Signal::stored(ANSWER.to_string());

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
                <Show when=move || !has_task.get()>
                    <p class="text-muted-foreground m-auto max-w-xs text-center text-[13px] leading-relaxed">
                        "Describe a bug. The agent reads the code, proves the bug with a failing test, fixes it and asks before it opens a pull request."
                    </p>
                </Show>
                <Show when=move || has_task.get()>
                    <p class=PERSON_BUBBLE>{task_text}</p>
                </Show>
                <Show when=move || has_task.get()>
                    <div class="flex items-start gap-2.5">
                        {coder_tile()}
                        <div class="flex min-w-0 flex-1 flex-col gap-3 pt-1">
                            <span class="sr-only">{CODER.name}</span>
                            <WorkSteps
                                steps=steps
                                files_read=files_read
                                hunks_done=hunks_done
                                is_working=is_working
                                on_show=on_show
                            />
                            <Show when=shows_answer>
                                <p class="text-sm leading-relaxed">
                                    <StreamedText
                                        text=answer
                                        is_streaming=is_streaming
                                        is_active=is_active
                                        word_ms=ANSWER_WORD_MS
                                    />
                                </p>
                            </Show>
                            <Show when=shows_request>
                                <PullRequest stage=stage pressed=pressed on_decide=on_decide />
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
