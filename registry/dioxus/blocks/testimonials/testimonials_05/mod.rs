pub mod data;
pub mod featured_result;
pub mod wall_card;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::TrendingUpIcon;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;

use self::data::{CUSTOMERS, SECTION};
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

/// One customer at a time on the featured card over a wall of short sample
/// quotes with their result chips: pick a quote, or let the block turn every
/// few seconds, and the quote writes itself in word by word while the
/// illustrative figure beside it rolls to that customer’s result.
#[component]
pub fn Testimonials05() -> Element {
    let mut featured_index = use_signal(|| 0);
    let mut has_changed = use_signal(|| false);
    let mut is_reading = use_signal(|| false);
    let mut message = use_signal(|| "".to_string());
    let (pressed, press) = use_press::<String>();
    let featured = &CUSTOMERS[featured_index()];
    let mut feature = move |index: usize| {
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
    let hold_while_reading = move |event: Event<PointerData>| {
        if event.data().pointer_type() == "mouse" {
            is_reading.set(true);
        }
    };
    let stop_reading = move |_| is_reading.set(false);
    let autoplay = use_autoplay(
        rotation()
            .iter()
            .flat_map(|&index| {
                [
                    AutoplayStep::new(f64::from(FEATURE_MS), move || {
                        press.call(CUSTOMERS[index].id.to_string())
                    }),
                    AutoplayStep::new(PRESS_LEAD_MS as f64, move || feature(index)),
                ]
            })
            .collect::<Vec<_>>(),
        AutoplayOptions::new()
            .loop_after(f64::from(0))
            .enabled(!is_reading()),
    );
    let position = featured_index() as i32;
    let is_streamed = has_changed();
    rsx! {
        section {
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            class: "@container",
            div { class: "mx-auto flex max-w-6xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8",
                header { class: "flex flex-wrap items-end justify-between gap-x-6 gap-y-4",
                    div { class: "flex max-w-2xl flex-col gap-3",
                        p { class: "text-primary-ink flex items-center gap-1.5 text-[13px] font-medium",
                            TrendingUpIcon { class: "size-4" }
                            "{SECTION.label}"
                        }
                        h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                            "{SECTION.title}"
                        }
                        p { class: "text-muted-foreground text-base text-pretty",
                            "{SECTION.lead}"
                        }
                    }
                    div { class: "flex flex-wrap items-center gap-2",
                        Badge { variant: BadgeVariant::Secondary, "Sample quotes" }
                        Badge { variant: BadgeVariant::Secondary, "Illustrative figures" }
                    }
                }
                div { class: "flex flex-col gap-4",
                    div {
                        onpointerenter: hold_while_reading,
                        onpointerleave: stop_reading,
                        FeaturedResult {
                            customer: featured,
                            position,
                            is_streamed,
                        }
                    }
                    ul { class: "grid gap-3 @xl:grid-cols-2 @4xl:grid-cols-3",
                        for (index, customer) in (0..).zip(CUSTOMERS.iter()) {
                            li { key: "{customer.id}",
                                WallCard {
                                    customer,
                                    is_featured: index == featured_index() as i32,
                                    is_pressed: pressed().as_deref() == Some(customer.id),
                                    on_feature: feature_by_person,
                                }
                            }
                        }
                    }
                }
            }
            LiveRegion { message: "{message()}" }
        }
    }
}
