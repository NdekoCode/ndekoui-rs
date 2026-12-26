mod animated_size_cases;
mod drag_cases;
#[cfg(feature = "worst-case-generated")]
#[rustfmt::skip]
mod generated;
mod motion_number_cases;
mod word_roll_cases;

use leptos::prelude::*;

use self::animated_size_cases::AnimatedSizeCases;
use self::drag_cases::DragCases;
use self::motion_number_cases::MotionNumberCases;
use self::word_roll_cases::WordRollCases;

const WORST_CASE_PREFIX: &str = "/view/worst-case/";

pub fn worst_case_page_at(path: &str) -> Option<AnyView> {
    let name = path.strip_prefix(WORST_CASE_PREFIX)?;
    let page = match name {
        "animated-size" => view! { <AnimatedSizeCases /> }.into_any(),
        "motion-word-roll" => view! { <WordRollCases /> }.into_any(),
        "motion-number" => view! { <MotionNumberCases /> }.into_any(),
        "drag" => view! { <DragCases /> }.into_any(),
        _ => return generated_page_at(name),
    };
    Some(page)
}

#[cfg(feature = "worst-case-generated")]
fn generated_page_at(name: &str) -> Option<AnyView> {
    generated::page_at(name)
}

#[cfg(not(feature = "worst-case-generated"))]
fn generated_page_at(_name: &str) -> Option<AnyView> {
    None
}

#[component]
fn WorstCasePage(title: &'static str, children: Children) -> impl IntoView {
    view! {
        <main class="mx-auto flex w-full max-w-xl flex-col gap-10 px-4 py-10">
            <h1 class="text-lg font-semibold">{title}</h1>
            {children()}
        </main>
    }
}

#[component]
fn WorstCase(label: &'static str, children: Children) -> impl IntoView {
    view! {
        <section class="flex flex-col items-start gap-3">
            <h2 class="text-muted-foreground text-xs">{label}</h2>
            {children()}
        </section>
    }
}

fn next_step_of(step: usize, count: usize) -> usize {
    let next = step + 1;
    next % count
}
