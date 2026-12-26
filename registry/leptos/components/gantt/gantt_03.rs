use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, TriangleAlertIcon, UndoIcon};

use crate::components::gantt::parts::chart::GanttChart;
use crate::components::gantt::parts::plan::{Plan, Zoom, plan_named, replaced, span_text};
use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-4xl flex-col gap-3 rounded-2xl p-3";

const FIRST_DAY: i64 = 21067;

const DAYS: i64 = 28;

const TEAM: [(&str, &str); 3] = [
    ("Nils Weber", "var(--series-1)"),
    ("Pia Lund", "var(--series-2)"),
    ("Jules Okafor", "var(--series-4)"),
];

const PLANS: [Plan; 6] = [
    Plan::new("ground", "Level the ground", 0, 4)
        .by("Nils Weber")
        .color("var(--series-1)"),
    Plan::new("frame", "Raise the frame", 3, 6)
        .by("Nils Weber")
        .color("var(--series-1)"),
    Plan::new("glass", "Fit the glass", 9, 5)
        .by("Pia Lund")
        .color("var(--series-2)"),
    Plan::new("water", "Lay the water pipe", 7, 4)
        .by("Jules Okafor")
        .color("var(--series-4)"),
    Plan::new("beds", "Build six beds", 14, 6)
        .by("Pia Lund")
        .color("var(--series-2)"),
    Plan::new("soil", "Bring in the soil", 20, 4)
        .by("Jules Okafor")
        .color("var(--series-4)"),
];

fn shared_days_of(plans: &[Plan], who: &str) -> usize {
    let own: Vec<&Plan> = plans.iter().filter(|plan| plan.who == who).collect();
    let is_shared = |day: &i64| {
        let busy = own
            .iter()
            .filter(|plan| (plan.start..plan.end()).contains(day));
        busy.count() > 1
    };
    (0..DAYS).filter(is_shared).count()
}

fn load_text_of(shared: usize) -> String {
    match shared {
        0 => "No clash".to_string(),
        _ => format!("Booked twice on {}", count_of(shared, "day", None)),
    }
}

fn load_tone_of(shared: usize) -> &'static str {
    if shared > 0 {
        return "text-warning-foreground flex items-center gap-1 text-xs tabular-nums";
    }
    "text-muted-foreground flex items-center gap-1 text-xs tabular-nums"
}

fn news_of(plans: &[Plan], id: Option<&str>) -> String {
    let plan = id.and_then(|id| plan_named(plans, id));
    let Some(plan) = plan else {
        return "Drag a bar to move it, or its right edge to change its length.".to_string();
    };
    let span = span_text(FIRST_DAY, plan);
    let length = count_of(plan.length as usize, "day", None);
    format!("{}: {span}, {length}", plan.name)
}

#[component]
fn Mate(
    who: &'static str,
    color: &'static str,
    #[prop(into)] shared: Signal<usize>,
) -> impl IntoView {
    let has_clash = move || shared.get() > 0;
    view! {
        <li class="bg-card hairline-ring ring-border flex min-w-0 items-center gap-2.5 rounded-xl p-2.5">
            <Avatar seed=who class="size-7 shrink-0" />
            <div class="min-w-0">
                <p class="flex items-center gap-1.5 text-[13px] font-medium">
                    <span class="truncate">{who}</span>
                    <span
                        aria-hidden="true"
                        style=format!("background:{color}")
                        class="size-2 shrink-0 rounded-full"
                    ></span>
                </p>
                <p class=move || load_tone_of(shared.get())>
                    <Show
                        when=has_clash
                        fallback=|| view! { <CheckIcon class="size-3 shrink-0" /> }
                    >
                        <TriangleAlertIcon class="size-3 shrink-0" />
                    </Show>
                    {move || load_text_of(shared.get())}
                </p>
            </div>
        </li>
    }
}

#[component]
pub fn Gantt03() -> impl IntoView {
    let plans = RwSignal::new(PLANS.to_vec());
    let past = RwSignal::new(Vec::<Vec<Plan>>::new());
    let touched = RwSignal::new(None::<&'static str>);
    let grab = move |_: ()| {
        let current = plans.get_untracked();
        let is_new = past.with_untracked(|past| past.last() != Some(&current));
        if is_new {
            past.update(|past| past.push(current));
        }
    };
    let change = move |changed: Plan| {
        plans.update(|plans| *plans = replaced(plans, changed));
        touched.set(Some(changed.id));
    };
    let undo = move |_: ev::MouseEvent| {
        let current = plans.get_untracked();
        let mut saved = past.get_untracked();
        let mut before = saved.pop();
        if before.as_ref() == Some(&current) {
            before = saved.pop();
        }
        past.set(saved);
        if let Some(before) = before {
            plans.set(before);
        }
    };
    let is_untouched = Signal::derive(move || {
        let current = plans.get();
        past.with(|past| past.iter().all(|saved| *saved == current))
    });
    let news = move || plans.with(|plans| news_of(plans, touched.get()));
    let team = TEAM.into_iter().map(move |(who, color)| {
        let shared = Signal::derive(move || plans.with(|plans| shared_days_of(plans, who)));
        view! { <Mate who=who color=color shared=shared /> }
    });
    view! {
        <section aria-label="Greenhouse plan" class=FRAME>
            <div class="flex items-center justify-between gap-3 px-1">
                <div class="min-w-0">
                    <h3 class="text-sm font-medium">"Greenhouse, four weeks"</h3>
                    <p
                        aria-live="polite"
                        class="text-muted-foreground text-xs text-pretty tabular-nums"
                    >
                        {news}
                    </p>
                </div>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    disabled=is_untouched
                    focusable_when_disabled=true
                    on_click=undo
                >
                    <UndoIcon />
                    "Undo"
                </Button>
            </div>
            <GanttChart
                label="Greenhouse jobs"
                plans=plans
                first=FIRST_DAY
                days=DAYS
                zoom=Zoom::Day
                selected=touched
                on_select=move |id: &'static str| touched.set(Some(id))
                on_grab=grab
                on_change=change
            />
            <ul aria-label="Team" class="grid gap-2 sm:grid-cols-3">
                {team.collect_view()}
            </ul>
        </section>
    }
}
