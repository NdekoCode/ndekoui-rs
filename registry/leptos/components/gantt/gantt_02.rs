use leptos::ev;
use leptos::prelude::*;

use crate::components::gantt::parts::chart::GanttChart;
use crate::components::gantt::parts::plan::{
    Plan, Zoom, day_text, is_too_early, plan_named, pushed, replaced,
};
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::switch::Switch;

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-4xl flex-col gap-3 rounded-2xl p-3";

const FIRST_DAY: i64 = 20913;

const DAYS: i64 = 42;

const PLANS: [Plan; 7] = [
    Plan::new("script", "Finish the script", 0, 6).color("var(--series-3)"),
    Plan::new("places", "Find the places", 6, 5)
        .color("var(--series-3)")
        .after(&["script"]),
    Plan::new("cast", "Choose the cast", 6, 8)
        .color("var(--series-3)")
        .after(&["script"]),
    Plan::new("shoot", "Shoot, five days", 14, 5)
        .color("var(--series-1)")
        .after(&["places", "cast"]),
    Plan::new("cut", "First cut", 20, 8)
        .color("var(--series-2)")
        .after(&["shoot"]),
    Plan::new("music", "Record the music", 21, 5)
        .color("var(--series-5)")
        .after(&["shoot"]),
    Plan::new("mix", "Mix and colours", 28, 6)
        .color("var(--series-2)")
        .after(&["cut", "music"]),
];

fn early_count_of(plans: &[Plan]) -> usize {
    let early = plans.iter().filter(|plan| is_too_early(plans, **plan));
    early.count()
}

fn last_day_of(plans: &[Plan]) -> i64 {
    let ends = plans.iter().map(|plan| plan.end());
    let end = ends.max().unwrap_or(1);
    end - 1
}

fn applied(plans: &[Plan], changed: Plan, pushes: bool) -> Vec<Plan> {
    let next = replaced(plans, changed);
    if pushes {
        return pushed(&next);
    }
    next
}

fn shifted(plans: &[Plan], id: &str, by: i64, pushes: bool) -> Vec<Plan> {
    let Some(plan) = plan_named(plans, id) else {
        return plans.to_vec();
    };
    applied(plans, plan.moved(by, DAYS), pushes)
}

fn order_text_of(early: usize) -> String {
    match early {
        0 => "Every step waits for the ones before it.".to_string(),
        1 => "1 step starts before the one it needs is finished.".to_string(),
        _ => format!("{early} steps start before the ones they need are finished."),
    }
}

fn order_tone_of(early: usize) -> &'static str {
    if early > 0 {
        return "text-destructive-ink text-xs text-pretty";
    }
    "text-muted-foreground text-xs text-pretty"
}

fn selected_text_of(plans: &[Plan], id: &str) -> String {
    let Some(plan) = plan_named(plans, id) else {
        return String::new();
    };
    let length = count_of(plan.length as usize, "day", None);
    let start = day_text(FIRST_DAY, plan.start);
    format!("{}: {length} from {start}", plan.name)
}

#[component]
pub fn Gantt02() -> impl IntoView {
    let plans = RwSignal::new(PLANS.to_vec());
    let pushes = RwSignal::new(true);
    let selected = RwSignal::new("cast");
    let change = move |changed: Plan| {
        let pushes = pushes.get_untracked();
        plans.update(|plans| *plans = applied(plans, changed, pushes));
    };
    let shift = move |by: i64| {
        let id = selected.get_untracked();
        let pushes = pushes.get_untracked();
        plans.update(|plans| *plans = shifted(plans, id, by, pushes));
    };
    let early = Memo::new(move |_| plans.with(|plans| early_count_of(plans)));
    let last_day = move || {
        let last_day = plans.with(|plans| last_day_of(plans));
        format!("Ready on {}", day_text(FIRST_DAY, last_day))
    };
    let selected_text = move || plans.with(|plans| selected_text_of(plans, selected.get()));
    let has_early = move || early.get() > 0;
    view! {
        <section aria-label="Film schedule" class=FRAME>
            <div class="flex flex-wrap items-center justify-between gap-3 px-1">
                <div>
                    <h3 class="text-sm font-medium">"Short film, The Salt Road"</h3>
                    <p
                        aria-live="polite"
                        class="text-muted-foreground text-xs tabular-nums"
                    >
                        {last_day}
                    </p>
                </div>
                <label class="flex items-center gap-2 text-[13px]">
                    <Switch
                        checked=pushes
                        on_checked_change=move |next: bool| pushes.set(next)
                    />
                    "Push the steps that follow"
                </label>
            </div>
            <GanttChart
                label="Steps of the film"
                plans=plans
                first=FIRST_DAY
                days=DAYS
                zoom=Zoom::Week
                selected=Signal::derive(move || Some(selected.get()))
                on_select=move |id: &'static str| selected.set(id)
                on_change=change
            />
            <div class="flex flex-wrap items-center gap-2 px-1">
                <p class="min-w-0 flex-1 basis-48 truncate text-[13px] tabular-nums">
                    {selected_text}
                </p>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=move |_: ev::MouseEvent| shift(-1)
                >
                    "One day earlier"
                </Button>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=move |_: ev::MouseEvent| shift(1)
                >
                    "One day later"
                </Button>
            </div>
            <div
                aria-live="polite"
                class="flex min-h-8 items-center justify-between gap-3 px-1"
            >
                <p class=move || order_tone_of(early.get())>
                    {move || order_text_of(early.get())}
                </p>
                <Show when=has_early>
                    <Button
                        size=ButtonSize::Sm
                        on_click=move |_: ev::MouseEvent| {
                            plans.update(|plans| *plans = pushed(plans));
                        }
                    >
                        "Put in order"
                    </Button>
                </Show>
            </div>
        </section>
    }
}
