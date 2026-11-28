use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

const INVITE_LINK: &str = "https://acme.app/join/7f3k2m";

const COPIED_DURATION_MS: u64 = 1500;

const FIELD_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 absolute inset-y-0 end-1 my-auto flex size-6 items-center justify-center rounded-md outline-none transition-[color,background-color,box-shadow] focus-visible:ring-[3px]";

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

fn copy_glyph_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "copied";
    }
    "copy"
}

fn copy_glyph_icon(key: &str) -> AnyView {
    match key {
        "copied" => view! { <CheckIcon class="text-success-foreground size-4" /> }.into_any(),
        _ => view! { <CopyIcon class="size-4" /> }.into_any(),
    }
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy invite link"
}

fn text_when(is_shown: bool, text: &'static str) -> Option<&'static str> {
    if is_shown {
        return Some(text);
    }
    None
}

/// A read-only link with a copy button that confirms with a check.
#[component]
pub fn Input54() -> impl IntoView {
    let is_copied = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let swap_variants = move || swap_variants_of(should_reduce_motion.get());
    let glyph = move || copy_glyph_of(is_copied.get());
    let copy_label = move || copy_label_of(is_copied.get());
    let swap = use_swap(Signal::derive(glyph), |glyph: &&'static str| *glyph);
    let swap_motion = Signal::derive(swap_variants);
    let copy_invite_link = move |_| {
        spawn_local(async move {
            let has_written = write_text(INVITE_LINK).await;
            if !has_written {
                return;
            }
            is_copied.set(true);
        });
    };
    Effect::new(move |_| {
        if !is_copied.get() {
            return;
        }
        let timeout = start_timeout(move || is_copied.set(false), COPIED_DURATION_MS);
        on_cleanup(move || timeout.clear());
    });
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Invite link"</FieldLabel>
            <div class="relative">
                <Input class="pe-8" default_value=INVITE_LINK attr:readonly=true />
                <Tooltip>
                    <TooltipTrigger
                        plain=true
                        class=FIELD_BUTTON
                        on_click=copy_invite_link
                        attr:aria-label=copy_label
                    >
                        <For each=move || swap.rows() key=|row| row.key let:row>
                            <SwapRow glyph=row.item presence=row.presence motion=swap_motion />
                        </For>
                    </TooltipTrigger>
                    <TooltipContent>{copy_label}</TooltipContent>
                </Tooltip>
                <span class="sr-only" role="status">
                    {move || text_when(is_copied.get(), "Invite link copied")}
                </span>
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
            {copy_glyph_icon(glyph)}
        </span>
    }
}
