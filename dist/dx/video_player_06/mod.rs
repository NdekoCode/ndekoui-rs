use self::parts::control_row::{CARD, ControlRow};
use self::parts::scene::{Scene, SceneKind};
use crate::components::media_clock::format_clock;
use crate::components::audio_player::{
    MediaOptions, MediaSeekBar, SpeedButton, use_media_player,
};
use crate::components::button::Button;
use crate::components::progress::Progress;
use crate::components::video_player::{VideoControls, VideoPlayer, VideoStage};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CircleCheckIcon, LockIcon, PlayIcon};

const LESSON_COUNT: usize = 5;

const LAST: usize = LESSON_COUNT - 1;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Lesson {
    title: &'static str,
    duration: f64,
    scene: SceneKind,
}

type Progression = [bool; LESSON_COUNT];

const LESSONS: [Lesson; LESSON_COUNT] = [
    Lesson {
        title: "What a tide table tells you",
        duration: 42_000.0,
        scene: SceneKind::Coast,
    },
    Lesson {
        title: "Reading heights and hours",
        duration: 36_000.0,
        scene: SceneKind::Lesson,
    },
    Lesson {
        title: "Wind against tide",
        duration: 51_000.0,
        scene: SceneKind::Balloon,
    },
    Lesson {
        title: "Entering a harbour at night",
        duration: 47_000.0,
        scene: SceneKind::Harbour,
    },
    Lesson {
        title: "Plan your own crossing",
        duration: 64_000.0,
        scene: SceneKind::Lesson,
    },
];

const STARTING_PROGRESS: Progression = [true, false, false, false, false];

const ROOT: &str = "@container w-full max-w-4xl p-3";

const GRID: &str = "grid gap-4 @2xl:grid-cols-[minmax(0,1fr)_17rem]";

const ROW: &str = "focus-visible:ring-ring/25 enabled:hover:bg-foreground/[0.04] flex w-full items-center gap-2.5 rounded-lg px-2 py-2 text-start text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px] disabled:opacity-50";

const CURRENT_ROW: &str = "bg-primary/10 enabled:hover:bg-primary/10 font-medium";

fn row_class_of(is_current: bool) -> &'static str {
    if is_current {
        return CURRENT_ROW;
    }
    ""
}

fn is_locked(index: usize, done: Progression) -> bool {
    let is_last = index == LAST;
    let earlier = done.iter().take(LAST);
    let has_done_rest = earlier.copied().all(|is_done| is_done);
    is_last && !has_done_rest
}

fn done_count_of(done: Progression) -> usize {
    done.into_iter().filter(|is_done| *is_done).count()
}

fn with_done(mut done: Progression, index: usize) -> Progression {
    if let Some(slot) = done.get_mut(index) {
        *slot = true;
    }
    done
}

fn next_lesson_of(done: Progression) -> Option<usize> {
    done.iter().position(|is_done| !is_done)
}

fn options_of(index: usize) -> MediaOptions {
    MediaOptions::simulated(LESSONS[index].duration)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowState {
    Done,
    Open,
    Locked,
}

fn row_state_of(index: usize, done: Progression) -> RowState {
    if done[index] {
        return RowState::Done;
    }
    if is_locked(index, done) {
        return RowState::Locked;
    }
    RowState::Open
}

fn state_words_of(state: RowState) -> &'static str {
    match state {
        RowState::Done => "Finished",
        RowState::Open => "Not finished",
        RowState::Locked => "Opens after the other lessons",
    }
}

fn row_glyph_of(state: RowState) -> Element {
    match state {
        RowState::Done => rsx! {
            CircleCheckIcon { class: "text-success-foreground size-4 shrink-0" }
        },
        RowState::Open => rsx! {
            PlayIcon { class: "text-muted-foreground size-4 shrink-0" }
        },
        RowState::Locked => rsx! {
            LockIcon { class: "text-muted-foreground size-4 shrink-0" }
        },
    }
}

#[component]
pub fn VideoPlayer06() -> Element {
    let player = use_media_player(options_of(1));
    let mut current = use_signal(|| 1_usize);
    let mut done = use_signal(|| STARTING_PROGRESS);
    let lesson = LESSONS[current()];
    let count = done_count_of(done());
    let mut open_lesson = move |index: usize| {
        current.set(index);
        player.load(options_of(index));
        player.play();
    };
    use_effect(move || {
        if player.has_ended() {
            let index = *current.peek();
            let next = with_done(*done.peek(), index);
            done.set(next);
        }
    });
    rsx! {
        div { class: cn(&[CARD, ROOT]),
            div { class: GRID,
                div { class: "min-w-0",
                    VideoPlayer { player, label: lesson.title, class: "rounded-lg",
                        VideoStage { player,
                            Scene { kind: lesson.scene, time: player.position() }
                        }
                        VideoControls { player,
                            MediaSeekBar { player, label: "Seek in the lesson" }
                            ControlRow { player,
                                SpeedButton { player }
                            }
                        }
                    }
                    div { class: "flex min-h-12 flex-wrap items-center justify-between gap-2 pt-3",
                        div { class: "min-w-0",
                            h3 { class: "truncate text-sm font-medium", "{lesson.title}" }
                            p { class: "text-muted-foreground text-xs",
                                "Lesson {current() + 1} of {LESSON_COUNT}"
                            }
                        }
                        if player.has_ended() {
                            if let Some(next) = next_lesson_of(done()) {
                                Button {
                                    r#type: "button",
                                    onclick: move |_| open_lesson(next),
                                    "Start the next lesson"
                                }
                            } else {
                                p { class: "text-success-foreground text-[13px] font-medium",
                                    "Course finished"
                                }
                            }
                        }
                    }
                }
                div { class: "flex min-w-0 flex-col gap-3",
                    div { class: "flex flex-col gap-2 px-2",
                        div { class: "flex items-baseline justify-between",
                            h4 { class: "text-sm font-medium", "Tides for beginners" }
                            span { class: "text-muted-foreground text-xs tabular-nums",
                                "{count} of {LESSON_COUNT} finished"
                            }
                        }
                        Progress {
                            value: count as f64,
                            max: LESSON_COUNT as f64,
                            "aria-label": "Lessons finished",
                        }
                    }
                    ol { class: "flex flex-col gap-0.5",
                        for (index , item) in LESSONS.into_iter().enumerate() {
                            li { key: "{item.title}",
                                button {
                                    r#type: "button",
                                    class: cn(&[ROW, row_class_of(index == current())]),
                                    disabled: is_locked(index, done()),
                                    "aria-current": (index == current()).then_some("true"),
                                    onclick: move |_| open_lesson(index),
                                    {row_glyph_of(row_state_of(index, done()))}
                                    span { class: "min-w-0 flex-1 truncate", "{item.title}" }
                                    span { class: "sr-only",
                                        {state_words_of(row_state_of(index, done()))}
                                    }
                                    span { class: "text-muted-foreground text-xs font-normal tabular-nums",
                                        {format_clock(item.duration)}
                                    }
                                }
                            }
                        }
                    }
                    if is_locked(LAST, done()) {
                        p { class: "text-muted-foreground px-2 text-xs",
                            "The last lesson opens once the others are finished"
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
