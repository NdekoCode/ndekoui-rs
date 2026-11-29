//! Pages that show the motion items with worst-case data, at
//! `/view/worst-case/<item>`: labels too long for their box, nothing to
//! show, many entries, and drag under hard gestures. They are built only
//! with the `worst-case` feature, to be compared with the same pages drawn
//! by ndekoui's components and motion. The demos' pages, made by
//! `tools/worst-case/gen.mjs`, sit beside them.

mod animated_size_cases;
mod drag_cases;
/// The pages `tools/worst-case/gen.mjs` makes from ndekoui demos: run it
/// before a build with the `worst-case-generated` feature.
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

/// Where the worst-case pages live.
const WORST_CASE_PREFIX: &str = "/view/worst-case/";

/// The worst-case page that `path` names, if there is one.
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

/// The page gen.mjs made for `name`, if it was built in.
#[cfg(feature = "worst-case-generated")]
fn generated_page_at(name: &str) -> Option<Element> {
    generated::page_at(name)
}

/// No generated page without the `worst-case-generated` feature.
#[cfg(not(feature = "worst-case-generated"))]
fn generated_page_at(_name: &str) -> Option<Element> {
    None
}

/// The frame of a worst-case page: its title, then its cases.
#[component]
fn WorstCasePage(title: &'static str, children: Element) -> Element {
    rsx! {
        main { class: "mx-auto flex w-full max-w-xl flex-col gap-10 px-4 py-10",
            h1 { class: "text-lg font-semibold", "{title}" }
            {children}
        }
    }
}

/// One case, under the line that says what it shows.
#[component]
fn WorstCase(label: &'static str, children: Element) -> Element {
    rsx! {
        section { class: "flex flex-col items-start gap-3",
            h2 { class: "text-muted-foreground text-xs", "{label}" }
            {children}
        }
    }
}

/// The step after `step` in a list of `count` steps, back to the first
/// after the last.
fn next_step_of(step: usize, count: usize) -> usize {
    let next = step + 1;
    next % count
}
