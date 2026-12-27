use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{MinusIcon, PlusIcon};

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
fn CheckIn(index: usize, journal: RwSignal<Journal>) -> impl IntoView {
    let habit = journal.with_untracked(|journal| journal.habits[index]);
    let target_text = move || {
        let target = journal.with(|journal| journal.habits[index].target);
        habit.amount_text(target)
    };
    let amount = Memo::new(move |_| journal.with(|journal| journal.amount(index)));
    let is_met = Memo::new(move |_| journal.with(|journal| journal.has_met(index)));
    let share = move || journal.with(|journal| journal.share(index));
    let streak = move || journal.with(|journal| journal.streak(index));
    let is_zero = Signal::derive(move || amount.get() == 0);
    let step_text = habit.amount_text(habit.step);
    let remove_label = format!("Take {step_text} off {}", habit.name);
    let add_label = format!("Add {step_text} to {}", habit.name);
    let shortcut = (index + 1).to_string();
    view! {
        <li class="flex items-center gap-3 py-2.5">
            <span aria-hidden="true" class=move || cn(&[PLATE, plate_look_of(is_met.get())])>
                <HabitGlyph kind=habit.kind />
            </span>
            <div class="min-w-0 flex-1">
                <div class="flex items-baseline justify-between gap-3">
                    <p class="min-w-0 text-[13px] font-medium">{habit.name}</p>
                    <p class="text-muted-foreground shrink-0 text-xs tabular-nums">
                        {move || amount.get()} " of " {target_text}
                    </p>
                </div>
                <div
                    aria-hidden="true"
                    class="bg-foreground/10 mt-1.5 h-1.5 overflow-hidden rounded-full"
                >
                    <span class=FILL style=move || fill_of(share())></span>
                </div>
                <p class="text-muted-foreground mt-1 text-xs">
                    {move || streak_text_of(streak())}
                </p>
            </div>
            <div class="flex shrink-0 gap-1">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    disabled=is_zero
                    attr:aria-label=remove_label
                    on_click=move |_| journal.update(|journal| journal.remove(index))
                >
                    <MinusIcon />
                </Button>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Icon
                    attr:aria-label=add_label
                    attr:aria-keyshortcuts=shortcut
                    on_click=move |_| journal.update(|journal| journal.add(index))
                >
                    <PlusIcon />
                </Button>
            </div>
        </li>
    }
}

#[component]
pub fn CheckIns(journal: RwSignal<Journal>) -> impl IntoView {
    let met = move || journal.with(|journal| journal.met_count(journal.selected));
    let total = journal.with_untracked(|journal| journal.habits.len());
    let rows = (0..total)
        .map(|index| view! { <CheckIn index=index journal=journal /> })
        .collect_view();
    view! {
        <section
            aria-label="Habits"
            class="bg-card hairline-ring ring-border min-w-0 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <div class="flex items-baseline justify-between gap-3">
                <h2 class="text-sm font-medium">"Habits"</h2>
                <p class="text-muted-foreground text-xs tabular-nums">
                    {met} " of " {total} " reached"
                </p>
            </div>
            <ul class="mt-1">{rows}</ul>
        </section>
    }
}
