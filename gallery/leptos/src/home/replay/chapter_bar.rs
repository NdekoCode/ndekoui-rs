//! The chapters of the replay, as under a video: each fills while it plays
//! and jumps there on a click (`app/_home/replay/chapter-bar.tsx`).

use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::script::{CHAPTERS, Chapter, chapter_progress_of};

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
    chapter: &'static Chapter,
    index: usize,
    elapsed: Signal<f64>,
    active_index: Signal<usize>,
    on_seek: Callback<usize>,
) -> impl IntoView {
    let is_active = move || active_index.get() == index;
    let progress = Memo::new(move |_| chapter_progress_of(chapter, elapsed.get()));
    let fill = move || format!("scaleX({})", progress.get());
    view! {
        <li>
            <button
                type="button"
                aria-current=move || current_of(is_active())
                on:click=move |_| on_seek.run(index)
                class="group focus-visible:ring-ring/50 flex w-full flex-col gap-3 rounded-md text-left outline-none focus-visible:ring-[3px]"
            >
                <span class="bg-foreground/10 block h-0.5 w-full overflow-hidden rounded-full">
                    <span
                        style:transform=fill
                        class="bg-primary block h-full origin-left rounded-full"
                    ></span>
                </span>
                <span class="flex flex-col gap-1">
                    <span class=move || title_class_of(is_active())>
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
            class="grid grid-cols-2 gap-x-6 gap-y-6 md:grid-cols-4"
        >
            {chapters.collect_view()}
        </ol>
    }
}
