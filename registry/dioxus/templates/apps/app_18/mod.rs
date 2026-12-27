pub mod data;
pub mod dom;
pub mod drawing;
pub mod lessons;
pub mod model;
pub mod notes;
pub mod quiz;
pub mod scene;
pub mod theatre;

use dioxus::prelude::*;

use crate::components::ui::audio_player::{MediaOptions, MediaPlayer, use_media_player};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::data::LESSONS;
use self::lessons::{Lessons, open_lesson};
use self::model::{COUNT, Course, share_of};
use self::notes::Notes;
use self::quiz::Quiz;
use self::theatre::Theatre;

fn first_media() -> MediaOptions {
    let course = Course::new();
    let options = MediaOptions::simulated(course.lesson().duration);
    options.starting_at(course.position())
}

fn act_on_key(event: &KeyboardEvent, course: Signal<Course>, player: MediaPlayer) {
    let current = course.peek().current;
    let key = event.key().to_string();
    let lesson = match key.as_str() {
        "[" => current.checked_sub(1),
        "]" => course.peek().next(),
        _ => None,
    };
    if let Some(lesson) = lesson {
        open_lesson(course, player, lesson);
    }
}

#[component]
fn Headline(course: Signal<Course>) -> Element {
    let done = course.read().done_count();
    rsx! {
        header { class: "flex shrink-0 items-center gap-4 px-4 py-3 @3xl:px-5",
            div { class: "min-w-0 flex-1",
                h1 { class: "truncate text-sm font-semibold", "Paper and thread" }
                p { class: "text-muted-foreground truncate text-xs", "A first book by hand, with Wilma Aster" }
            }
            div { class: "flex shrink-0 items-center gap-3",
                span { class: "text-muted-foreground text-xs tabular-nums", "{done} of {COUNT} done" }
                div { "aria-hidden": "true", class: "bg-foreground/10 hidden h-1.5 w-32 overflow-hidden rounded-full @lg:block",
                    span { class: "bg-primary block h-full origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none", style: share_of(done) }
                }
            }
        }
    }
}

#[component]
pub fn App18() -> Element {
    let mut course = use_signal(Course::new);
    let player = use_media_player(first_media());
    use_effect(move || {
        if player.has_ended() {
            course.write().mark_watched();
        }
    });
    let lesson = course.read().lesson();
    let number = course.read().current + 1;
    let side = course.read().side.clone();
    let is_notes = side == "notes";
    let message = course.read().spoken.clone();
    rsx! {
        div {
            tabindex: "-1",
            onkeydown: move |event: KeyboardEvent| act_on_key(&event, course, player),
            class: "bg-sidebar text-foreground @container flex h-dvh min-h-[40rem] w-full flex-col overflow-hidden outline-none",
            Headline { course }
            div { class: "flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-3 pb-4 @4xl:flex-row @4xl:overflow-hidden @4xl:px-5",
                main { class: "flex min-w-0 flex-col gap-4 @4xl:min-h-0 @4xl:flex-1 @4xl:overflow-y-auto",
                    div { "data-course-video": "true", class: "w-full shrink-0 @4xl:mx-auto @4xl:max-w-[calc(56dvh*16/9)]",
                        Theatre { course, player }
                    }
                    div { class: "px-1",
                        p { class: "text-muted-foreground text-xs tabular-nums", "Lesson {number} of {LESSONS.len()}" }
                        h2 { class: "text-lg font-semibold", "{lesson.title}" }
                        p { class: "text-muted-foreground max-w-prose text-[13px]", "{lesson.about}" }
                    }
                    Quiz { course, player }
                }
                aside { "aria-label": "Course", class: "bg-card hairline-ring ring-border flex shrink-0 flex-col gap-3 rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @4xl:w-80",
                    Segments {
                        label: "Side panel",
                        value: side,
                        segments: vec![Segment::new("lessons", "Lessons"), Segment::new("notes", "Notes")],
                        on_value_change: move |side: String| course.write().side = side,
                        class: "w-full",
                    }
                    div { class: "min-h-0 flex-1 @4xl:overflow-y-auto",
                        if is_notes {
                            Notes { course, player }
                        } else {
                            Lessons { course, player }
                        }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
