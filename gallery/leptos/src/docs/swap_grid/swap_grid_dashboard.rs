//! The dashboard widgets of ndekoui's Swap Grid page, as
//! `app/docs/swap-grid/swap-grid-dashboard.tsx` draws them.

use leptos::prelude::*;

use crate::components::core::swap_grid::{SwapGrid, SwapGridItem};

struct Metric {
    id: &'static str,
    label: &'static str,
    value: &'static str,
    change: &'static str,
}

const METRICS: [Metric; 6] = [
    Metric {
        id: "revenue",
        label: "Revenue",
        value: "€48,210",
        change: "+6.2% this month",
    },
    Metric {
        id: "members",
        label: "Active members",
        value: "1,284",
        change: "+38 this week",
    },
    Metric {
        id: "tickets",
        label: "Open tickets",
        value: "27",
        change: "9 waiting on you",
    },
    Metric {
        id: "uptime",
        label: "Uptime",
        value: "99.94%",
        change: "Last 30 days",
    },
    Metric {
        id: "response",
        label: "First response",
        value: "2 h 10 min",
        change: "Median",
    },
    Metric {
        id: "renewals",
        label: "Renewals due",
        value: "12",
        change: "Before 1 December",
    },
];

fn metric_tile(metric: &Metric) -> impl IntoView + use<> {
    view! {
        <div class="flex h-full flex-col justify-between p-3">
            <span class="text-muted-foreground text-xs">{metric.label}</span>
            <span class="flex flex-col">
                <span class="text-foreground text-lg font-semibold tabular-nums">
                    {metric.value}
                </span>
                <span class="text-muted-foreground text-xs tabular-nums">{metric.change}</span>
            </span>
        </div>
    }
}

fn item_of(metric: &'static Metric) -> SwapGridItem {
    SwapGridItem {
        id: metric.id.to_string(),
        label: metric.label.to_string(),
        content: (move || metric_tile(metric)).into(),
    }
}

#[component]
pub fn SwapGridDashboard() -> impl IntoView {
    let items: Vec<SwapGridItem> = METRICS.iter().map(item_of).collect();
    view! {
        <div class="flex w-full max-w-xl flex-col gap-2">
            <SwapGrid
                aria_label="Dashboard widgets"
                items=items
                columns=3
                class="auto-rows-[104px]"
            />
            <p class="text-muted-foreground text-xs">"Illustrative figures"</p>
        </div>
    }
}
