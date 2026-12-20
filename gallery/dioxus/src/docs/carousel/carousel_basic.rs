//! The task lists of ndekoui's Carousel page, as
//! `app/docs/carousel/carousel-basic.tsx` draws them.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    CalendarIcon, ChartLineIcon, Icon, IconProps, LayersIcon, MessageCircleIcon,
};

use crate::components::core::carousel::{
    Carousel, CarouselContent, CarouselIndicator, CarouselItem, CarouselNavigation,
};

struct Slide {
    title: &'static str,
    meta: &'static str,
    icon: Icon,
    tile: &'static str,
    gem: &'static str,
}

const SLIDES: [Slide; 4] = [
    Slide {
        title: "Weekly planning",
        meta: "12 tasks",
        icon: CalendarIcon,
        tile: "bg-primary/10",
        gem: "[--gem:var(--primary)]",
    },
    Slide {
        title: "Launch checklist",
        meta: "8 tasks",
        icon: LayersIcon,
        tile: "bg-success/10",
        gem: "[--gem:var(--success)]",
    },
    Slide {
        title: "Design review",
        meta: "5 tasks",
        icon: MessageCircleIcon,
        tile: "bg-warning/10",
        gem: "[--gem:var(--warning)]",
    },
    Slide {
        title: "Quarterly report",
        meta: "1 task",
        icon: ChartLineIcon,
        tile: "bg-info/10",
        gem: "[--gem:var(--info)]",
    },
];

fn glyph_of(icon: Icon) -> Element {
    let props = IconProps {
        class: Some("size-4".to_string()),
        ..Default::default()
    };
    icon(props)
}

fn item_of(slide: &Slide) -> Element {
    let tile_class = cn(&[
        "flex aspect-square flex-col justify-between rounded-xl p-4",
        slide.tile,
    ]);
    let gem_class = cn(&[
        "gem-plate grid size-9 place-items-center rounded-lg",
        slide.gem,
    ]);

    rsx! {
        CarouselItem { key: "{slide.title}", class: "p-4",
            div { class: tile_class,
                span { class: gem_class, {glyph_of(slide.icon)} }
                span { class: "flex flex-col",
                    span { class: "text-foreground text-sm font-medium", "{slide.title}" }
                    span { class: "text-muted-foreground text-xs", "{slide.meta}" }
                }
            }
        }
    }
}

#[component]
pub fn CarouselBasic() -> Element {
    rsx! {
        div { class: "relative w-full max-w-xs",
            Carousel {
                CarouselContent { {SLIDES.iter().map(item_of)} }
                CarouselNavigation { always_show: true }
                CarouselIndicator {}
            }
        }
    }
}
