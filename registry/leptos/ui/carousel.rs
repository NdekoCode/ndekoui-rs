#![allow(
    dead_code,
    unused_imports,
    reason = "a project uses only some of the parts"
)]

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon};

pub use crate::components::core::carousel::{
    Carousel, CarouselAutoplayToggle, CarouselContent, CarouselItem, CarouselProgress,
    CarouselThumbnail, CarouselThumbnails, use_carousel,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const DOT: &str = "group/dot focus-visible:ring-ring/25 flex h-6 cursor-pointer items-center px-1 outline-none focus-visible:rounded-sm focus-visible:ring-[3px]";

const DOT_MARK: &str = "block size-1.5 rounded-full transition-[scale,background-color] duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const DOT_ON: &str = "bg-foreground scale-125";

const DOT_OFF: &str = "bg-foreground/20 group-hover/dot:bg-foreground/40";

fn dot_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return DOT_ON;
    }
    DOT_OFF
}

fn positions_of(items_count: usize, last_index: usize) -> usize {
    if items_count == 0 {
        return 0;
    }
    last_index + 1
}

#[component]
pub fn CarouselArrows(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let carousel = use_carousel();
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&["flex items-center gap-1", &caller_classes])
    };
    let is_first = Signal::derive(move || !carousel.can_go_previous());
    let is_last = Signal::derive(move || !carousel.can_go_next());
    view! {
        <div class=classes>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::IconSm
                attr:aria-label="Previous slide"
                disabled=is_first
                focusable_when_disabled=true
                on_click=move |_: ev::MouseEvent| carousel.previous()
            >
                <ChevronLeftIcon />
            </Button>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::IconSm
                attr:aria-label="Next slide"
                disabled=is_last
                focusable_when_disabled=true
                on_click=move |_: ev::MouseEvent| carousel.next()
            >
                <ChevronRightIcon />
            </Button>
        </div>
    }
}

#[component]
pub fn CarouselDots(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let carousel = use_carousel();
    let positions = move || positions_of(carousel.items_count(), carousel.last_index());
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&["flex items-center", &caller_classes])
    };
    let dot = move |position: usize| {
        let is_active = move || carousel.index() == position;
        let label = format!("Go to slide {}", position + 1);
        view! {
            <button
                type="button"
                aria-label=label
                aria-current=move || is_active().to_string()
                class=DOT
                on:click=move |_| carousel.set_index(position)
            >
                <span class=move || cn(&[DOT_MARK, dot_tone_of(is_active())])></span>
            </button>
        }
    };
    view! {
        <div class=classes>
            <For each=move || 0..positions() key=|position| *position children=dot />
        </div>
    }
}

#[component]
pub fn CarouselCount(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let carousel = use_carousel();
    let text = move || {
        let positions = positions_of(carousel.items_count(), carousel.last_index());
        let shown = carousel.index() + 1;
        format!("{shown} of {positions}")
    };
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[
            "text-muted-foreground text-xs tabular-nums",
            &caller_classes,
        ])
    };
    view! {
        <p aria-live="polite" class=classes>
            {text}
        </p>
    }
}
