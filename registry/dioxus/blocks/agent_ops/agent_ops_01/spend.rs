use dioxus::prelude::*;
use ndekoui_dioxus::motion::use_layout_slide;
use ndekoui_dioxus::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{MODELS, Model, PeriodId};

const USD: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    ..NumberFormatOptions::new()
};

const PERCENT: NumberFormatOptions = NumberFormatOptions {
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn percent_text_of(share: f64) -> String {
    let format = NumberFormat::new(NumberLocale::EnUs, &PERCENT);
    let Ok(format) = format else {
        return share.to_string();
    };
    format.format(share)
}

fn share_of(usd: f64, total: f64) -> f64 {
    let base = total.max(0.01);
    let share = usd / base;
    share * 100.0
}

/// The spend of the model at `slot` of `MODELS`.
fn usd_at(spends: &[f64], slot: usize) -> f64 {
    let Some(usd) = spends.get(slot) else {
        return 0.0;
    };
    *usd
}

/// Each segment grows by its spend, so the gaps between them never push
/// the last one out.
fn segment_style_of(model: &Model, spends: &[f64], slot: usize) -> String {
    let usd = usd_at(spends, slot);
    let color = series_color_of(model.series);
    format!("flex-grow:{usd};background-color:{color}")
}

fn dot_style_of(model: &Model) -> String {
    let color = series_color_of(model.series);
    format!("background-color:{color}")
}

fn spoken_part_of(model: &Model, usd: f64, total: f64) -> String {
    let share = share_of(usd, total);
    let percent = percent_text_of(share);
    format!("{} {percent}%", model.name)
}

fn spoken_bar_of(spends: &[f64], total: f64) -> String {
    let pairs = MODELS.iter().zip(spends);
    let parts = pairs.map(|(model, usd)| spoken_part_of(model, *usd, total));
    let parts: Vec<String> = parts.collect();
    let joined = parts.join(", ");
    format!("Spend by model: {joined}")
}

/// The segments only measure themselves again when the period changes.
#[component]
fn StackedBar(spends: Vec<f64>, total: f64, period: PeriodId) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
    let spring = spring_of(should_reduce_motion());
    // Measures the segments before the bar below changes the page.
    slide.follow(period.value(), &spring, should_reduce_motion());
    let label = spoken_bar_of(&spends, total);

    rsx! {
        div {
            role: "img",
            aria_label: label,
            class: "bg-foreground/[0.05] flex h-2.5 gap-0.5 overflow-hidden rounded-full",
            "data-ndekoui-slide": slide.mark(),
            onmounted: move |event| slide.on_mounted(event),
            for (slot, model) in MODELS.iter().enumerate() {
                span {
                    key: "{slot}",
                    style: segment_style_of(model, &spends, slot),
                    class: "h-full min-w-0 basis-0",
                }
            }
        }
    }
}

#[component]
fn ModelRow(model: &'static Model, usd: f64, total: f64) -> Element {
    let share = share_of(usd, total);

    rsx! {
        li { class: "flex h-8 items-center gap-2 text-[13px]",
            span {
                "aria-hidden": "true",
                style: dot_style_of(model),
                class: "size-2 shrink-0 rounded-full",
            }
            BrandTile { brand: model.brand, size: BrandTileSize::Sm }
            span { class: "min-w-0 flex-1 truncate", "{model.name}" }
            MotionNumber {
                value: share,
                format: PERCENT,
                suffix: "%",
                class: "text-muted-foreground w-10 justify-end text-xs",
            }
            MotionNumber { value: usd, format: USD, class: "w-16 justify-end" }
        }
    }
}

/// What each model spent in the period, as a bar and as a list.
#[component]
pub fn SpendByModel(
    period: PeriodId,
    total: f64,
    /// The spend of each model, ordered as `MODELS`.
    spends: Vec<f64>,
) -> Element {
    rsx! {
        section { aria_label: "Spend by model", class: CARD,
            header { class: "flex items-center justify-between gap-2",
                h2 { class: "text-sm font-medium", "Spend by model" }
                Badge { variant: BadgeVariant::Secondary, "Illustrative" }
            }
            MotionNumber {
                value: total,
                format: USD,
                class: "text-2xl leading-8 font-semibold",
            }
            StackedBar { spends: spends.clone(), total, period }
            ul { class: "flex flex-col",
                for (slot, model) in MODELS.iter().enumerate() {
                    ModelRow {
                        key: "{slot}",
                        model,
                        usd: usd_at(&spends, slot),
                        total,
                    }
                }
            }
        }
    }
}
