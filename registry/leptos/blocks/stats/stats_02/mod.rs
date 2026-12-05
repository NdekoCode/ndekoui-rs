pub mod data;
pub mod score_card;
pub mod score_ring;

use leptos::prelude::*;
use ndekoui_leptos::icons::TrendingUpIcon;
use ndekoui_leptos::number_format::NumberFormatOptions;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::replay_button::ReplayButton;

use self::data::{RESULTS, Result, SECTION};
use self::score_card::ScoreCard;

const ARRIVES_AFTER_MS: i32 = 500;

fn shown_of(is_rolled: bool, value: f64) -> f64 {
    if is_rolled {
        return value;
    }
    f64::from(0)
}

fn result_of(
    result: &'static Result,
    has_arrived: RwSignal<bool>,
    is_autoplaying: Signal<bool>,
) -> impl IntoView + use<> {
    let is_taken_over = move || !is_autoplaying.get();
    let is_rolled = move || has_arrived.get() || is_taken_over();
    let is_rolled_2 = Signal::derive(is_rolled);
    view! { <ResultItem result=result is_rolled=is_rolled_2 /> }
}

#[component]
fn ResultItem(result: &'static Result, is_rolled: Signal<bool>) -> impl IntoView {
    let number_value = Signal::derive(move || shown_of(is_rolled.get(), result.value));
    let format = NumberFormatOptions {
        minimum_fraction_digits: Some(u8::try_from(result.fraction_digits).unwrap_or_default()),
        maximum_fraction_digits: Some(u8::try_from(result.fraction_digits).unwrap_or_default()),
        ..NumberFormatOptions::new()
    };
    let suffix = result.suffix;
    view! {
        <li class="bg-foreground/[0.05] flex min-w-0 flex-col gap-3 rounded-xl p-5">
            <p class="flex">
                <MotionNumber
                    value=number_value
                    format=format
                    suffix=suffix
                    class="text-4xl font-semibold @2xl:text-5xl"
                />
            </p>
            <div class="flex flex-col gap-1">
                <p class="text-[13px] font-medium">{result.label}</p>
                <p class="text-muted-foreground text-xs text-pretty">{result.compare}</p>
            </div>
        </li>
    }
}

/// A dark section with a mission line, three results that count up once with
/// what each is compared to, and a card set at an angle whose ring closes as
/// its score rolls.
#[component]
pub fn Stats02() -> impl IntoView {
    let has_arrived = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let autoplay = use_autoplay::<leptos::html::Section>(
        vec![AutoplayStep::new(f64::from(ARRIVES_AFTER_MS), move || {
            has_arrived.set(true)
        })],
        AutoplayOptions::new().on_reset(move || has_arrived.set(false)),
    );
    let is_autoplaying = autoplay.is_autoplaying;
    let restart = move || autoplay.restart.run(());
    let is_taken_over = move || !is_autoplaying.get();
    let is_rolled = move || has_arrived.get() || is_taken_over();
    let can_replay = move || is_rolled() && !should_reduce_motion.get();
    let results = RESULTS
        .iter()
        .map(|entry| result_of(entry, has_arrived, is_autoplaying));
    let results = results.collect_view();
    let is_shown = Signal::derive(can_replay);
    let is_rolled_2 = Signal::derive(is_rolled);
    view! {
        <section
            node_ref=autoplay.node_ref
            class="dark bg-sidebar text-foreground @container w-full"
        >
            <div
                class="mx-auto flex max-w-6xl flex-col gap-12 px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8"
            >
                <header class="flex flex-wrap items-center justify-between gap-x-4 gap-y-2">
                    <p class="text-primary-ink flex items-center gap-1.5 text-[13px] font-medium">
                        <TrendingUpIcon class="size-4" />
                        {SECTION.label}
                    </p>
                    <div class="flex items-center gap-2">
                        <ReplayButton
                            is_shown=is_shown
                            on_replay=move |_| restart()
                            label="Replay"
                        />
                        <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                    </div>
                </header>
                <div class="grid items-center gap-12 @4xl:grid-cols-[minmax(0,1fr)_18rem]">
                    <div class="flex flex-col gap-10">
                        <h2 class="max-w-3xl text-3xl font-semibold text-balance @2xl:text-5xl">
                            {SECTION.mission}
                        </h2>
                        <ul class="grid gap-3 @2xl:grid-cols-3">{results}</ul>
                        <p class="text-muted-foreground text-xs">{SECTION.note}</p>
                    </div>
                    <ScoreCard is_rolled=is_rolled_2 />
                </div>
            </div>
        </section>
    }
}
