use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::number_format::{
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

/// One region's row, with its runs, tokens and spend: picking it turns
/// the globe to it.
#[component]
fn RegionRow(
    region: Region,
    #[prop(into)] load: Signal<RegionLoad>,
    #[prop(into)] is_picked: Signal<bool>,
    #[prop(into)] is_pressed: Signal<bool>,
    on_select: Callback<RegionId>,
) -> impl IntoView {
    let label = move || {
        let current = load.get();
        spoken_of(&region, current)
    };
    let pressed = move || is_picked.get().to_string();
    let row_class = move || {
        let quiet = pressed_quiet_of(is_pressed.get());
        cn(&[ROW, quiet])
    };
    let dot_class = move || {
        let dot = dot_of(is_picked.get());
        cn(&[
            "size-2 shrink-0 rounded-full transition-colors duration-150",
            dot,
        ])
    };
    let runs = Signal::derive(move || {
        let current = load.get();
        f64::from(current.runs)
    });
    let tokens = Signal::derive(move || {
        let current = load.get();
        f64::from(current.tokens)
    });
    let spend = Signal::derive(move || {
        let current = load.get();
        dollars_of(current.cents)
    });
    let runs_class = cn(&[FIGURE, "w-9"]);
    let tokens_class = cn(&[FIGURE, "w-12"]);
    let spend_class = cn(&[FIGURE, "w-14"]);
    view! {
        <li>
            <button
                type="button"
                aria-pressed=pressed
                aria-label=label
                on:click=move |_| on_select.run(region.id)
                class=row_class
            >
                <span aria-hidden="true" class=dot_class></span>
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate text-[13px] leading-5 font-medium">{region.name}</span>
                    <span class="text-muted-foreground truncate text-xs leading-4">
                        {region.place}
                    </span>
                </span>
                <MotionNumber value=runs class=runs_class />
                <MotionNumber value=tokens suffix=TOKENS_SUFFIX class=tokens_class />
                <MotionNumber value=spend format=SPEND class=spend_class />
            </button>
        </li>
    }
}

/// The runs live in every region, rolling as they change.
#[component]
fn TotalLine(#[prop(into)] total: Signal<i32>) -> impl IntoView {
    let count = Signal::derive(move || f64::from(total.get()));
    let line = move || total_line_of(total.get());
    view! {
        <p class="flex flex-wrap items-baseline gap-x-2 px-2.5 pt-1.5 pb-3">
            <MotionNumber value=count class="text-2xl leading-8 font-semibold" />
            <span class="text-muted-foreground text-xs">{line}</span>
        </p>
    }
}

/// One row per region: picking one turns the globe to it, and its figures
/// roll as runs come and go.
#[component]
pub fn RegionList(
    #[prop(into)] loads: Signal<[RegionLoad; REGION_COUNT]>,
    #[prop(into)] selected_id: Signal<RegionId>,
    #[prop(into)] total: Signal<i32>,
    /// The region a demonstration picks, shown held down.
    #[prop(into)]
    pressed: Signal<Option<&'static str>>,
    on_select: Callback<RegionId>,
) -> impl IntoView {
    let highlight_style = move || highlight_style_of(selected_id.get());
    let rows = move || {
        REGIONS
            .iter()
            .map(|region| {
                let region = *region;
                let index = index_of(region.id);
                let press = region_press_of(region.id);
                let load = Signal::derive(move || loads.with(|loads| loads[index]));
                let is_picked = Signal::derive(move || selected_id.get() == region.id);
                let is_pressed = Signal::derive(move || pressed.get() == Some(press));
                view! {
                    <RegionRow
                        region=region
                        load=load
                        is_picked=is_picked
                        is_pressed=is_pressed
                        on_select=on_select
                    />
                }
            })
            .collect_view()
    };
    view! {
        <section
            aria-label="Regions"
            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.04] flex min-w-0 flex-col rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <TotalLine total=total />
            <div
                aria-hidden="true"
                class="text-muted-foreground flex items-center gap-2.5 px-2.5 pb-1 text-xs"
            >
                <span class="size-2 shrink-0"></span>
                <span class="min-w-0 flex-1">"Region"</span>
                <span class="w-9 shrink-0 text-end">"Runs"</span>
                <span class="w-12 shrink-0 text-end">"Tokens"</span>
                <span class="w-14 shrink-0 text-end">"Spend"</span>
            </div>
            <div class="relative">
                <span aria-hidden="true" style=highlight_style class=HIGHLIGHT></span>
                <ul class="relative flex flex-col gap-0.5">{rows}</ul>
            </div>
            <p class="text-muted-foreground px-2.5 pt-2 pb-1 text-xs">
                "Tokens a minute and spend an hour, as they stand now"
            </p>
        </section>
    }
}
