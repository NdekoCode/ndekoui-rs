use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;

use super::data::{REGION_COUNT, REGIONS, Region, RegionId, RegionLoad, index_of, region_press_of};

/// A row is 48px tall with 2px below it: the highlight travels this far a
/// row, on transform alone.
const ROW_PITCH_PX: usize = 50;

const ROW: &str = "flex h-12 w-full cursor-pointer items-center gap-2.5 rounded-lg px-2.5 text-start outline-none transition-[background-color,scale] duration-150 ease-(--ease-out-strong) active:scale-[0.98] hover:bg-foreground/[0.03] focus-visible:ring-ring/25 focus-visible:ring-[3px]";

const HIGHLIGHT: &str = "bg-foreground/[0.06] pointer-events-none absolute inset-x-0 top-0 h-12 rounded-lg transition-transform duration-200 ease-(--ease-out-strong)";

const FIGURE: &str = "shrink-0 justify-end text-[13px]";

const SPEND: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

const TOKENS_SUFFIX: &str = "k";

fn runs_word_of(count: i32) -> String {
    if count == 1 {
        return "1 run".to_string();
    }
    format!("{count} runs")
}

fn live_word_of(count: i32) -> &'static str {
    if count == 1 {
        return "run live";
    }
    "runs live"
}

fn regions_word_of(count: usize) -> String {
    if count == 1 {
        return "1 region".to_string();
    }
    format!("{count} regions")
}

fn total_line_of(total: i32) -> String {
    let live = live_word_of(total);
    let regions = regions_word_of(REGIONS.len());
    format!("{live} in {regions}")
}

fn dollars_of(cents: i32) -> f64 {
    let cents = f64::from(cents);
    cents / 100.0
}

/// $7.10, as `Intl.NumberFormat` writes the spend.
fn spend_text_of(dollars: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &SPEND);
    let Ok(format) = format else {
        return dollars.to_string();
    };
    format.format(dollars)
}

/// Europe, Frankfurt: 11 runs, 140k tokens a minute, $7.10 an hour.
fn spoken_of(region: &Region, load: RegionLoad) -> String {
    let runs = runs_word_of(load.runs);
    let dollars = dollars_of(load.cents);
    let spend = spend_text_of(dollars);
    let name = region.name;
    let place = region.place;
    let tokens = load.tokens;
    format!("{name}, {place}: {runs}, {tokens}k tokens a minute, {spend} an hour")
}

fn dot_of(is_picked: bool) -> &'static str {
    if is_picked {
        return "bg-primary";
    }
    "bg-foreground/25"
}

fn highlight_style_of(selected_id: RegionId) -> String {
    let row = index_of(selected_id);
    let offset = row * ROW_PITCH_PX;
    format!("transform:translateY({offset}px)")
}

fn load_in(loads: &[RegionLoad; REGION_COUNT], id: RegionId) -> RegionLoad {
    let index = index_of(id);
    loads[index]
}

fn is_region_pressed(pressed: Option<&'static str>, id: RegionId) -> bool {
    let press = region_press_of(id);
    pressed == Some(press)
}

/// One region's row, with its runs, tokens and spend: picking it turns
/// the globe to it.
#[component]
fn RegionRow(
    region: Region,
    load: RegionLoad,
    is_picked: bool,
    is_pressed: bool,
    on_select: EventHandler<RegionId>,
) -> Element {
    let label = spoken_of(&region, load);
    let row_class = cn(&[ROW, pressed_quiet_of(is_pressed)]);
    let dot = dot_of(is_picked);
    let dot_class = cn(&[
        "size-2 shrink-0 rounded-full transition-colors duration-150",
        dot,
    ]);
    let runs = f64::from(load.runs);
    let tokens = f64::from(load.tokens);
    let spend = dollars_of(load.cents);
    let runs_class = cn(&[FIGURE, "w-9"]);
    let tokens_class = cn(&[FIGURE, "w-12"]);
    let spend_class = cn(&[FIGURE, "w-14"]);
    rsx! {
        li {
            button {
                r#type: "button",
                aria_pressed: "{is_picked}",
                aria_label: label,
                onclick: move |_| on_select.call(region.id),
                class: row_class,
                span { "aria-hidden": "true", class: dot_class }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate text-[13px] leading-5 font-medium", "{region.name}" }
                    span { class: "text-muted-foreground truncate text-xs leading-4",
                        "{region.place}"
                    }
                }
                MotionNumber { value: runs, class: runs_class }
                MotionNumber {
                    value: tokens,
                    suffix: TOKENS_SUFFIX,
                    class: tokens_class,
                }
                MotionNumber { value: spend, format: SPEND, class: spend_class }
            }
        }
    }
}

/// The runs live in every region, rolling as they change.
#[component]
fn TotalLine(total: i32) -> Element {
    let count = f64::from(total);
    let line = total_line_of(total);
    rsx! {
        p { class: "flex flex-wrap items-baseline gap-x-2 px-2.5 pt-1.5 pb-3",
            MotionNumber { value: count, class: "text-2xl leading-8 font-semibold" }
            span { class: "text-muted-foreground text-xs", "{line}" }
        }
    }
}

/// One row per region: picking one turns the globe to it, and its figures
/// roll as runs come and go.
#[component]
pub fn RegionList(
    loads: [RegionLoad; REGION_COUNT],
    selected_id: RegionId,
    total: i32,
    /// The region a demonstration picks, shown held down.
    pressed: Option<&'static str>,
    on_select: EventHandler<RegionId>,
) -> Element {
    let highlight_style = highlight_style_of(selected_id);
    rsx! {
        section {
            aria_label: "Regions",
            class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] flex min-w-0 flex-col rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            TotalLine { total }
            div {
                "aria-hidden": "true",
                class: "text-muted-foreground flex items-center gap-2.5 px-2.5 pb-1 text-xs",
                span { class: "size-2 shrink-0" }
                span { class: "min-w-0 flex-1", "Region" }
                span { class: "w-9 shrink-0 text-end", "Runs" }
                span { class: "w-12 shrink-0 text-end", "Tokens" }
                span { class: "w-14 shrink-0 text-end", "Spend" }
            }
            div { class: "relative",
                span {
                    "aria-hidden": "true",
                    style: highlight_style,
                    class: HIGHLIGHT,
                }
                ul { class: "relative flex flex-col gap-0.5",
                    for region in REGIONS {
                        RegionRow {
                            key: "{region.slug}",
                            region,
                            load: load_in(&loads, region.id),
                            is_picked: region.id == selected_id,
                            is_pressed: is_region_pressed(pressed, region.id),
                            on_select,
                        }
                    }
                }
            }
            p { class: "text-muted-foreground px-2.5 pt-2 pb-1 text-xs",
                "Tokens a minute and spend an hour, as they stand now"
            }
        }
    }
}
