use leptos::prelude::*;
use ndekoui_leptos::progress::number_text;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::chat_motion::Swap;

use super::chart_card::ChartCard;
use super::data::{ORIGINS, Origin, SectionId};
use super::format::{COUNT_FORMAT, percent_of};
use super::period_data::PeriodData;

/// A segment is the whole bar clipped to its share, so every segment glides to its new place
/// together and keeps its round ends.
fn inset_of(start: f64, end: f64) -> String {
    let left_share = start * 100.0;
    let right_share = (1.0 - end) * 100.0;
    let left = number_text(left_share);
    let right = number_text(right_share);
    format!("inset(0 calc({right}% + 1px) 0 calc({left}% + 1px) round 6px)")
}

/// Where the segment of the origin at `index` starts and ends along the bar.
fn span_of(leads: &[f64], total: f64, index: usize) -> (f64, f64) {
    let mut used = 0.0;
    let mut start = 0.0;
    for (position, count) in leads.iter().enumerate() {
        let share = count / total;
        start = used;
        used += share;
        if position == index {
            break;
        }
    }
    (start, used)
}

fn segment_view(
    data: Signal<&'static PeriodData>,
    index: usize,
    origin: &'static Origin,
) -> impl IntoView {
    let color = series_color_of(origin.series);
    let style = move || {
        let current = data.get();
        let (start, end) = span_of(&current.leads, current.total_leads, index);
        let clip = inset_of(start, end);
        format!("background-color:{color};clip-path:{clip}")
    };
    view! {
        <span
            class="absolute inset-0 transition-[clip-path] duration-500 ease-(--ease-out-strong)"
            style=style
        ></span>
    }
}

fn origin_row(
    data: Signal<&'static PeriodData>,
    index: usize,
    origin: &'static Origin,
) -> impl IntoView {
    let color = series_color_of(origin.series);
    let dot_style = format!("background-color:{color}");
    let count = Signal::derive(move || data.get().leads[index]);
    let percent = Signal::derive(move || {
        let current = data.get();
        let share = current.leads[index] / current.total_leads;
        percent_of(share)
    });
    view! {
        <li class="flex items-center gap-2 text-[13px]">
            <span aria-hidden="true" class="size-2 shrink-0 rounded-full" style=dot_style></span>
            <span class="text-muted-foreground min-w-0 flex-1 truncate">{origin.name}</span>
            <MotionNumber value=count format=COUNT_FORMAT class="font-medium" />
            <MotionNumber
                value=percent
                format=COUNT_FORMAT
                suffix="%"
                class="text-muted-foreground w-10 justify-end text-xs"
            />
        </li>
    }
}

/// How many leads the period brought, and which origin each came from, as one split bar.
#[component]
pub fn LeadSplit(#[prop(into)] data: Signal<&'static PeriodData>) -> impl IntoView {
    let total = Signal::derive(move || data.get().total_leads);
    let change = Signal::derive(move || data.get().leads_change.clone());
    let segments = move || {
        let origins = ORIGINS.iter().enumerate();
        let views = origins.map(|(index, origin)| segment_view(data, index, origin));
        views.collect_view()
    };
    let rows = move || {
        let origins = ORIGINS.iter().enumerate();
        let views = origins.map(|(index, origin)| origin_row(data, index, origin));
        views.collect_view()
    };
    let description = move || {
        view! { <p class="text-muted-foreground text-xs">"Where each lead came from"</p> }
    };
    view! {
        <ChartCard title="Leads by origin" section=SectionId::Leads description=description>
            <div class="flex flex-col gap-1">
                <p class="flex items-baseline gap-1.5">
                    <MotionNumber
                        value=total
                        format=COUNT_FORMAT
                        class="text-2xl leading-8 font-semibold"
                    />
                    <span class="text-muted-foreground text-[13px]">"leads"</span>
                </p>
                <Swap swap_key=change class="text-muted-foreground text-xs">
                    {change.get_untracked()}
                </Swap>
            </div>
            <div aria-hidden="true" class="bg-foreground/[0.06] relative h-3 rounded-full">
                {segments}
            </div>
            <ul aria-label="Leads by origin" class="grid gap-x-6 gap-y-2 @md/card:grid-cols-2">
                {rows}
            </ul>
        </ChartCard>
    }
}
