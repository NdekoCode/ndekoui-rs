//! The wash demo, as `app/kit/_demos/wash-demo.tsx` draws it in ndekoui.

use dioxus::prelude::*;

use crate::components::ui::switch::Switch;
use crate::components::ui::wash::{Wash, WashShape};

/// The words after the agent's name.
fn run_word_of(is_running: bool) -> &'static str {
    if is_running {
        return "is running";
    }
    "is idle"
}

/// The featured card of a pricing table, then a bar whose wash follows a
/// switch.
#[component]
pub fn WashDemo() -> Element {
    let mut is_running = use_signal(|| true);
    let running = is_running();
    let run_word = run_word_of(running);

    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-3",
            div { class: "bg-card hairline-ring ring-border relative isolate rounded-xl p-4",
                Wash {}
                p { class: "text-sm font-medium", "Team plan" }
                p { class: "text-muted-foreground text-[13px]",
                    "The one featured card of a pricing table"
                }
                p { class: "mt-6 text-2xl font-semibold tabular-nums", "29 EUR" }
            }
            div { class: "bg-card hairline-ring ring-border relative isolate flex h-10 items-center gap-2 rounded-lg px-3 text-[13px]",
                Wash {
                    shape: WashShape::Bar,
                    color: "var(--info)",
                    is_shown: running,
                }
                span { class: "min-w-0 flex-1 truncate", "Researcher {run_word}" }
                Switch {
                    checked: running,
                    on_checked_change: move |checked: bool| is_running.set(checked),
                    "aria-label": "Researcher is running",
                }
            }
        }
    }
}

/// The demo, as the catalogue draws it.
pub fn render() -> Element {
    rsx! {
        WashDemo {}
    }
}
