use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{MinusIcon, PlusIcon};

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
fn GoalRow(index: usize, journal: RwSignal<Journal>) -> impl IntoView {
    let habit = Memo::new(move |_| journal.with(|journal| journal.habits[index]));
    let first = habit.get_untracked();
    let count = Memo::new(move |_| journal.with(|journal| journal.week_count(index)));
    let marks = Memo::new(move |_| journal.with(|journal| journal.week_marks(index)));
    let is_lowest = Signal::derive(move || {
        let habit = habit.get();
        habit.target == habit.step
    });
    let is_highest = Signal::derive(move || habit.get().is_highest());
    let weekly = Signal::derive(move || habit.get().weekly.to_string());
    let lower_label = format!("Lower the daily goal of {}", first.name);
    let raise_label = format!("Raise the daily goal of {}", first.name);
    let weekly_label = format!("Days a week for {}", first.name);
    let days = (0..WEEK)
        .map(|place| {
            let is_met = move || marks.with(|marks| marks.get(place).copied());
            let look = move || {
                cn(&[
                    "h-2 flex-1 rounded-full transition-colors duration-200",
                    mark_look_of(is_met().unwrap_or_default()),
                ])
            };
            view! { <span class=look></span> }
        })
        .collect_view();
    view! {
        <li class="bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <div class="flex items-center gap-2.5">
                <span aria-hidden="true" class="text-muted-foreground [&_svg]:size-4">
                    <HabitGlyph kind=first.kind />
                </span>
                <h2 class="min-w-0 flex-1 truncate text-sm font-medium">{first.name}</h2>
                <p class="text-muted-foreground shrink-0 text-xs tabular-nums">
                    {move || reached_text_of(count.get(), habit.get().weekly)}
                </p>
            </div>
            <div aria-hidden="true" class="flex gap-1">
                {days}
            </div>
            <div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
                <div class="flex items-center gap-2">
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::IconSm
                        disabled=is_lowest
                        attr:aria-label=lower_label
                        on_click=move |_| {
                            journal.update(|journal| journal.change_target(index, false));
                        }
                    >
                        <MinusIcon />
                    </Button>
                    <span class="min-w-24 text-center text-[13px] tabular-nums">
                        {move || first.amount_text(habit.get().target)}
                    </span>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::IconSm
                        disabled=is_highest
                        attr:aria-label=raise_label
                        on_click=move |_| {
                            journal.update(|journal| journal.change_target(index, true));
                        }
                    >
                        <PlusIcon />
                    </Button>
                </div>
                <div class="flex items-center gap-2.5">
                    <span class="text-muted-foreground text-xs">"Days a week"</span>
                    <Segments
                        label=weekly_label
                        value=weekly
                        segments=weekly_segments()
                        on_value_change=move |label: String| {
                            journal.update(|journal| journal.change_weekly(index, &label));
                        }
                    />
                </div>
            </div>
        </li>
    }
}

#[component]
pub fn Goals(journal: RwSignal<Journal>) -> impl IntoView {
    let total = journal.with_untracked(|journal| journal.habits.len());
    let rows = (0..total)
        .map(|index| view! { <GoalRow index=index journal=journal /> })
        .collect_view();
    view! {
        <ul aria-label="Goals" class="grid gap-3 @4xl:grid-cols-2">
            {rows}
        </ul>
    }
}
