use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{MicIcon, PauseIcon, PlayIcon, RotateCcwIcon, StopIcon};

use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::checkbox::Checkbox;
use crate::components::label::Label;

use self::parts::bubble::Thinking;
use self::parts::panel::{ENTER, HINT, PanelCard, WELL, use_delay, use_steps};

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
fn SourceLink(line: usize, on_pick: EventHandler<usize>) -> Element {
    let time = clock_of(LINES[line].at);
    rsx! {
        button {
            r#type: "button",
            class: LINK,
            aria_label: "Show the source at {time}",
            onclick: move |_| on_pick.call(line),
            "{time}"
        }
    }
}

#[component]
pub fn Assistant03() -> Element {
    let mut phase = use_signal(|| Phase::Ready);
    let mut second = use_signal(|| 0_usize);
    let mut source = use_signal(|| None::<usize>);
    let mut done = use_signal(|| [false; 3]);
    let mut is_recording = use_signal(|| false);
    let mut is_writing = use_signal(|| false);
    let step = phase();
    let heard = heard_lines_of(second(), step);
    let actions = covered_actions(heard);
    let finished = actions.iter().filter(|index| done()[**index]).count();

    let mut stop = move || {
        is_recording.set(false);
        phase.set(Phase::Writing);
        is_writing.set(true);
    };
    use_steps(is_recording, TICK_MS, move || {
        let next = *second.peek() + SECONDS_PER_TICK;
        second.set(next);
        if next >= LAST_SECOND {
            stop();
        }
    });
    use_delay(is_writing, WRITE_MS, move || {
        is_writing.set(false);
        phase.set(Phase::Done);
    });
    let mut record = move || {
        phase.set(Phase::Recording);
        is_recording.set(true);
    };
    let pause = move |_| {
        is_recording.set(false);
        phase.set(Phase::Paused);
    };
    let restart = move |_| {
        second.set(0);
        source.set(None);
        done.set([false; 3]);
        phase.set(Phase::Ready);
    };
    let pick = move |line: usize| source.set(Some(line));

    rsx! {
        PanelCard {
            class: "max-w-3xl",
            title: "Spring show, weekly meeting",
            hint: "Record, stop, and read the notes next to what was said.",
            note: "Simulated recording, played faster than real time.",
            div { class: cn(&[WELL, "flex flex-wrap items-center gap-3 p-3"]),
                span { "aria-hidden": "true", class: dot_class_of(step) }
                span { role: "status", class: "text-[13px] font-medium", {status_of(step)} }
                span { class: "text-muted-foreground text-[13px] tabular-nums", {clock_of(second())} }
                div { class: "ms-auto flex gap-1.5",
                    if step == Phase::Ready {
                        Button { onclick: move |_| record(),
                            MicIcon {}
                            "Record"
                        }
                    }
                    if step == Phase::Recording {
                        Button { variant: ButtonVariant::Outline, onclick: pause,
                            PauseIcon {}
                            "Pause"
                        }
                    }
                    if step == Phase::Paused {
                        Button { variant: ButtonVariant::Outline, onclick: move |_| record(),
                            PlayIcon {}
                            "Resume"
                        }
                    }
                    if step == Phase::Recording || step == Phase::Paused {
                        Button { onclick: move |_| stop(),
                            StopIcon {}
                            "Stop"
                        }
                    }
                    if step == Phase::Done {
                        Button { size: ButtonSize::Sm, variant: ButtonVariant::Ghost, onclick: restart,
                            RotateCcwIcon {}
                            "Record again"
                        }
                    }
                }
            }
            div { class: "grid gap-5 md:grid-cols-2",
                section { "aria-label": "Transcript", class: "flex min-h-56 flex-col gap-1",
                    h4 { class: "px-2 text-[13px] font-medium", "Transcript" }
                    if heard == 0 {
                        p { class: cn(&[HINT, "px-2"]), "The words appear here while you record." }
                    }
                    for (index, line) in LINES.iter().enumerate().take(heard) {
                        div { key: "{index}", class: line_class_of(source() == Some(index)),
                            span { class: "text-muted-foreground text-xs leading-5 tabular-nums", {clock_of(line.at)} }
                            p { class: "text-pretty",
                                span { class: "font-medium", "{line.speaker} " }
                                "{line.text}"
                            }
                        }
                    }
                }
                section { "aria-label": "Notes", "aria-live": "polite", class: "flex flex-col gap-3",
                    h4 { class: "text-[13px] font-medium", "Notes" }
                    if step == Phase::Writing {
                        Thinking { label: "Reading the transcript" }
                    } else if step != Phase::Done {
                        p { class: HINT, "The notes are written when you stop." }
                    }
                    if step == Phase::Done {
                        div { class: cn(&[ENTER, "flex flex-col gap-4 text-[13px]"]),
                            if is_covered(DECISION, heard) {
                                div { class: "flex flex-col gap-1",
                                    span { class: HINT, "Decided" }
                                    p {
                                        "The show opens on the twelfth. "
                                        SourceLink { line: DECISION, on_pick: pick }
                                    }
                                }
                            }
                            div { class: "flex flex-col gap-1.5",
                                span { class: HINT, {done_line_of(finished, actions.len())} }
                                if actions.is_empty() {
                                    p { "Nobody took an action in this part of the meeting." }
                                }
                                for index in actions.iter().copied() {
                                    div { key: "{index}", class: cn(&[WELL, "flex items-start gap-2.5 px-3 py-2"]),
                                        Label { class: "min-w-0 flex-1 items-start leading-normal font-normal",
                                            Checkbox {
                                                class: "mt-0.5",
                                                checked: done()[index],
                                                on_checked_change: move |next: bool| done.write()[index] = next,
                                            }
                                            span { class: "min-w-0",
                                                "{ACTIONS[index].text}"
                                                span { class: "text-muted-foreground block text-xs", "{ACTIONS[index].owner}" }
                                            }
                                        }
                                        SourceLink { line: ACTIONS[index].line, on_pick: pick }
                                    }
                                }
                            }
                            if is_covered(OPEN_POINT, heard) {
                                div { class: "flex flex-col gap-1",
                                    span { class: HINT, "Left open" }
                                    p {
                                        "Music for the evening. "
                                        SourceLink { line: OPEN_POINT, on_pick: pick }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
