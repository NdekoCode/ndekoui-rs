use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

const TEXT_TO_COPY: &str = "https://example.com/invite/k7p2m9";

const COPIED_RESET_MS: u64 = 1500;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const ICON_VARIANTS: PresenceMotion = PresenceMotion {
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

fn icon_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ICON_VARIANTS
}

fn copy_glyph_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "copied";
    }
    "copy"
}

fn copy_glyph_icon(key: &str) -> AnyView {
    match key {
        "copied" => view! { <CheckIcon class="text-success-foreground" /> }.into_any(),
        _ => view! { <CopyIcon /> }.into_any(),
    }
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy to clipboard"
}

/// Copies a link and shows a check for a moment.
#[component]
pub fn Button30() -> impl IntoView {
    let is_copied = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = move || icon_variants_of(should_reduce_motion.get());
    let glyph = move || copy_glyph_of(is_copied.get());
    let swap = use_swap(Signal::derive(glyph), |glyph: &&'static str| *glyph);
    let swap_motion = Signal::derive(icon_variants);
    let number_value = 0u32;
    let class = cn(&[
        &button_variants(ButtonVariant::Outline, ButtonSize::Icon),
        "data-disabled:opacity-100",
    ]);
    let button_disabled = Signal::derive(move || is_copied.get());
    let copy_text = move |_| {
        spawn_local(async move {
            let has_written = write_text(TEXT_TO_COPY).await;
            if !has_written {
                is_copied.set(false);
                return;
            }
            is_copied.set(true);
        });
    };
    Effect::new(move |_| {
        if !is_copied.get() {
            return;
        }
        let timeout = start_timeout(move || is_copied.set(false), COPIED_RESET_MS);
        on_cleanup(move || timeout.clear());
    });
    view! {
        <Tooltip>
            <TooltipTrigger
                delay=number_value
                class=class
                on_click=copy_text
                button_disabled=button_disabled
                focusable_when_disabled=true
                attr:aria-label=move || copy_label_of(is_copied.get())
            >
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <SwapRow glyph=row.item presence=row.presence motion=swap_motion />
                </For>
            </TooltipTrigger>
            <TooltipContent>"Copy to clipboard"</TooltipContent>
        </Tooltip>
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
            {copy_glyph_icon(glyph)}
        </span>
    }
}
