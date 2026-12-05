use leptos::attr::custom::custom_attribute;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{TrendingDownIcon, TrendingUpIcon};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::streamed_text::StreamedInk;
use crate::components::ui::wash::Wash;

use super::data::{CUSTOMERS, Customer, Trend};

fn result_labels() -> Vec<String> {
    CUSTOMERS
        .iter()
        .map(|customer| customer.result.label.to_string())
        .collect::<Vec<String>>()
}

const PERCENT_SUFFIX: &str = "%";

const WORD_MS: i32 = 38;

const FADE_IN: &str = "transition-opacity duration-300 ease-(--ease-out-strong) starting:opacity-0";

fn arrival_of(is_streamed: bool) -> Option<&'static str> {
    if is_streamed {
        return Some(FADE_IN);
    }
    None
}

fn whole_quote_fade_of(is_streamed: bool, should_reduce_motion: bool) -> Option<&'static str> {
    if !should_reduce_motion {
        return None;
    }
    arrival_of(is_streamed)
}

fn candidate_of(candidate: &'static Customer) -> impl IntoView + use<> {
    view! { <p aria-hidden="true" class="invisible">{candidate.long}</p> }
}

fn trend_text(trend: Trend) -> &'static str {
    match trend {
        Trend::Down => "down",
        Trend::Up => "up",
    }
}

#[component]
pub fn FeaturedResult(
    customer: Signal<&'static Customer>,
    position: Signal<i32>,
    is_streamed: Signal<bool>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let person = move || &customer.get().person;
    let result = move || &customer.get().result;
    let is_up = move || result().trend == Trend::Up;
    let is_word_by_word = move || is_streamed.get() && !should_reduce_motion.get();
    let customers = CUSTOMERS.iter().map(candidate_of);
    let customers = customers.collect_view();
    let text = Signal::derive(move || customer.get().long.to_string());
    let is_streaming = Signal::derive(is_word_by_word);
    let number_value = u32::try_from(WORD_MS).unwrap_or_default();
    let seed = Signal::derive(move || person().name.to_string());
    let seed_2 = Signal::derive(move || customer.get().company.to_string());
    let number_value_2 = Signal::derive(move || f64::from(result().percent));
    let swap_key = Signal::derive(move || trend_text(result().trend).to_string());
    let trending_up_icon = move || {
        is_up().then(|| {
            view! { <TrendingUpIcon class="size-4" /> }
        })
    };
    let trending_down_icon = move || {
        (!is_up()).then(|| {
            view! { <TrendingDownIcon class="size-4" /> }
        })
    };
    let text_2 = Signal::derive(move || result().label.to_string());
    let labels = Signal::derive(result_labels);
    let position_value = Signal::derive(move || f64::from(position.get()));
    view! {
        <div
            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.04] relative isolate grid grid-cols-1 gap-8 rounded-2xl p-6 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @2xl:p-8 @3xl:grid-cols-[minmax(0,1fr)_17rem] @3xl:gap-12"
        >
            <Wash />
            <figure class="flex flex-col justify-between gap-8">
                <blockquote
                    class="grid text-lg leading-8 font-medium text-pretty *:col-start-1 *:row-start-1 @3xl:text-xl @3xl:leading-8"
                >
                    {customers}
                    <p
                        {..custom_attribute("class", move || whole_quote_fade_of(is_streamed.get(), should_reduce_motion.get()))}
                    >
                        <StreamedInk text=text is_streaming=is_streaming word_ms=number_value />
                    </p>
                </blockquote>
                <figcaption
                    class=move || cn(&["flex items-center gap-3", arrival_of(is_streamed.get()).unwrap_or_default()])
                >
                    <Avatar seed=seed class="size-10" />
                    <span class="flex min-w-0 flex-1 flex-col">
                        <span class="truncate text-sm font-medium">{move || person().name}</span>
                        <span class="text-muted-foreground truncate text-[13px]">
                            {move || person().role}
                            ", "
                            {move || customer.get().company}
                        </span>
                    </span>
                    <CompanyMark seed=seed_2 size=CompanyMarkSize::Lg />
                </figcaption>
            </figure>
            <div class="bg-foreground/[0.04] flex flex-col justify-between gap-6 rounded-xl p-5">
                <span class="text-muted-foreground text-xs">"The number that moved"</span>
                <div class="flex flex-col gap-2">
                    <MotionNumber
                        value=number_value_2
                        suffix=PERCENT_SUFFIX
                        class="text-5xl font-semibold"
                    />
                    <span class="text-muted-foreground flex items-center gap-1.5 text-sm">
                        <Swap swap_key=swap_key class="text-success-foreground">
                            {trending_up_icon}
                            {trending_down_icon}
                        </Swap>
                        <WordRoll text=text_2 labels=labels value=position_value />
                    </span>
                </div>
            </div>
        </div>
    }
}
