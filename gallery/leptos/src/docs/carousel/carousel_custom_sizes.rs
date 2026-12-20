//! The week of ndekoui's Carousel page, three days at a time, as
//! `app/docs/carousel/carousel-custom-sizes.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::carousel::{
    Carousel, CarouselContent, CarouselItem, CarouselNavigation,
};

struct Day {
    day: &'static str,
    date: u32,
    meetings: u32,
}

const DAYS: [Day; 7] = [
    Day {
        day: "Mon",
        date: 12,
        meetings: 3,
    },
    Day {
        day: "Tue",
        date: 13,
        meetings: 1,
    },
    Day {
        day: "Wed",
        date: 14,
        meetings: 4,
    },
    Day {
        day: "Thu",
        date: 15,
        meetings: 2,
    },
    Day {
        day: "Fri",
        date: 16,
        meetings: 1,
    },
    Day {
        day: "Sat",
        date: 17,
        meetings: 0,
    },
    Day {
        day: "Sun",
        date: 18,
        meetings: 0,
    },
];

fn meetings_label(count: u32) -> String {
    if count == 0 {
        return "Free".to_string();
    }
    if count == 1 {
        return "1 meeting".to_string();
    }
    format!("{count} meetings")
}

fn item_of(day: &'static Day) -> impl IntoView {
    view! {
        <CarouselItem class="basis-1/3 px-1">
            <div class="bg-foreground/[0.04] flex aspect-square flex-col items-center justify-center rounded-lg">
                <span class="text-muted-foreground text-xs">{day.day}</span>
                <span class="text-foreground text-lg font-semibold tabular-nums">{day.date}</span>
                <span class="text-muted-foreground text-xs">{meetings_label(day.meetings)}</span>
            </div>
        </CarouselItem>
    }
}

#[component]
pub fn CarouselCustomSizes() -> impl IntoView {
    view! {
        <div class="relative w-full max-w-xs">
            <Carousel>
                <CarouselContent>{DAYS.iter().map(item_of).collect_view()}</CarouselContent>
                <CarouselNavigation />
            </Carousel>
        </div>
    }
}
