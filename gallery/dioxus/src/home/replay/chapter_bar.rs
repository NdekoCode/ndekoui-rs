use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::timer_ring::TimerRing;
use crate::site::tray_style::TRAY_CELL;

use super::script::{CHAPTERS, chapter_progress_of};

const CHAPTER: &str = "group focus-visible:ring-ring/50 flex size-full p-5 text-left outline-none focus-visible:ring-[3px] max-sm:p-4";

const TITLE: &str = "flex items-center gap-2 text-sm font-medium transition-colors duration-150";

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
                class: cn(&[TRAY_CELL, CHAPTER]),
                span { class: "flex flex-col gap-1",
                    span { class: title_class_of(is_active),
                        TimerRing { share: progress(), class: "text-primary" }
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
            class: "grid grid-cols-2 gap-1.5 md:grid-cols-4",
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
