pub mod data;
pub mod featured_result;
pub mod wall_card;

use leptos::prelude::*;
use ndekoui_leptos::icons::TrendingUpIcon;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;

use self::data::{CUSTOMERS, Customer, SECTION};
use self::featured_result::FeaturedResult;
use self::wall_card::WallCard;

const FEATURE_MS: i32 = 6200;

fn index_after(index: usize) -> usize {
    let next = index + 1;
    next % CUSTOMERS.len()
}

fn rotation() -> Vec<usize> {
    (0..CUSTOMERS.len())
        .map(index_after)
        .collect::<Vec<usize>>()
}

fn spoken_feature_of(index: usize) -> String {
    format!(
        "Featured: {}, {}% {}",
        CUSTOMERS[index].company, CUSTOMERS[index].result.percent, CUSTOMERS[index].result.label
    )
}

fn customer_of<FeatureByPerson: Fn(&str) + Copy + Send + Sync + 'static>(
    (index, customer): (i32, &'static Customer),
    featured_index: RwSignal<usize>,
    pressed: Signal<Option<String>>,
    feature_by_person: FeatureByPerson,
) -> impl IntoView + use<FeatureByPerson> {
    let is_featured = Signal::derive(move || index == featured_index.get() as i32);
    let is_pressed = Signal::derive(move || pressed.get().as_deref() == Some(customer.id));
    view! {
        <li>
            <WallCard
                customer=customer
                is_featured=is_featured
                is_pressed=is_pressed
                on_feature=feature_by_person
            />
        </li>
    }
}

/// One customer at a time on the featured card over a wall of short sample
/// quotes with their result chips: pick a quote, or let the block turn every
/// few seconds, and the quote writes itself in word by word while the
/// illustrative figure beside it rolls to that customer’s result.
#[component]
pub fn Testimonials05() -> impl IntoView {
    let featured_index = RwSignal::new(0);
    let has_changed = RwSignal::new(false);
    let is_reading = RwSignal::new(false);
    let message = RwSignal::new("".to_string());
    let (pressed, press) = use_press::<String>();
    let featured = move || &CUSTOMERS[featured_index.get()];
    let feature = move |index: usize| {
        featured_index.set(index);
        has_changed.set(true);
    };
    let feature_by_person = move |customer_id: &str| {
        let index = CUSTOMERS
            .iter()
            .position(|customer| customer.id == customer_id)
            .map_or(-1, |index| index as i32);
        feature(usize::try_from(index).unwrap_or_default());
        message.set(spoken_feature_of(
            usize::try_from(index).unwrap_or_default(),
        ));
    };
    let hold_while_reading = move |event: leptos::ev::PointerEvent| {
        if event.pointer_type() == "mouse" {
            is_reading.set(true);
        }
    };
    let stop_reading = move |_| is_reading.set(false);
    let autoplay = use_autoplay::<leptos::html::Section>(
        rotation()
            .iter()
            .flat_map(|&index| {
                [
                    AutoplayStep::new(f64::from(FEATURE_MS), move || {
                        press.run(CUSTOMERS[index].id.to_string())
                    }),
                    AutoplayStep::new(PRESS_LEAD_MS as f64, move || feature(index)),
                ]
            })
            .collect::<Vec<_>>(),
        AutoplayOptions::new()
            .loop_after(f64::from(0))
            .enabled(Signal::derive(move || !is_reading.get())),
    );
    let customers = (0..)
        .zip(CUSTOMERS.iter())
        .map(|entry| customer_of(entry, featured_index, pressed, feature_by_person));
    let customers = customers.collect_view();
    let customer = Signal::derive(featured);
    let position = Signal::derive(move || featured_index.get() as i32);
    let is_streamed = Signal::derive(move || has_changed.get());
    let message_2 = Signal::derive(move || message.get());
    view! {
        <section node_ref=autoplay.node_ref class="@container">
            <div
                class="mx-auto flex max-w-6xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8"
            >
                <header class="flex flex-wrap items-end justify-between gap-x-6 gap-y-4">
                    <div class="flex max-w-2xl flex-col gap-3">
                        <p
                            class="text-primary-ink flex items-center gap-1.5 text-[13px] font-medium"
                        >
                            <TrendingUpIcon class="size-4" />
                            {SECTION.label}
                        </p>
                        <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">
                            {SECTION.title}
                        </h2>
                        <p class="text-muted-foreground text-base text-pretty">{SECTION.lead}</p>
                    </div>
                    <div class="flex flex-wrap items-center gap-2">
                        <Badge variant=BadgeVariant::Secondary>"Sample quotes"</Badge>
                        <Badge variant=BadgeVariant::Secondary>"Illustrative figures"</Badge>
                    </div>
                </header>
                <div class="flex flex-col gap-4">
                    <div on:pointerenter=hold_while_reading on:pointerleave=stop_reading>
                        <FeaturedResult
                            customer=customer
                            position=position
                            is_streamed=is_streamed
                        />
                    </div>
                    <ul class="grid gap-3 @xl:grid-cols-2 @4xl:grid-cols-3">{customers}</ul>
                </div>
            </div>
            <LiveRegion message=message_2 />
        </section>
    }
}
