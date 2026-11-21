pub mod data;
pub mod mark_shape;

use leptos::prelude::*;
use ndekoui_leptos::cn;

use self::data::{MARKS, PlaceholderMark, SECTION};
use self::mark_shape::MarkShape;

fn is_repeated_mark(index: i32) -> bool {
    index >= MARKS.len() as i32
}

fn hidden_from_readers_of(is_repeated: bool) -> Option<bool> {
    if is_repeated {
        return Some(true);
    }
    None
}

/// `class` when `is_set`, else nothing, as `is_set && class` gives `cn`.
fn class_when(is_set: bool, class: &'static str) -> &'static str {
    if is_set {
        return class;
    }
    ""
}

fn mark_of((index, mark): (i32, &PlaceholderMark)) -> impl IntoView + use<> {
    let is_repeated = is_repeated_mark(index);
    let aria_hidden = hidden_from_readers_of(is_repeated).map(|flag| flag.to_string());
    let class = cn(&[
        "text-foreground/55 flex shrink-0 items-center gap-2.5 px-6 sm:px-9",
        class_when(is_repeated, "motion-reduce:hidden"),
    ]);
    let shape = mark.shape;
    view! {
        <li aria-hidden=aria_hidden class=class>
            <MarkShape shape=shape />
            <span class="text-base font-semibold whitespace-nowrap">{mark.name}</span>
        </li>
    }
}

/// Neutral drawn marks with fictional names that scroll in a continuous loop,
/// pause under the pointer and wrap into a still row when motion is reduced.
#[component]
pub fn LogoClouds01() -> impl IntoView {
    let marquee_loop = (0..).zip(MARKS.iter().chain(MARKS.iter())).map(mark_of);
    let marquee_loop = marquee_loop.collect_view();
    view! {
        <section class="px-4 py-12 sm:px-6 sm:py-16 lg:px-8">
            <div class="mx-auto flex max-w-6xl flex-col gap-8">
                <h2 class="text-muted-foreground text-center text-sm font-medium text-balance">
                    {SECTION.title}
                </h2>
                <div class="group relative overflow-hidden mask-x-from-85% motion-reduce:mask-none">
                    <ul
                        class="motion-safe:animate-marquee flex w-max [--marquee-duration:44s] group-hover:[animation-play-state:paused] motion-reduce:w-full motion-reduce:flex-wrap motion-reduce:justify-center motion-reduce:gap-y-6"
                    >
                        {marquee_loop}
                    </ul>
                </div>
                <p class="text-muted-foreground text-center text-xs text-balance">{SECTION.note}</p>
            </div>
        </section>
    }
}
