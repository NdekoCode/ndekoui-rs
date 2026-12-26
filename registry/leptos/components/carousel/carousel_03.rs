use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::carousel::{Carousel, CarouselArrows, CarouselContent, CarouselItem};

const CARD: &str =
    "bg-background hairline-ring ring-border w-full min-w-0 max-w-2xl rounded-2xl p-4";

const DAY: &str = "bg-card hairline-ring ring-border focus-visible:ring-ring flex w-full cursor-pointer flex-col items-start gap-2 rounded-xl p-3 text-left shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[background-color,scale] duration-150 outline-none active:scale-[0.98] focus-visible:ring-2";

const DAY_ON: &str = "bg-primary/[0.08] ring-primary/50";

const PEEK: f64 = 2.4;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Outing {
    day: &'static str,
    title: &'static str,
    detail: &'static str,
    places: u32,
}

const OUTINGS: [Outing; 7] = [
    Outing {
        day: "Mon 4",
        title: "Dawn bird walk",
        detail: "Meet at the weir at 5:40. Two hours, flat ground, bring binoculars if you have some.",
        places: 6,
    },
    Outing {
        day: "Tue 5",
        title: "Bread from the wood oven",
        detail: "Shape a loaf at 14:00, take it home warm at 17:00.",
        places: 2,
    },
    Outing {
        day: "Wed 6",
        title: "Rowing for beginners",
        detail: "Life jackets are there. You will get wet up to the knees.",
        places: 0,
    },
    Outing {
        day: "Thu 7",
        title: "Map reading",
        detail: "Three hours in the hills with a paper map and no phone.",
        places: 9,
    },
    Outing {
        day: "Fri 8",
        title: "Moth evening",
        detail: "A lamp, a white sheet and a biologist. Starts at 21:30.",
        places: 14,
    },
    Outing {
        day: "Sat 9",
        title: "Long ridge hike",
        detail: "Eighteen kilometres, 700 metres up. Good shoes only.",
        places: 1,
    },
    Outing {
        day: "Sun 10",
        title: "Quiet morning swim",
        detail: "The lake is at 17 degrees. Soup afterwards.",
        places: 5,
    },
];

fn places_text_of(places: u32) -> String {
    match places {
        0 => "Full".to_string(),
        1 => "1 place left".to_string(),
        _ => format!("{places} places left"),
    }
}

fn places_tone_of(places: u32) -> BadgeVariant {
    match places {
        0 => BadgeVariant::Secondary,
        1 | 2 => BadgeVariant::Warning,
        _ => BadgeVariant::Success,
    }
}

fn tone_of(is_picked: bool) -> &'static str {
    if is_picked {
        return DAY_ON;
    }
    ""
}

#[component]
pub fn Carousel03() -> impl IntoView {
    let picked = RwSignal::new(0_usize);
    let outing = move || OUTINGS[picked.get()];
    let days = move || {
        let days = OUTINGS.into_iter().enumerate().map(move |(index, outing)| {
            let is_picked = move || picked.get() == index;
            view! {
                <CarouselItem class="p-1">
                    <button
                        type="button"
                        aria-pressed=move || is_picked().to_string()
                        class=move || cn(&[DAY, tone_of(is_picked())])
                        on:click=move |_| picked.set(index)
                    >
                        <span class="text-muted-foreground text-xs tabular-nums">
                            {outing.day}
                        </span>
                        <span class="line-clamp-2 min-h-10 text-[13px] leading-5 font-medium">
                            {outing.title}
                        </span>
                        <Badge variant=places_tone_of(
                            outing.places,
                        )>{places_text_of(outing.places)}</Badge>
                    </button>
                </CarouselItem>
            }
        });
        days.collect_view()
    };
    view! {
        <section aria-label="Outings of the week" class=CARD>
            <Carousel aria_label="Days" slides_per_view=PEEK class="rounded-xl">
                <div class="flex items-center justify-between gap-3 pb-3">
                    <h3 class="text-sm font-medium">"This week at the lodge"</h3>
                    <CarouselArrows />
                </div>
                <CarouselContent>{days()}</CarouselContent>
            </Carousel>
            <div aria-live="polite" class="px-1 pt-3">
                <p class="text-[13px] font-medium">
                    {move || format!("{}, {}", outing().day, outing().title)}
                </p>
                <p class="text-muted-foreground min-h-10 text-[13px] text-pretty">
                    {move || outing().detail}
                </p>
            </div>
        </section>
    }
}
