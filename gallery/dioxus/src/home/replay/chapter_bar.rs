//! The chapters of the replay, as under a video: each fills while it plays
//! and jumps there on a click (`app/_home/replay/chapter-bar.tsx`).

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::script::{CHAPTERS, chapter_progress_of};

const TITLE: &str = "flex items-baseline gap-2 text-sm font-medium transition-colors duration-150";

fn title_class_of(is_active: bool) -> String {
    let mut tone = "";
    if !is_active {
        tone = "text-muted-foreground group-hover:text-foreground";
    }
    cn(&[TITLE, tone])
}

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("step");
    }
    None
}

fn number_of(index: usize) -> String {
    let position = index + 1;
    format!("{position:02}")
}

#[component]
fn ChapterButton(
    index: usize,
    elapsed: Memo<f64>,
    is_active: bool,
    on_seek: EventHandler<usize>,
) -> Element {
    let chapter = &CHAPTERS[index];
    let title = chapter.title;
    let detail = chapter.detail;
    let progress = use_memo(move || chapter_progress_of(&CHAPTERS[index], elapsed()));
    let number = number_of(index);
    rsx! {
        li {
            button {
                r#type: "button",
                aria_current: current_of(is_active),
                onclick: move |_| on_seek.call(index),
                class: "group focus-visible:ring-ring/50 flex w-full flex-col gap-3 rounded-md text-left outline-none focus-visible:ring-[3px]",
                span { class: "bg-foreground/10 block h-0.5 w-full overflow-hidden rounded-full",
                    span {
                        style: "transform:scaleX({progress})",
                        class: "bg-primary block h-full origin-left rounded-full",
                    }
                }
                span { class: "flex flex-col gap-1",
                    span { class: title_class_of(is_active),
                        span { class: "text-muted-foreground font-mono text-xs tabular-nums",
                            "{number}"
                        }
                        "{title}"
                    }
                    span { class: "text-muted-foreground text-sm text-pretty", "{detail}" }
                }
            }
        }
    }
}

#[component]
pub fn ChapterBar(
    elapsed: Memo<f64>,
    active_index: usize,
    on_seek: EventHandler<usize>,
) -> Element {
    rsx! {
        ol {
            aria_label: "Chapters of the replay",
            class: "grid grid-cols-2 gap-x-6 gap-y-6 md:grid-cols-4",
            for index in 0..CHAPTERS.len() {
                ChapterButton {
                    key: "{index}",
                    index,
                    elapsed,
                    is_active: index == active_index,
                    on_seek,
                }
            }
        }
    }
}
