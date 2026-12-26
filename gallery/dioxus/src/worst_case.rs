mod animated_size_cases;
mod drag_cases;
#[cfg(feature = "worst-case-generated")]
#[rustfmt::skip]
mod generated;
mod motion_number_cases;
mod word_roll_cases;

use dioxus::prelude::*;

use self::animated_size_cases::AnimatedSizeCases;
use self::drag_cases::DragCases;
use self::motion_number_cases::MotionNumberCases;
use self::word_roll_cases::WordRollCases;

const WORST_CASE_PREFIX: &str = "/view/worst-case/";

pub fn worst_case_page_at(path: &str) -> Option<Element> {
    let name = path.strip_prefix(WORST_CASE_PREFIX)?;
    let page = match name {
        "animated-size" => rsx! {
            AnimatedSizeCases {}
        },
        "motion-word-roll" => rsx! {
            WordRollCases {}
        },
        "motion-number" => rsx! {
            MotionNumberCases {}
        },
        "drag" => rsx! {
            DragCases {}
        },
        _ => return generated_page_at(name),
    };
    Some(page)
}

#[cfg(feature = "worst-case-generated")]
fn generated_page_at(name: &str) -> Option<Element> {
    generated::page_at(name)
}

#[cfg(not(feature = "worst-case-generated"))]
fn generated_page_at(_name: &str) -> Option<Element> {
    None
}

#[component]
fn WorstCasePage(title: &'static str, children: Element) -> Element {
    rsx! {
        main { class: "mx-auto flex w-full max-w-xl flex-col gap-10 px-4 py-10",
            h1 { class: "text-lg font-semibold", "{title}" }
            {children}
        }
    }
}

#[component]
fn WorstCase(label: &'static str, children: Element) -> Element {
    rsx! {
        section { class: "flex flex-col items-start gap-3",
            h2 { class: "text-muted-foreground text-xs", "{label}" }
            {children}
        }
    }
}

fn next_step_of(step: usize, count: usize) -> usize {
    let next = step + 1;
    next % count
}
