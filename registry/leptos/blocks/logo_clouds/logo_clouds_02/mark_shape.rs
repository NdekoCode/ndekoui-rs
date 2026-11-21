use leptos::prelude::*;

use super::data::ShapeId;

fn shape_of(shape: ShapeId) -> AnyView {
    match shape {
        ShapeId::Leaf => view! { <LeafShape /> }.into_any(),
        ShapeId::Wave => view! { <WaveShape /> }.into_any(),
        ShapeId::Bolt => view! { <BoltShape /> }.into_any(),
        ShapeId::Ring => view! { <RingShape /> }.into_any(),
        ShapeId::Quarter => view! { <QuarterShape /> }.into_any(),
        ShapeId::Diamond => view! { <DiamondShape /> }.into_any(),
    }
}

#[component]
fn LeafShape() -> impl IntoView {
    view! {
        <path d="M4 20C4 10 10 4 20 4c0 10-6 16-16 16Z" class="fill-current" />
        <path
            d="M6 18 15 9"
            fill="none"
            stroke-width="1.75"
            stroke-linecap="round"
            class="stroke-background"
        />
    }
}

#[component]
fn WaveShape() -> impl IntoView {
    view! {
        <path
            d="M2 9c3.33-3 6.67-3 10 0s6.67 3 10 0"
            fill="none"
            stroke-width="2.5"
            stroke-linecap="round"
            class="stroke-current"
        />
        <path
            d="M2 16c3.33-3 6.67-3 10 0s6.67 3 10 0"
            fill="none"
            stroke-width="2.5"
            stroke-linecap="round"
            class="stroke-current"
        />
    }
}

#[component]
fn BoltShape() -> impl IntoView {
    view! {
        <rect width="24" height="24" rx="6" class="fill-current" />
        <path d="M13.5 4 7 13.5h4.5L10.5 20 17 10.5h-4.5Z" class="fill-background" />
    }
}

#[component]
fn RingShape() -> impl IntoView {
    view! {
        <path
            d="M12 4a8 8 0 1 1-8 8"
            fill="none"
            stroke-width="3"
            stroke-linecap="round"
            class="stroke-current"
        />
        <circle cx="5.5" cy="5.5" r="2.5" class="fill-current" />
    }
}

#[component]
fn QuarterShape() -> impl IntoView {
    view! {
        <path d="M3 21V3a18 18 0 0 1 18 18Z" class="fill-current" />
        <circle cx="18" cy="6" r="3" class="fill-current" />
    }
}

#[component]
fn DiamondShape() -> impl IntoView {
    view! {
        <path
            d="m12 3 9 9-9 9-9-9Z"
            fill="none"
            stroke-width="2"
            stroke-linejoin="round"
            class="stroke-current"
        />
        <path d="m12 8 4 4-4 4-4-4Z" class="fill-current" />
    }
}

#[component]
pub fn MarkShape(shape: ShapeId) -> impl IntoView {
    view! {
        <svg viewBox="0 0 24 24" aria-hidden="true" class="size-5 shrink-0">{shape_of(shape)}</svg>
    }
}
