use dioxus::prelude::*;
use ndekoui_dioxus::icons::CheckIcon;

use crate::components::ui::chat_motion::Swap;

use super::data::{Step, Way, stage_index_of, stages_of};

const DOT_IDLE: &str = "bg-foreground/[0.04] text-muted-foreground flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-medium tabular-nums transition-colors duration-200";

const DOT_CURRENT: &str = "bg-primary text-primary-foreground flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-medium tabular-nums transition-colors duration-200";

const DOT_PAST: &str = "bg-success/10 text-success-foreground flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-medium tabular-nums transition-colors duration-200";

fn dot_class_of(index: usize, current: usize) -> &'static str {
    if index < current {
        return DOT_PAST;
    }
    if index == current {
        return DOT_CURRENT;
    }
    DOT_IDLE
}

fn label_class_of(index: usize, current: usize) -> &'static str {
    if index == current {
        return "text-foreground text-[13px] font-medium transition-colors duration-200";
    }
    "text-muted-foreground text-[13px] transition-colors duration-200"
}

fn current_mark_of(index: usize, current: usize) -> Option<&'static str> {
    (index == current).then_some("step")
}

fn short_line_of(current: usize, stages: &[&'static str]) -> String {
    let count = stages.len();
    let Some(label) = stages.get(current) else {
        return "All done".to_string();
    };
    let position = current + 1;
    format!("Step {position} of {count}, {label}")
}

#[component]
pub fn StageRail(step: Step, way: Way) -> Element {
    let stages = stages_of(way);
    let current = stage_index_of(step, way);
    rsx! {
        p { class: "text-muted-foreground text-xs tabular-nums lg:hidden", {short_line_of(current, stages)} }
        ol { aria_label: "Setup progress", class: "hidden flex-col gap-5 lg:flex",
            for (index , label) in stages.iter().copied().enumerate() {
                li {
                    key: "{label}",
                    aria_current: current_mark_of(index, current),
                    class: "flex items-center gap-3",
                    span { "aria-hidden": "true", class: dot_class_of(index, current),
                        Swap { swap_key: (index < current).to_string(),
                            if index < current {
                                CheckIcon { class: "size-3.5" }
                            } else {
                                "{index + 1}"
                            }
                        }
                    }
                    span { class: label_class_of(index, current), "{label}" }
                }
            }
        }
    }
}
