use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::gantt::parts::chart::GanttChart;
use crate::components::gantt::parts::plan::{
    Plan, Zoom, day_text, earliest_start, plan_named, replaced,
};
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::slider::Slider;

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-4xl flex-col gap-3 rounded-2xl p-3";

const STONE: &str = "bg-card hairline-ring ring-border focus-visible:ring-ring flex w-full cursor-pointer items-center gap-2.5 rounded-xl p-2.5 text-start transition-colors duration-150 outline-none hover:bg-foreground/[0.02] focus-visible:ring-2";

const GEM: &str =
    "bg-foreground/15 size-3 shrink-0 rotate-45 rounded-[2px] transition-colors duration-200";

const FIRST_DAY: i64 = 20878;

const DAYS: i64 = 84;

const TODAY: i64 = 36;

const WHOLE: u32 = 100;

const PLANS: [Plan; 8] = [
    Plan::new("rules", "Write the rules", 0, 18)
        .color("var(--series-1)")
        .progress(100),
    Plan::new("tests", "Test with six groups", 14, 20)
        .color("var(--series-1)")
        .progress(80),
    Plan::milestone("frozen", "Rules are final", 34)
        .color("var(--series-1)")
        .after(&["rules", "tests"]),
    Plan::new("cards", "Draw 54 cards", 20, 26)
        .color("var(--series-5)")
        .progress(45),
    Plan::new("box", "Box and booklet", 34, 14)
        .color("var(--series-5)")
        .progress(5),
    Plan::milestone("files", "Files to the printer", 50)
        .color("var(--series-5)")
        .after(&["cards", "box"]),
    Plan::new("print", "Print 500 copies", 51, 24)
        .color("var(--series-2)")
        .after(&["files"]),
    Plan::milestone("launch", "Evening at the shop", 78)
        .color("var(--series-2)")
        .after(&["print"]),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pace {
    Waiting,
    Behind,
    OnTrack,
    Finished,
}

impl Pace {
    fn label(self) -> &'static str {
        match self {
            Self::Waiting => "Not started",
            Self::Behind => "Behind",
            Self::OnTrack => "On track",
            Self::Finished => "Finished",
        }
    }

    fn tone(self) -> BadgeVariant {
        match self {
            Self::Waiting => BadgeVariant::Secondary,
            Self::Behind => BadgeVariant::Warning,
            Self::OnTrack => BadgeVariant::Info,
            Self::Finished => BadgeVariant::Success,
        }
    }
}

fn expected_of(plan: Plan) -> u32 {
    let passed = (TODAY - plan.start).clamp(0, plan.length);
    let share = passed as f64 / plan.length as f64;
    (share * f64::from(WHOLE)).round() as u32
}

fn pace_of(plan: Plan) -> Pace {
    if plan.progress >= WHOLE {
        return Pace::Finished;
    }
    let expected = expected_of(plan);
    if plan.progress < expected {
        return Pace::Behind;
    }
    if plan.progress == 0 {
        return Pace::Waiting;
    }
    Pace::OnTrack
}

fn stones_of(plans: &[Plan]) -> Vec<Plan> {
    let stones = plans.iter().filter(|plan| plan.is_milestone);
    stones.copied().collect()
}

fn needed_progress_of(plans: &[Plan], stone: Plan) -> u32 {
    let needed = stone.after.iter().filter_map(|id| plan_named(plans, id));
    let progress = needed.map(|plan| plan.progress);
    progress.min().unwrap_or(WHOLE)
}

fn is_reached(plans: &[Plan], stone: Plan) -> bool {
    needed_progress_of(plans, stone) >= WHOLE
}

fn stone_text_of(plans: &[Plan], stone: Plan) -> String {
    let date = day_text(FIRST_DAY, stone.start);
    if is_reached(plans, stone) {
        return format!("Reached, planned for {date}");
    }
    let late = TODAY - stone.start;
    if late > 0 {
        return format!("Was due on {date}");
    }
    let spare = stone.start - earliest_start(plans, stone);
    let margin = count_of(spare as usize, "day", None);
    format!("{date}, {margin} of margin")
}

fn gem_style_of(plans: &[Plan], stone: Plan) -> String {
    if is_reached(plans, stone) {
        return format!("background:{}", stone.color);
    }
    String::new()
}

fn stone_ring_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "ring-primary/50";
    }
    ""
}

