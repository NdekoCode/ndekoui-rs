use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{MicIcon, PauseIcon, PlayIcon, RotateCcwIcon, StopIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

use super::parts::bubble::Thinking;
use super::parts::panel::{ENTER, HINT, PanelCard, WELL, use_delay, use_steps};

const TICK_MS: u64 = 250;

const WRITE_MS: u64 = 1_600;

const SECONDS_PER_TICK: usize = 6;

const LAST_SECOND: usize = 180;

const LINK: &str = "text-primary focus-visible:ring-ring/40 cursor-pointer rounded-sm text-xs tabular-nums underline-offset-4 outline-none hover:underline focus-visible:ring-2";

struct Line {
    at: usize,
    speaker: &'static str,
    text: &'static str,
}

static LINES: [Line; 6] = [
    Line {
        at: 0,
        speaker: "Ida",
        text: "Let us settle the opening of the spring show.",
    },
    Line {
        at: 30,
        speaker: "Jonas",
        text: "The lights arrive on the ninth. I need one day to hang them.",
    },
    Line {
        at: 66,
        speaker: "Mara",
        text: "Then we open on the twelfth. I will send the invitations tomorrow.",
    },
    Line {
        at: 102,
        speaker: "Ida",
        text: "Good. Jonas, can you ask the printer for the wall labels?",
    },
    Line {
        at: 132,
        speaker: "Jonas",
        text: "Yes, by Friday.",
    },
    Line {
        at: 156,
        speaker: "Ida",
        text: "We leave the music for next week.",
    },
];

struct Action {
    text: &'static str,
    owner: &'static str,
    line: usize,
}

static ACTIONS: [Action; 3] = [
    Action {
        text: "Send the invitations",
        owner: "Mara, tomorrow",
        line: 2,
    },
    Action {
        text: "Order the wall labels",
        owner: "Jonas, by Friday",
        line: 4,
    },
    Action {
        text: "Hang the lights",
        owner: "Jonas, on the tenth",
        line: 1,
    },
];

const DECISION: usize = 2;

const OPEN_POINT: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Ready,
    Recording,
    Paused,
    Writing,
    Done,
}

fn clock_of(second: usize) -> String {
    let minutes = second / 60;
    let rest = second % 60;
    format!("{minutes}:{rest:02}")
}

fn heard_lines_of(second: usize, phase: Phase) -> usize {
    if phase == Phase::Ready {
        return 0;
    }
    LINES.iter().filter(|line| line.at <= second).count()
}

fn line_class_of(is_source: bool) -> String {
    let base = "grid grid-cols-[2.25rem_minmax(0,1fr)] gap-x-2 rounded-md px-2 py-1.5 text-[13px] transition-colors duration-200";
    if is_source {
        return cn(&[ENTER, base, "bg-primary/10"]);
    }
    cn(&[ENTER, base])
}

fn is_covered(line: usize, heard: usize) -> bool {
    line < heard
}

fn covered_actions(heard: usize) -> Vec<usize> {
    let indexes = 0..ACTIONS.len();
    indexes
        .filter(|index| is_covered(ACTIONS[*index].line, heard))
        .collect()
}

fn status_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Ready => "Ready to record",
        Phase::Recording => "Recording",
        Phase::Paused => "Paused",
        Phase::Writing => "Writing the notes",
        Phase::Done => "Notes are ready",
    }
}

fn dot_class_of(phase: Phase) -> &'static str {
    if phase == Phase::Recording {
        return "bg-destructive size-2 animate-pulse rounded-full";
    }
    "bg-foreground/30 size-2 rounded-full"
}

fn done_line_of(done: usize, total: usize) -> String {
    let actions = count_of(total, "action", None);
    format!("{actions}, {done} done")
}

#[component]
fn SourceLink(line: usize, source: RwSignal<Option<usize>>) -> impl IntoView {
    let time = clock_of(LINES[line].at);
    let label = format!("Show the source at {time}");
    view! {
        <button
            type="button"
            class=LINK
            aria-label=label
            on:click=move |_| source.set(Some(line))
        >
            {time}
        </button>
    }
}

#[component]
fn ActionRow(
    index: usize,
    done: RwSignal<[bool; 3]>,
    source: RwSignal<Option<usize>>,
) -> impl IntoView {
    let action = &ACTIONS[index];
    let is_done = Signal::derive(move || done.get()[index]);
    let change = move |next: bool| done.update(|current| current[index] = next);
    view! {
        <div class=cn(&[WELL, "flex items-start gap-2.5 px-3 py-2"])>
            <Label class="min-w-0 flex-1 items-start leading-normal font-normal">
                <Checkbox class="mt-0.5" checked=is_done on_checked_change=change />
                <span class="min-w-0">
                    {action.text}
                    <span class="text-muted-foreground block text-xs">{action.owner}</span>
                </span>
            </Label>
            <SourceLink line=action.line source=source />
        </div>
    }
}

