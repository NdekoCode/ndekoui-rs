use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{MinusIcon, PlusIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::glyphs::HabitGlyph;
use super::model::{Journal, fill_of, streak_text_of};

const PLATE: &str = "flex size-9 shrink-0 items-center justify-center rounded-full transition-colors duration-200 [&_svg]:size-4";

const FILL: &str = "bg-primary block h-full origin-left rounded-full transition-transform duration-300 ease-(--ease-out-strong) motion-reduce:transition-none";

fn plate_look_of(is_met: bool) -> &'static str {
    if is_met {
        return "bg-success/10 text-success-foreground";
    }
    "bg-foreground/5 text-muted-foreground"
}

#[component]
fn CheckIn(index: usize, journal: Signal<Journal>) -> Element {
    let mut journal = journal;
    let habit = journal.read().habits[index];
    let amount = journal.read().amount(index);
    let is_met = journal.read().has_met(index);
    let share = journal.read().share(index);
    let streak = journal.read().streak(index);
    rsx! {
        li { class: "flex items-center gap-3 py-2.5",
            span { "aria-hidden": "true", class: cn(&[PLATE, plate_look_of(is_met)]),
                HabitGlyph { kind: habit.kind }
            }
            div { class: "min-w-0 flex-1",
                div { class: "flex items-baseline justify-between gap-3",
                    p { class: "min-w-0 text-[13px] font-medium", "{habit.name}" }
                    p { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "{amount} of {habit.amount_text(habit.target)}" }
                }
                div { "aria-hidden": "true", class: "bg-foreground/10 mt-1.5 h-1.5 overflow-hidden rounded-full",
                    span { class: FILL, style: fill_of(share) }
                }
                p { class: "text-muted-foreground mt-1 text-xs", "{streak_text_of(streak)}" }
            }
            div { class: "flex shrink-0 gap-1",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    disabled: amount == 0,
                    aria_label: "Take {habit.amount_text(habit.step)} off {habit.name}",
                    onclick: move |_| journal.write().remove(index),
                    MinusIcon {}
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    aria_label: "Add {habit.amount_text(habit.step)} to {habit.name}",
                    "aria-keyshortcuts": "{index + 1}",
                    onclick: move |_| journal.write().add(index),
                    PlusIcon {}
                }
            }
        }
    }
}

#[component]
pub fn CheckIns(journal: Signal<Journal>) -> Element {
    let selected = journal.read().selected;
    let met = journal.read().met_count(selected);
    let total = journal.read().habits.len();
    rsx! {
        section { "aria-label": "Habits", class: "bg-card hairline-ring ring-border min-w-0 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex items-baseline justify-between gap-3",
                h2 { class: "text-sm font-medium", "Habits" }
                p { class: "text-muted-foreground text-xs tabular-nums", "{met} of {total} reached" }
            }
            ul { class: "mt-1",
                for index in 0..total {
                    CheckIn { key: "{index}", index, journal }
                }
            }
        }
    }
}