fn with_progress(plans: &[Plan], id: &str, progress: f64) -> Vec<Plan> {
    let Some(plan) = plan_named(plans, id) else {
        return plans.to_vec();
    };
    let progress = progress.round() as u32;
    replaced(plans, plan.progress(progress))
}

#[component]
fn ProgressPanel(
    #[prop(into)] plan: Signal<Plan>,
    #[prop(into)] on_progress: Callback<f64>,
) -> impl IntoView {
    let tone = Signal::derive(move || pace_of(plan.get()).tone());
    let value = MaybeProp::derive(move || Some(vec![f64::from(plan.get().progress)]));
    let about = move || {
        let plan = plan.get();
        let expected = expected_of(plan);
        format!("{}% done, {expected}% planned by today", plan.progress)
    };
    let change = move |next: Vec<f64>| {
        let progress = next.first().copied().unwrap_or_default();
        on_progress.run(progress);
    };
    view! {
        <div class="bg-card hairline-ring ring-border flex flex-col gap-3 rounded-xl p-3">
            <div class="flex items-center justify-between gap-2">
                <p class="truncate text-[13px] font-medium">{move || plan.get().name}</p>
                <Badge variant=tone>{move || pace_of(plan.get()).label()}</Badge>
            </div>
            <Slider value=value step=5.0 thumb_labels=vec!["Progress of the selected work".to_string()] on_value_change=change />
            <p class="text-muted-foreground text-xs tabular-nums">{about}</p>
        </div>
    }
}

#[component]
pub fn Gantt04() -> impl IntoView {
    let plans = RwSignal::new(PLANS.to_vec());
    let selected = RwSignal::new("tests");
    let shown = Signal::derive(move || {
        let found = plans.with(|plans| plan_named(plans, selected.get()));
        found.unwrap_or(PLANS[0])
    });
    let has_bar = move || !shown.get().is_milestone;
    let change = move |progress: f64| {
        let id = selected.get_untracked();
        plans.update(|plans| *plans = with_progress(plans, id, progress));
    };
    let stones = stones_of(&PLANS).into_iter().map(move |stone| {
        let is_selected = move || selected.get() == stone.id;
        view! {
            <li>
                <button
                    type="button"
                    aria-pressed=move || is_selected().to_string()
                    class=move || cn(&[STONE, stone_ring_of(is_selected())])
                    on:click=move |_: ev::MouseEvent| selected.set(stone.id)
                >
                    <span
                        aria-hidden="true"
                        style=move || plans.with(|plans| gem_style_of(plans, stone))
                        class=GEM
                    ></span>
                    <span class="min-w-0 flex-1">
                        <span class="block truncate text-[13px] font-medium">{stone.name}</span>
                        <span class="text-muted-foreground block truncate text-xs tabular-nums">
                            {move || plans.with(|plans| stone_text_of(plans, stone))}
                        </span>
                    </span>
                    <span class="text-xs tabular-nums">
                        {move || {
                            let share = plans.with(|plans| needed_progress_of(plans, stone));
                            format!("{share}%")
                        }}
                    </span>
                </button>
            </li>
        }
    });
    let hint = || {
        view! {
            <p class="text-muted-foreground p-3 text-[13px] text-pretty">
                "A milestone is reached when the work before it is finished. Select a bar to update its progress."
            </p>
        }
    };
    view! {
        <section aria-label="Board game plan" class=FRAME>
            <div class="px-1">
                <h3 class="text-sm font-medium">"Lanterns, a board game"</h3>
                <p class="text-muted-foreground text-xs tabular-nums">
                    {format!("Today is {}", day_text(FIRST_DAY, TODAY))}
                </p>
            </div>
            <GanttChart
                label="Work and milestones"
                plans=plans
                first=FIRST_DAY
                days=DAYS
                zoom=Zoom::Week
                today=TODAY
                selected=Signal::derive(move || Some(selected.get()))
                on_select=move |id: &'static str| selected.set(id)
            />
            <div class="grid items-start gap-3 md:grid-cols-2">
                <Show when=has_bar fallback=hint>
                    <ProgressPanel plan=shown on_progress=change />
                </Show>
                <ul aria-label="Milestones" class="flex flex-col gap-2">
                    {stones.collect_view()}
                </ul>
            </div>
        </section>
    }
}
