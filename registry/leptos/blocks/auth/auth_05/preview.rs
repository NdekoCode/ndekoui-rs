use leptos::prelude::*;
use ndekoui_leptos::icons::{BriefcaseIcon, CalendarIcon, GaugeIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::wash::{Wash, WashShape};

use super::data::{DayLoad, FIGURES, Figure, JOBS, Job, PRODUCT_NAME, SHIFTS, Shift, VIEWS, WEEK};

const ASIDE: &str = "bg-foreground/[0.03] relative isolate hidden min-h-[44rem] overflow-hidden rounded-2xl lg:flex lg:flex-col lg:justify-between";

const STAGE: &str =
    "pointer-events-none absolute top-40 left-14 w-[50rem] select-none [perspective:1800px]";

const WINDOW: &str = "bg-card hairline-ring ring-border flex h-[33rem] origin-top-left overflow-hidden rounded-xl shadow-xl shadow-black/8 [transform:rotateX(14deg)_rotateY(-16deg)_rotateZ(5deg)]";

const PANEL: &str = "flex flex-col gap-4 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-2 starting:opacity-0 motion-reduce:starting:translate-y-0";

const TILE: &str = "bg-foreground/[0.035] rounded-lg p-3.5";

fn nav_class_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/[0.06] text-foreground flex items-center gap-2.5 rounded-md px-2.5 py-2 text-[13px] font-medium transition-colors duration-150";
    }
    "text-muted-foreground flex items-center gap-2.5 rounded-md px-2.5 py-2 text-[13px] transition-colors duration-150"
}

fn badge_of(status: &str) -> BadgeVariant {
    match status {
        "On site" => BadgeVariant::Info,
        "Done" => BadgeVariant::Success,
        _ => BadgeVariant::Secondary,
    }
}

fn nav_icon_of(view: &str) -> AnyView {
    match view {
        "Overview" => view! { <GaugeIcon class="size-4" /> }.into_any(),
        "Schedule" => view! { <CalendarIcon class="size-4" /> }.into_any(),
        _ => view! { <BriefcaseIcon class="size-4" /> }.into_any(),
    }
}

fn segments_of() -> Vec<Segment> {
    let segments = VIEWS.iter().map(|view| Segment::new(*view, *view));
    segments.collect()
}

fn figure_view(figure: Figure) -> impl IntoView {
    view! {
        <div class=TILE>
            <p class="text-muted-foreground text-xs">{figure.label}</p>
            <p class="mt-1 text-xl font-semibold tabular-nums">{figure.value}</p>
        </div>
    }
}

fn load_view(load: DayLoad) -> impl IntoView {
    let height = format!("height:{}%", load.share);
    view! {
        <div class="flex h-full flex-1 flex-col justify-end gap-2">
            <span class="bg-primary/70 rounded-sm" style=height></span>
            <span class="text-muted-foreground text-center text-xs">{load.day}</span>
        </div>
    }
}

fn shift_view(shift: Shift) -> impl IntoView {
    let place = format!("left:{}%;width:{}%", shift.start, shift.length);
    view! {
        <div class="flex items-center gap-4">
            <span class="text-muted-foreground w-24 shrink-0 text-xs">{shift.crew}</span>
            <div class="bg-foreground/[0.035] relative h-12 flex-1 rounded-lg">
                <span
                    class="bg-primary/15 text-primary-ink absolute inset-y-1.5 flex items-center truncate rounded-md px-2.5 text-xs font-medium"
                    style=place
                >
                    {shift.job}
                </span>
            </div>
        </div>
    }
}

fn job_view(job: Job) -> impl IntoView {
    view! {
        <div class="bg-foreground/[0.035] flex items-center gap-3 rounded-lg p-3">
            <Avatar seed=job.owner />
            <div class="min-w-0 flex-1">
                <p class="truncate text-[13px] font-medium">{job.title}</p>
                <p class="text-muted-foreground text-xs">{job.owner}</p>
            </div>
            <Badge variant=badge_of(job.status)>{job.status}</Badge>
        </div>
    }
}

#[component]
fn OverviewPanel() -> impl IntoView {
    view! {
        <div class=PANEL>
            <div class="grid grid-cols-3 gap-3">
                {FIGURES.map(figure_view).collect_view()}
            </div>
            <div class=TILE>
                <p class="text-[13px] font-medium">"Crew hours booked"</p>
                <div class="mt-4 flex h-44 items-end gap-3">
                    {WEEK.map(load_view).collect_view()}
                </div>
            </div>
        </div>
    }
}

#[component]
fn SchedulePanel() -> impl IntoView {
    view! { <div class=PANEL>{SHIFTS.map(shift_view).collect_view()}</div> }
}

#[component]
fn JobsPanel() -> impl IntoView {
    view! { <div class=PANEL>{JOBS.map(job_view).collect_view()}</div> }
}

fn panel_of(view: &str) -> AnyView {
    match view {
        "Overview" => view! { <OverviewPanel /> }.into_any(),
        "Schedule" => view! { <SchedulePanel /> }.into_any(),
        _ => view! { <JobsPanel /> }.into_any(),
    }
}

fn nav_item(item: &'static str, view: RwSignal<String>) -> impl IntoView {
    let is_active = move || view.with(|current| current == item);
    view! {
        <span class=move || nav_class_of(is_active())>
            {nav_icon_of(item)}
            {item}
        </span>
    }
}

#[component]
pub fn ProductPreview() -> impl IntoView {
    let view = RwSignal::new(VIEWS[0].to_string());
    let label = format!("A look at {PRODUCT_NAME}");
    let nav_items = VIEWS.map(|item| nav_item(item, view));
    view! {
        <aside class=ASIDE aria-label=label>
            <Wash shape=WashShape::Cover />
            <div class="max-w-md p-10">
                <p class="text-xl font-semibold text-balance">
                    "Every crew, job and quote of the week on one board"
                </p>
            </div>
            <div aria-hidden="true" class=STAGE>
                <div class=WINDOW>
                    <div class="bg-sidebar flex w-44 shrink-0 flex-col gap-1 p-3">
                        <p class="px-2.5 pt-1 pb-3 text-[13px] font-semibold">{PRODUCT_NAME}</p>
                        {nav_items.collect_view()}
                    </div>
                    <div class="flex min-w-0 flex-1 flex-col gap-5 p-6">
                        <p class="text-sm font-semibold">{move || view.get()}</p>
                        {move || view.with(|current| panel_of(current))}
                    </div>
                </div>
            </div>
            <div class="from-background/90 relative flex items-center justify-between gap-4 bg-linear-to-t to-transparent p-6">
                <Segments
                    value=view
                    segments=segments_of()
                    on_value_change=move |next: String| view.set(next)
                    label="Part of the app shown"
                    class="bg-card"
                />
                <p class="text-muted-foreground text-xs">"Illustrative figures"</p>
            </div>
        </aside>
    }
}
