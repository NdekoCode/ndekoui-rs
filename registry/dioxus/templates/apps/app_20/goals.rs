use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{MinusIcon, PlusIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::glyphs::HabitGlyph;
use super::model::{Journal, WEEK};

fn mark_look_of(is_met: bool) -> &'static str {
    if is_met {
        return "bg-primary";
    }
    "bg-foreground/10"
}

fn weekly_segments() -> Vec<Segment> {
    let counts = 3..=WEEK;
    let labels = counts.map(|count| count.to_string());
    labels
        .map(|label| Segment::new(label.clone(), label))
        .collect()
}

fn reached_text_of(count: usize, weekly: usize) -> String {
    if count >= weekly {
        return format!("Reached, {count} days out of 7");
    }
    let left = weekly - count;
    if left == 1 {
        return "1 day to go".to_string();
    }
    format!("{left} days to go")
}

#[component]
fn GoalRow(index: usize, journal: Signal<Journal>) -> Element {
    let mut journal = journal;
    let habit = journal.read().habits[index];
    let count = journal.read().week_count(index);
    let marks = journal.read().week_marks(index);
    rsx! {
        li { class: "bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex items-center gap-2.5",
                span { "aria-hidden": "true", class: "text-muted-foreground [&_svg]:size-4",
                    HabitGlyph { kind: habit.kind }
                }
                h2 { class: "min-w-0 flex-1 truncate text-sm font-medium", "{habit.name}" }
                p { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "{reached_text_of(count, habit.weekly)}" }
            }
            div { "aria-hidden": "true", class: "flex gap-1",
                for (place , is_met) in marks.into_iter().enumerate() {
                    span { key: "{place}", class: cn(&["h-2 flex-1 rounded-full transition-colors duration-200", mark_look_of(is_met)]) }
                }
            }
            div { class: "flex flex-wrap items-center justify-between gap-x-6 gap-y-3",
                div { class: "flex items-center gap-2",
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::IconSm,
                        disabled: habit.target == habit.step,
                        aria_label: "Lower the daily goal of {habit.name}",
                        onclick: move |_| journal.write().change_target(index, false),
                        MinusIcon {}
                    }
                    span { class: "min-w-24 text-center text-[13px] tabular-nums", "{habit.amount_text(habit.target)}" }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::IconSm,
                        disabled: habit.is_highest(),
                        aria_label: "Raise the daily goal of {habit.name}",
                        onclick: move |_| journal.write().change_target(index, true),
                        PlusIcon {}
                    }
                }
                div { class: "flex items-center gap-2.5",
                    span { class: "text-muted-foreground text-xs", "Days a week" }
                    Segments {
                        label: "Days a week for {habit.name}",
                        value: habit.weekly.to_string(),
                        segments: weekly_segments(),
                        on_value_change: move |label: String| journal.write().change_weekly(index, &label),
                    }
                }
            }
        }
    }
}

#[component]
pub fn Goals(journal: Signal<Journal>) -> Element {
    let total = journal.read().habits.len();
    rsx! {
        ul { "aria-label": "Goals", class: "grid gap-3 @4xl:grid-cols-2",
            for index in 0..total {
                GoalRow { key: "{index}", index, journal }
            }
        }
    }
}