#[component]
pub fn Assistant03() -> impl IntoView {
    let phase = RwSignal::new(Phase::Ready);
    let second = RwSignal::new(0_usize);
    let source = RwSignal::new(None::<usize>);
    let done = RwSignal::new([false; 3]);
    let is_recording = RwSignal::new(false);
    let is_writing = RwSignal::new(false);
    let heard = Memo::new(move |_| heard_lines_of(second.get(), phase.get()));
    let actions = Memo::new(move |_| covered_actions(heard.get()));
    let finished = move || {
        let marks = done.get();
        actions.with(|indexes| indexes.iter().filter(|index| marks[**index]).count())
    };
    let is_step = move |step: Phase| phase.get() == step;
    let is_open = move || is_step(Phase::Recording) || is_step(Phase::Paused);
    let is_before = move || !is_step(Phase::Writing) && !is_step(Phase::Done);

    let stop = move || {
        is_recording.set(false);
        phase.set(Phase::Writing);
        is_writing.set(true);
    };
    use_steps(is_recording, TICK_MS, move || {
        let next = second.get_untracked() + SECONDS_PER_TICK;
        second.set(next);
        if next >= LAST_SECOND {
            stop();
        }
    });
    use_delay(is_writing, WRITE_MS, move || {
        is_writing.set(false);
        phase.set(Phase::Done);
    });
    let record = move |_: ev::MouseEvent| {
        phase.set(Phase::Recording);
        is_recording.set(true);
    };
    let pause = move |_: ev::MouseEvent| {
        is_recording.set(false);
        phase.set(Phase::Paused);
    };
    let finish = move |_: ev::MouseEvent| stop();
    let restart = move |_: ev::MouseEvent| {
        second.set(0);
        source.set(None);
        done.set([false; 3]);
        phase.set(Phase::Ready);
    };
    let line_view = move |index: usize| {
        let line = &LINES[index];
        view! {
            <div class=move || line_class_of(source.get() == Some(index))>
                <span class="text-muted-foreground text-xs leading-5 tabular-nums">
                    {clock_of(line.at)}
                </span>
                <p class="text-pretty">
                    <span class="font-medium">{line.speaker} " "</span>
                    {line.text}
                </p>
            </div>
        }
    };

    view! {
        <PanelCard
            class="max-w-3xl"
            title="Spring show, weekly meeting"
            hint="Record, stop, and read the notes next to what was said."
            note="Simulated recording, played faster than real time."
        >
            <div class=cn(&[WELL, "flex flex-wrap items-center gap-3 p-3"])>
                <span aria-hidden="true" class=move || dot_class_of(phase.get())></span>
                <span role="status" class="text-[13px] font-medium">
                    {move || status_of(phase.get())}
                </span>
                <span class="text-muted-foreground text-[13px] tabular-nums">
                    {move || clock_of(second.get())}
                </span>
                <div class="ms-auto flex gap-1.5">
                    <Show when=move || is_step(Phase::Ready)>
                        <Button on_click=record>
                            <MicIcon />
                            "Record"
                        </Button>
                    </Show>
                    <Show when=move || is_step(Phase::Recording)>
                        <Button variant=ButtonVariant::Outline on_click=pause>
                            <PauseIcon />
                            "Pause"
                        </Button>
                    </Show>
                    <Show when=move || is_step(Phase::Paused)>
                        <Button variant=ButtonVariant::Outline on_click=record>
                            <PlayIcon />
                            "Resume"
                        </Button>
                    </Show>
                    <Show when=is_open>
                        <Button on_click=finish>
                            <StopIcon />
                            "Stop"
                        </Button>
                    </Show>
                    <Show when=move || is_step(Phase::Done)>
                        <Button
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Ghost
                            on_click=restart
                        >
                            <RotateCcwIcon />
                            "Record again"
                        </Button>
                    </Show>
                </div>
            </div>
            <div class="grid gap-5 md:grid-cols-2">
                <section aria-label="Transcript" class="flex min-h-56 flex-col gap-1">
                    <h4 class="px-2 text-[13px] font-medium">"Transcript"</h4>
                    <Show when=move || heard.get() == 0>
                        <p class=cn(&[HINT, "px-2"])>
                            "The words appear here while you record."
                        </p>
                    </Show>
                    <For each=move || 0..heard.get() key=|index| *index children=line_view />
                </section>
                <section aria-label="Notes" aria-live="polite" class="flex flex-col gap-3">
                    <h4 class="text-[13px] font-medium">"Notes"</h4>
                    <Show when=move || is_step(Phase::Writing)>
                        <Thinking label="Reading the transcript" />
                    </Show>
                    <Show when=is_before>
                        <p class=HINT>"The notes are written when you stop."</p>
                    </Show>
                    <Show when=move || is_step(Phase::Done)>
                        <div class=cn(&[ENTER, "flex flex-col gap-4 text-[13px]"])>
                            <Show when=move || is_covered(DECISION, heard.get())>
                                <div class="flex flex-col gap-1">
                                    <span class=HINT>"Decided"</span>
                                    <p>
                                        "The show opens on the twelfth. "
                                        <SourceLink line=DECISION source=source />
                                    </p>
                                </div>
                            </Show>
                            <div class="flex flex-col gap-1.5">
                                <span class=HINT>
                                    {move || done_line_of(finished(), actions.with(Vec::len))}
                                </span>
                                <Show when=move || actions.with(Vec::is_empty)>
                                    <p>"Nobody took an action in this part of the meeting."</p>
                                </Show>
                                <For each=move || actions.get() key=|index| *index let:index>
                                    <ActionRow index=index done=done source=source />
                                </For>
                            </div>
                            <Show when=move || is_covered(OPEN_POINT, heard.get())>
                                <div class="flex flex-col gap-1">
                                    <span class=HINT>"Left open"</span>
                                    <p>
                                        "Music for the evening. "
                                        <SourceLink line=OPEN_POINT source=source />
                                    </p>
                                </div>
                            </Show>
                        </div>
                    </Show>
                </section>
            </div>
        </PanelCard>
    }
}
