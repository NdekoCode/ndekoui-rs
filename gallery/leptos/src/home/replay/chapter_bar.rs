use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::timer_ring::TimerRing;
use crate::site::tray_style::TRAY_CELL;

use super::script::{CHAPTERS, Chapter, chapter_progress_of};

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
    chapter: &'static Chapter,
    index: usize,
    elapsed: Signal<f64>,
    active_index: Signal<usize>,
    on_seek: Callback<usize>,
) -> impl IntoView {
    let is_active = move || active_index.get() == index;
    let progress = Memo::new(move |_| chapter_progress_of(chapter, elapsed.get()));
    view! {
        <li>
            <button
                type="button"
                aria-current=move || current_of(is_active())
                on:click=move |_| on_seek.run(index)
                class=cn(&[TRAY_CELL, CHAPTER])
            >
                <span class="flex flex-col gap-1">
                    <span class=move || title_class_of(is_active())>
                        <TimerRing share=progress class="text-primary" />
                        <span class="text-muted-foreground font-mono text-xs tabular-nums">
                            {number_of(index)}
                        </span>
                        {chapter.title}
                    </span>
                    <span class="text-muted-foreground text-sm text-pretty">{chapter.detail}</span>
                </span>
            </button>
        </li>
    }
}

#[component]
pub fn ChapterBar(
    elapsed: Signal<f64>,
    active_index: Signal<usize>,
    on_seek: Callback<usize>,
) -> impl IntoView {
    let chapters = CHAPTERS.iter().enumerate().map(|(index, chapter)| {
        view! { <ChapterButton chapter index elapsed active_index on_seek /> }
    });
    view! {
        <ol
            aria-label="Chapters of the replay"
            class="grid grid-cols-2 gap-1.5 md:grid-cols-4"
        >
            {chapters.collect_view()}
        </ol>
    }
}
