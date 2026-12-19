use leptos::prelude::*;
use ndekoui_leptos::motion::use_layout_slide;
use ndekoui_leptos::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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
fn StackedBar(
    #[prop(into)] spends: Signal<Vec<f64>>,
    #[prop(into)] total: Signal<f64>,
    #[prop(into)] period: Signal<PeriodId>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
    let drawn = RwSignal::new(spends.get_untracked());
    let drawn_period = StoredValue::new(period.get_untracked());
    // Effects run after mount, and never on the server. On a new period the
    // segments are measured before the page shows it, then slide there.
    Effect::new(move |_| {
        let next = spends.get();
        let next_period = period.get();
        let is_new_period = drawn_period.get_value() != next_period;
        if is_new_period {
            let reduce = should_reduce_motion.get_untracked();
            let spring = spring_of(reduce);
            slide.slide_on_change(spring, reduce);
            drawn_period.set_value(next_period);
        }
        drawn.set(next);
    });
    let label = move || spends.with(|spends| spoken_bar_of(spends, total.get()));
    let segments = move || {
        let slots = MODELS.iter().enumerate();
        let segments = slots.map(|(slot, model)| {
            let style = move || drawn.with(|shown| segment_style_of(model, shown, slot));
            view! { <span style=style class="h-full min-w-0 basis-0"></span> }
        });
        segments.collect_view()
    };

    view! {
        <div
            role="img"
            aria-label=label
            node_ref=slide.node()
            class="bg-foreground/[0.05] flex h-2.5 gap-0.5 overflow-hidden rounded-full"
        >
            {segments}
        </div>
    }
}

#[component]
fn ModelRow(
    model: &'static Model,
    #[prop(into)] usd: Signal<f64>,
    #[prop(into)] total: Signal<f64>,
) -> impl IntoView {
    let share = Signal::derive(move || share_of(usd.get(), total.get()));

    view! {
        <li class="flex h-8 items-center gap-2 text-[13px]">
            <span aria-hidden="true" style=dot_style_of(model) class="size-2 shrink-0 rounded-full"></span>
            <BrandTile brand=model.brand size=BrandTileSize::Sm />
            <span class="min-w-0 flex-1 truncate">{model.name}</span>
            <MotionNumber
                value=share
                format=PERCENT
                suffix="%"
                class="text-muted-foreground w-10 justify-end text-xs"
            />
            <MotionNumber value=usd format=USD class="w-16 justify-end" />
        </li>
    }
}

/// What each model spent in the period, as a bar and as a list.
#[component]
pub fn SpendByModel(
    #[prop(into)] period: Signal<PeriodId>,
    #[prop(into)] total: Signal<f64>,
    /// The spend of each model, ordered as `MODELS`.
    #[prop(into)]
    spends: Signal<Vec<f64>>,
) -> impl IntoView {
    let rows = move || {
        let slots = MODELS.iter().enumerate();
        let rows = slots.map(|(slot, model)| {
            let usd = Signal::derive(move || spends.with(|spends| usd_at(spends, slot)));
            view! { <ModelRow model=model usd=usd total=total /> }
        });
        rows.collect_view()
    };

    view! {
        <section aria-label="Spend by model" class=CARD>
            <header class="flex items-center justify-between gap-2">
                <h2 class="text-sm font-medium">"Spend by model"</h2>
                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
            </header>
            <MotionNumber value=total format=USD class="text-2xl leading-8 font-semibold" />
            <StackedBar spends=spends total=total period=period />
            <ul class="flex flex-col">{rows}</ul>
        </section>
    }
}
