use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonVariant};

const INSTALL_COMMAND: &str = "pnpm add @fernwick/sdk";

const COPY_LABEL: &str = "Copy pnpm add @fernwick/sdk";

const COPIED_RESET_MS: u64 = 1600;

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
        _ => view! { <CopyIcon class="text-muted-foreground" /> }.into_any(),
    }
}

fn text_when(is_shown: bool, text: &'static str) -> Option<&'static str> {
    if is_shown {
        return Some(text);
    }
    None
}

/// A command in a monospace pill that copies itself and swaps its icon for a
/// check.
#[component]
pub fn Button63() -> impl IntoView {
    let is_copied = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = move || icon_variants_of(should_reduce_motion.get());
    let glyph = move || copy_glyph_of(is_copied.get());
    let swap = use_swap(Signal::derive(glyph), |glyph: &&'static str| *glyph);
    let swap_motion = Signal::derive(icon_variants);
    let copy_command = move |_| {
        spawn_local(async move {
            let has_written = write_text(INSTALL_COMMAND).await;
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
        <Button
            variant=ButtonVariant::Outline
            class="gap-3 pe-3 font-mono text-xs"
            attr:aria-label=COPY_LABEL
            on_click=copy_command
        >
            {INSTALL_COMMAND}
            <span class="relative flex">
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <SwapRow glyph=row.item presence=row.presence motion=swap_motion />
                </For>
            </span>
        </Button>
        <span class="sr-only" role="status">
            {move || text_when(is_copied.get(), "Install command copied")}
        </span>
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
