use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::IconProps;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::agent_run::SeriesSlot;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::progress::Progress;
use crate::components::ui::settle::SettleItem;
use crate::components::ui::slider::Slider;

use super::data::{DEFAULT_SPEND, PERKS, PERKS_ANCHOR, PERKS_SECTION, Perk, SPEND_RANGE};
use super::money::money_of;
use super::perks_path::spend_path;
use super::pop_shape::{PopShape, ShapeKind};
use super::reveal::Reveal;

const LOOP_AFTER_MS: f64 = 1800.0;

const ROW: &str = "hairline-ring ring-border flex items-center gap-3 rounded-xl p-3 transition-colors duration-300";

const PANEL: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] flex flex-col justify-between gap-6 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// How far the group is towards a perk, from 0 to 1.
fn share_of(spend: f64, perk: &Perk) -> f64 {
    let share = spend / perk.threshold;
    share.min(1.0)
}

fn tone_of(is_unlocked: bool) -> &'static str {
    if is_unlocked {
        return "bg-card";
    }
    "bg-transparent"
}

/// The demonstration walks the slider through the spend path.
fn tour_steps_of(spend: RwSignal<f64>) -> Vec<AutoplayStep> {
    let path = spend_path();
    let mut steps = Vec::new();
    for step in path {
        let value = step.value;
        let tour_step = AutoplayStep::new(step.after, move || spend.set(value));
        steps.push(tour_step);
    }
    steps
}

/// "Reached" with a drawn check once the group spends enough, else what is
/// left to spend.
#[component]
fn PerkStatus(perk: &'static Perk, spend: Signal<f64>) -> impl IntoView {
    // Effects run after mount, and never on the server: a check there on
    // the first render is simply drawn.
    let has_rendered = StoredValue::new(false);
    Effect::new(move |_| has_rendered.set_value(true));
    let starts_at_rest = move || !has_rendered.get_value();
    let is_unlocked = move || spend.get() >= perk.threshold;
    let to_go = move || {
        let remaining = perk.threshold - spend.get();
        let cents = remaining * 100.0;
        money_of(cents)
    };
    let to_go_view = move || view! { <span class="text-muted-foreground">{to_go} " to go"</span> };
    view! {
        <div class="flex h-5 w-24 shrink-0 items-center justify-end gap-1.5 text-xs tabular-nums">
            <Show when=is_unlocked fallback=to_go_view>
                <DrawnCheck
                    tone=DrawnCheckTone::Success
                    label="Reached"
                    starts_at_rest=starts_at_rest()
                />
                <span class="text-success-foreground">"Reached"</span>
            </Show>
        </div>
    }
}

/// One perk: its icon, what it gives, a bar that fills towards it, and
/// its status.
#[component]
fn PerkRow(perk: &'static Perk, spend: Signal<f64>) -> impl IntoView {
    let class = move || {
        let is_unlocked = spend.get() >= perk.threshold;
        let tone = tone_of(is_unlocked);
        cn(&[ROW, tone])
    };
    let progress = Signal::derive(move || {
        let current = spend.get();
        let share = share_of(current, perk);
        share * 100.0
    });
    let icon_props = IconProps::builder().class("size-4").build();
    let glyph = (perk.icon)(icon_props);
    let label = format!("Progress to {}", perk.title);
    view! {
        <li class=class>
            <span class="keycap-3d text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-lg">
                {glyph}
            </span>
            <div class="flex min-w-0 flex-1 flex-col gap-1.5">
                <div class="flex flex-col gap-0.5">
                    <p class="text-[13px] font-medium">{perk.title}</p>
                    <p class="text-muted-foreground text-xs text-pretty">{perk.description}</p>
                </div>
                <Progress
                    value=progress
                    attr:aria-label=label
                    class="gap-0"
                    children=Box::new(|| ().into_any())
                />
            </div>
            <PerkStatus perk=perk spend=spend />
        </li>
    }
}

/// Perks a group earns together: moving the slider to a month's spend
/// fills each perk's bar and ticks the ones it reaches. A demonstration
/// walks the slider while nobody touches it.
#[component]
pub fn Perks() -> impl IntoView {
    let spend = RwSignal::new(DEFAULT_SPEND);
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(move || spend.set(DEFAULT_SPEND));
    let steps = tour_steps_of(spend);
    let autoplay = use_autoplay::<Div>(steps, options);
    let spend_now = Signal::derive(move || spend.get());
    let slider_value = Signal::derive(move || vec![spend.get()]);
    let change_spend = Callback::new(move |values: Vec<f64>| {
        let Some(first) = values.first().copied() else {
            return;
        };
        spend.set(first);
    });
    let spend_text = move || {
        let cents = spend.get() * 100.0;
        money_of(cents)
    };
    let thumb_labels = vec![PERKS_SECTION.spend_label.to_string()];
    let perk_row_of = move |perk: &'static Perk| view! { <PerkRow perk=perk spend=spend_now /> };
    // Built inside the reveal, so the rows see its context.
    let rows = move || {
        let rows = PERKS.iter().map(perk_row_of);
        rows.collect_view()
    };
    view! {
        <section
            id=PERKS_ANCHOR
            class="relative overflow-x-clip px-4 py-16 @sm:px-6 @sm:py-20 @5xl:px-8"
        >
            <PopShape
                kind=ShapeKind::Ring
                series=SeriesSlot::Four
                class="top-10 left-6 size-10 @3xl:top-16 @3xl:left-24 @3xl:size-16"
            />
            <Reveal class="mx-auto max-w-6xl" group_class="flex flex-col gap-8">
                <SettleItem class="flex max-w-2xl flex-col gap-3">
                    <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">
                        {PERKS_SECTION.title}
                    </h2>
                    <p class="text-muted-foreground text-base text-pretty">
                        {PERKS_SECTION.description}
                    </p>
                </SettleItem>
                <SettleItem>
                    <div
                        node_ref=autoplay.node_ref
                        class="bg-foreground/[0.03] grid gap-2 rounded-2xl p-2 @3xl:grid-cols-[minmax(0,2fr)_minmax(0,3fr)] @3xl:gap-3 @3xl:p-3"
                    >
                        <div class=PANEL>
                            <div class="flex flex-col gap-1">
                                <p class="text-muted-foreground text-xs">
                                    {PERKS_SECTION.spend_label}
                                </p>
                                <p class="text-4xl font-semibold tabular-nums">{spend_text}</p>
                            </div>
                            <Slider
                                value=slider_value
                                on_value_change=change_spend
                                min=SPEND_RANGE.min
                                max=SPEND_RANGE.max
                                step=SPEND_RANGE.step
                                thumb_labels=thumb_labels
                            />
                            <p class="text-muted-foreground text-xs">{PERKS_SECTION.note}</p>
                        </div>
                        <ul class="flex flex-col gap-2">{rows}</ul>
                    </div>
                </SettleItem>
            </Reveal>
        </section>
    }
}
