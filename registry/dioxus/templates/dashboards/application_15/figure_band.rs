use dioxus::prelude::*;
use ndekoui_dioxus::icons::{Icon, IconProps, TrendingDownIcon, TrendingUpIcon};

use super::count_up::CountUp;
use super::data::{Direction, FIGURES, Figure};

const TREND_ICON_CLASS: &str = "size-3.5 shrink-0";

fn trend_icon_of(direction: Direction) -> Icon {
    match direction {
        Direction::Up => TrendingUpIcon,
        Direction::Down => TrendingDownIcon,
    }
}

/// One key figure: its label, its value counting up once it is loaded, and how it moved.
#[component]
fn FigureCell(figure: Figure, is_loaded: bool) -> Element {
    let trend_icon = trend_icon_of(figure.direction);
    let icon_props = IconProps {
        class: Some(TREND_ICON_CLASS.to_string()),
        ..IconProps::default()
    };
    let suffix = figure.suffix.unwrap_or_default();
    rsx! {
        div { class: "flex min-w-0 flex-col gap-1",
            p { class: "text-muted-foreground text-xs", "{figure.label}" }
            CountUp {
                value: figure.value,
                format: figure.format,
                suffix,
                is_loaded,
                class: "text-2xl leading-8 font-semibold",
            }
            p { class: "text-muted-foreground flex items-center gap-1 text-xs",
                {trend_icon(icon_props)}
                span { class: "min-w-0", "{figure.change}" }
            }
        }
    }
}

/// The three key figures of the overview, which count up once the page has loaded.
#[component]
pub fn FigureBand(is_loaded: bool) -> Element {
    rsx! {
        section {
            "data-section": "overview",
            "aria-label": "Key figures",
            class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] grid scroll-mt-4 gap-5 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @lg/page:grid-cols-3 @lg/page:gap-6",
            for figure in FIGURES.iter() {
                FigureCell { key: "{figure.label}", figure: *figure, is_loaded }
            }
        }
    }
}
