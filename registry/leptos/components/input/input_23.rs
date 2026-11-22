use leptos::prelude::*;
use ndekoui_leptos::icons::{EyeIcon, EyeOffIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_id;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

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

fn input_type_of(is_visible: bool) -> &'static str {
    if is_visible {
        return "text";
    }
    "password"
}

fn visibility_glyph_of(is_visible: bool) -> &'static str {
    if is_visible {
        return "hide";
    }
    "show"
}

fn visibility_glyph_icon(key: &str) -> AnyView {
    match key {
        "hide" => view! { <EyeOffIcon class="size-4" /> }.into_any(),
        _ => view! { <EyeIcon class="size-4" /> }.into_any(),
    }
}

/// An eye button reveals or hides the password and swaps its icon.
#[component]
pub fn Input23() -> impl IntoView {
    let is_visible = RwSignal::new(false);
    let input_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_variants = move || swap_variants_of(should_reduce_motion.get());
    let glyph = move || visibility_glyph_of(is_visible.get());
    let swap = use_swap(Signal::derive(glyph), |glyph: &&'static str| *glyph);
    let swap_motion = Signal::derive(swap_variants);
    let toggle_visibility = move |_| is_visible.update(|current| *current = !*current);
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Password"</FieldLabel>
            <div class="relative">
                <Input
                    id=input_id.clone()
                    class="pe-8"
                    attr:r#type=move || input_type_of(is_visible.get())
                    attr:placeholder="At least 8 characters"
                />
                <button
                    type="button"
                    class=FIELD_BUTTON
                    on:click=toggle_visibility
                    aria-label="Show password"
                    aria-pressed=move || is_visible.get().to_string()
                    aria-controls=input_id.clone()
                >
                    <For each=move || swap.rows() key=|row| row.key let:row>
                        <SwapRow glyph=row.item presence=row.presence motion=swap_motion />
                    </For>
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
            {visibility_glyph_icon(glyph)}
        </span>
    }
}
