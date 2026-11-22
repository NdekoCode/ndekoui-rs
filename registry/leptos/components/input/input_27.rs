use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{LoaderCircleIcon, MicIcon, SearchIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const SEARCH_DELAY_MS: u64 = 500;

const FIELD_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 absolute inset-y-0 end-1 my-auto flex size-6 items-center justify-center rounded-md outline-none transition-[color,background-color,box-shadow] focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-50";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn search_glyph_of(is_searching: bool) -> &'static str {
    if is_searching {
        return "searching";
    }
    "idle"
}

fn search_glyph_icon(key: &str) -> AnyView {
    match key {
        "searching" => view! { <LoaderCircleIcon class="size-4 animate-spin" /> }.into_any(),
        _ => view! { <SearchIcon class="size-4" /> }.into_any(),
    }
}

fn text_when(is_shown: bool, text: &'static str) -> Option<&'static str> {
    if is_shown {
        return Some(text);
    }
    None
}

/// The search icon turns into a spinner while results load.
#[component]
pub fn Input27() -> impl IntoView {
    let query = RwSignal::new("".to_string());
    let is_searching = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_variants = move || swap_variants_of(should_reduce_motion.get());
    let glyph = move || search_glyph_of(is_searching.get());
    let swap = use_swap(Signal::derive(glyph), |glyph: &&'static str| *glyph);
    let swap_motion = Signal::derive(swap_variants);
    let value = Signal::derive(move || query.get());
    let change_query = move |value: String| {
        let next_query = value.clone();
        query.set(next_query.clone());
        is_searching.set(!next_query.is_empty());
    };
    Effect::new(move |_| {
        query.track();
        if !is_searching.get() {
            return;
        }
        let timeout = start_timeout(move || is_searching.set(false), SEARCH_DELAY_MS);
        on_cleanup(move || timeout.clear());
    });
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Search"</FieldLabel>
            <div class="relative">
                <Input
                    class="peer ps-8 pe-8"
                    attr:r#type="search"
                    attr:placeholder="Search messages"
                    value=value
                    on_value_change=change_query
                />
                <span
                    class="text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex w-8 items-center justify-center peer-disabled:opacity-50"
                >
                    <For each=move || swap.rows() key=|row| row.key let:row>
                        <SwapRow glyph=row.item presence=row.presence motion=swap_motion />
                    </For>
                </span>
                <span class="sr-only" role="status">
                    {move || text_when(is_searching.get(), "Searching")}
                </span>
                <button type="button" class=FIELD_BUTTON aria-label="Search by voice">
                    <MicIcon class="size-4" />
                </button>
            </div>
        </Field>
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(
    glyph: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {search_glyph_icon(glyph)}
        </span>
    }
}
