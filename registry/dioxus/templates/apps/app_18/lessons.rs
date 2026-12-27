use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, ListChecksIcon, PlayIcon};

use crate::components::ui::audio_player::{MediaOptions, MediaPlayer};

use super::data::LESSONS;
use super::dom::show_video;
use super::model::{Course, Standing, clock_of, standing_text_of};

const ROW: &str = "focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-3 rounded-lg px-2.5 py-2.5 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-inset";

const MARK: &str = "flex size-7 shrink-0 items-center justify-center rounded-full transition-colors duration-200 [&_svg]:size-3.5";

fn row_look_of(is_current: bool) -> &'static str {
    if is_current {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.03]"
}

fn mark_look_of(standing: Standing) -> &'static str {
    match standing {
        Standing::Fresh => "bg-foreground/5 text-muted-foreground",
        Standing::Watched => "bg-warning/10 text-warning-foreground",
        Standing::Done => "bg-success/10 text-success-foreground",
    }
}

fn current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("step");
    }
    None
}

pub fn open_lesson(mut course: Signal<Course>, player: MediaPlayer, lesson: usize) {
    let left_at = player.position();
    course.write().open(lesson, left_at);
    let position = course.peek().position();
    let options = MediaOptions::simulated(LESSONS[lesson].duration);
    player.load(options.starting_at(position));
    show_video();
}

#[component]
fn LessonRow(index: usize, course: Signal<Course>, player: MediaPlayer) -> Element {
    let lesson = LESSONS[index];
    let standing = course.read().standing(index);
    let is_current = course.read().current == index;
    let length = clock_of(lesson.duration);
    rsx! {
        li {
            button {
                r#type: "button",
                "aria-current": current_of(is_current),
                onclick: move |_| open_lesson(course, player, index),
                class: cn(&[ROW, row_look_of(is_current)]),
                span { "aria-hidden": "true", class: cn(&[MARK, mark_look_of(standing)]),
                    match standing {
                        Standing::Fresh => rsx! {
                            PlayIcon {}
                        },
                        Standing::Watched => rsx! {
                            ListChecksIcon {}
                        },
                        Standing::Done => rsx! {
                            CheckIcon {}
                        },
                    }
                }
                span { class: "min-w-0 flex-1",
                    span { class: "block truncate text-[13px] font-medium", "{lesson.title}" }
                    span { class: "text-muted-foreground block text-xs", "{standing_text_of(standing)}" }
                }
                span { class: "text-muted-foreground text-xs tabular-nums", "{length}" }
            }
        }
    }
}

#[component]
pub fn Lessons(course: Signal<Course>, player: MediaPlayer) -> Element {
    rsx! {
        ol { "aria-label": "Lessons", class: "flex flex-col gap-px",
            for index in 0..LESSONS.len() {
                LessonRow { key: "{index}", index, course, player }
            }
        }
    }
}
