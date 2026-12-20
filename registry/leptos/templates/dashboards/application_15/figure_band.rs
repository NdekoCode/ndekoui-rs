use leptos::prelude::*;
use ndekoui_leptos::icons::{TrendingDownIcon, TrendingUpIcon};

use super::count_up::CountUp;
use super::data::{Direction, FIGURES, Figure};

const TREND_ICON: &str = "size-3.5 shrink-0";

fn trend_icon_of(direction: Direction) -> AnyView {
    match direction {
        Direction::Up => view! { <TrendingUpIcon class=TREND_ICON /> }.into_any(),
        Direction::Down => view! { <TrendingDownIcon class=TREND_ICON /> }.into_any(),
    }
}

fn figure_cell(figure: &'static Figure, is_loaded: Signal<bool>) -> impl IntoView {
    let suffix = figure.suffix.unwrap_or_default();
    view! {
        <div class="flex min-w-0 flex-col gap-1">
            <p class="text-muted-foreground text-xs">{figure.label}</p>
            <CountUp
                value=figure.value
                format=figure.format
                suffix=suffix
                is_loaded=is_loaded
                class="text-2xl leading-8 font-semibold"
            />
            <p class="text-muted-foreground flex items-center gap-1 text-xs">
                {trend_icon_of(figure.direction)}
                <span class="min-w-0">{figure.change}</span>
            </p>
        </div>
    }
}

/// The three key figures of the month, which count up once they are loaded.
#[component]
pub fn FigureBand(#[prop(into)] is_loaded: Signal<bool>) -> impl IntoView {
    let cells = move || {
        FIGURES
            .iter()
            .map(|figure| figure_cell(figure, is_loaded))
            .collect_view()
    };
    view! {
        <section
            data-section="overview"
            aria-label="Key figures"
            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] grid scroll-mt-4 gap-5 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @lg/page:grid-cols-3 @lg/page:gap-6"
        >
            {cells}
        </section>
    }
}
