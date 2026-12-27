use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{PauseIcon, PlayIcon, RotateCcwIcon, SendIcon, StopIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::approval_card::ApprovalCard;
use super::marks::StepMark;
use super::model::{Desk, Run, RunState, StepState};

const STEP: &str = "before:bg-foreground/10 relative flex gap-3 pb-5 before:absolute before:top-6 before:bottom-0 before:left-3 before:w-px before:-translate-x-1/2 last:pb-0 last:before:hidden";

const LINE: &str = "text-muted-foreground text-[13px] transition-[opacity,translate] duration-200 starting:translate-y-1 starting:opacity-0 motion-reduce:transition-none";

fn title_look_of(state: StepState) -> &'static str {
    match state {
        StepState::Ahead => "text-muted-foreground",
        StepState::Skipped => "text-muted-foreground line-through",
        _ => "",
    }
}

#[component]
fn StepRow(index: usize, run: Memo<Run>) -> impl IntoView {
    let step = Memo::new(move |_| run.with(|run| run.step_view(index)));
    let title = move || step.get().map(|step| step.title);
    let state = Memo::new(move |_| {
        let state = step.get().map(|step| step.state);
        state.unwrap_or(StepState::Ahead)
    });
    let is_moving = Memo::new(move |_| run.with(|run| run.state == RunState::Running));
    let lines = move || step.get().map_or_else(Vec::new, |step| step.lines);
    let notes = move || {
        let notes = step.get().map_or_else(Vec::new, |step| step.notes);
        notes.into_iter().enumerate().collect::<Vec<_>>()
    };
    view! {
        <li class=STEP>
            <StepMark state=state is_moving=is_moving />
            <div class="min-w-0 flex-1 pt-0.5">
                <p class=move || {
                    cn(&["text-[13px] font-medium", title_look_of(state.get())])
                }>{title}</p>
                <For each=lines key=|line| *line let:line>
                    <p class=LINE>{line}</p>
                </For>
                <Show when=move || state.get() == StepState::Skipped>
                    <p class="text-muted-foreground text-[13px]">"Skipped, you said no"</p>
                </Show>
                <For each=notes key=|(place, _)| *place let:note>
                    <p class="bg-foreground/[0.04] mt-2 w-fit max-w-full rounded-lg px-3 py-1.5 text-[13px] wrap-anywhere">
                        {note.1}
                    </p>
                </For>
            </div>
        </li>
    }
}

#[component]
fn RunTools(state: Memo<RunState>, desk: RwSignal<Desk>) -> impl IntoView {
    let is_live = Memo::new(move |_| matches!(state.get(), RunState::Running | RunState::Paused));
    let is_over = Memo::new(move |_| matches!(state.get(), RunState::Done | RunState::Stopped));
    let resume = || {
        view! {
            <PlayIcon />
            "Resume"
        }
    };
    view! {
        <div class="flex shrink-0 items-center gap-1">
            <Show when=move || state.get() == RunState::Ready>
                <Button
                    size=ButtonSize::Sm
                    on_click=move |_| desk.update(Desk::toggle_pause)
                >
                    <PlayIcon />
                    "Start"
                </Button>
            </Show>
            <Show when=move || is_live.get()>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    attr:aria-keyshortcuts="P"
                    on_click=move |_| desk.update(Desk::toggle_pause)
                >
                    <Show when=move || state.get() == RunState::Running fallback=resume>
                        <PauseIcon />
                        "Pause"
                    </Show>
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    class="text-destructive-ink"
                    on_click=move |_| desk.update(Desk::stop)
                >
                    <StopIcon />
                    "Stop"
                </Button>
            </Show>
            <Show when=move || is_over.get()>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=move |_| desk.update(Desk::restart)
                >
                    <RotateCcwIcon />
                    "Run again"
                </Button>
            </Show>
        </div>
    }
}

#[component]
fn NoteForm(desk: RwSignal<Desk>) -> impl IntoView {
    let note = Signal::derive(move || desk.with(|desk| desk.note.clone()));
    let is_closed = Signal::derive(move || !desk.with(Desk::can_note));
    let cannot_send = Signal::derive(move || {
        let is_blank = note.with(|note| note.trim().is_empty());
        is_blank || is_closed.get()
    });
    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        desk.update(Desk::send_note);
    };
    view! {
        <form
            on:submit=send
            on:keydown=move |event: ev::KeyboardEvent| event.stop_propagation()
            class="flex shrink-0 gap-1.5 px-4 pt-2 pb-4 @3xl:px-6"
        >
            <Input
                attr:aria-label="Add an instruction"
                attr:placeholder="Add an instruction to this run"
                attr:autocomplete="off"
                disabled=is_closed
                value=note
                on_value_change=move |text: String| desk.update(|desk| desk.note = text)
            />
            <Button
                r#type="submit"
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                disabled=cannot_send
                attr:aria-label="Send the instruction"
            >
                <SendIcon />
            </Button>
        </form>
    }
}

#[component]
pub fn RunView(desk: RwSignal<Desk>) -> impl IntoView {
    let run = Memo::new(move |_| desk.with(Desk::current));
    let state = Memo::new(move |_| run.with(|run| run.state));
    let shape = Memo::new(move |_| run.with(|run| (run.id, run.step_count())));
    let approval = Memo::new(move |_| run.with(Run::approval));
    let result = Memo::new(move |_| run.with(Run::result));
    let steps = move || {
        let (_, count) = shape.get();
        (0..count)
            .map(|index| view! { <StepRow index=index run=run /> })
            .collect_view()
    };
    let answer = move || {
        let approval = approval.get();
        approval.map(|approval| view! { <ApprovalCard approval=approval desk=desk /> })
    };
    let outcome = move || {
        let result = result.get();
        result.map(|text| {
            view! {
                <section
                    aria-label="Result"
                    class="bg-success/10 rounded-xl p-4 transition-opacity duration-200 starting:opacity-0 motion-reduce:transition-none"
                >
                    <h3 class="text-sm font-medium">"Result"</h3>
                    <p class="mt-1 max-w-prose text-[13px]">{text}</p>
                </section>
            }
        })
    };
    view! {
        <div class="flex h-full min-h-0 flex-col">
            <header class="flex shrink-0 items-start gap-3 px-4 pt-4 pb-3 @3xl:px-6 @3xl:pt-5">
                <div class="min-w-0 flex-1">
                    <h2 class="text-base font-semibold">
                        {move || run.with(|run| run.title.clone())}
                    </h2>
                    <p class="text-muted-foreground text-xs tabular-nums">
                        {move || state.get().label()} ", " {move || run.with(Run::progress_text)}
                    </p>
                </div>
                <RunTools state=state desk=desk />
            </header>
            <div class="flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto px-4 py-2 @3xl:px-6">
                {outcome}
                <ol aria-label="Steps">{steps}</ol>
                {answer}
            </div>
            <NoteForm desk=desk />
        </div>
    }
}
