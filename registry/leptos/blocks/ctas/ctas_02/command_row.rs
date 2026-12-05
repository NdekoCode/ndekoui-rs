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

#[derive(Clone, Copy, PartialEq, Eq)]
enum CopyState {
    Idle,
    Copied,
    Failed,
}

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

const TEXT_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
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

fn text_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    TEXT_VARIANTS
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
    "Copy the command"
}

fn text_when(is_shown: bool, text: &'static str) -> Option<&'static str> {
    if is_shown {
        return Some(text);
    }
    None
}

#[component]
pub fn CommandRow(command: Signal<&'static str>) -> impl IntoView {
    let copy_state: RwSignal<CopyState> = RwSignal::new(CopyState::Idle);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = move || icon_variants_of(should_reduce_motion.get());
    let text_variants = move || text_variants_of(should_reduce_motion.get());
    let is_copied = move || copy_state.get() == CopyState::Copied;
    let has_failed = move || copy_state.get() == CopyState::Failed;
    let glyph = move || copy_glyph_of(is_copied());
    let copy_label = move || copy_label_of(is_copied());
    let swap = use_swap(
        Signal::derive(move || command.get()),
        |command: &&'static str| *command,
    );
    let swap_motion = Signal::derive(text_variants);
    let swap_2 = use_swap(Signal::derive(glyph), |glyph: &&'static str| *glyph);
    let swap_2_motion = Signal::derive(icon_variants);
    let number_value = 0u32;
    let class = cn(&[&button_variants(ButtonVariant::Ghost, ButtonSize::Icon)]);
    let copy_command = move |_| {
        spawn_local(async move {
            let has_written = write_text(command.get_untracked()).await;
            if !has_written {
                copy_state.set(CopyState::Failed);
                return;
            }
            copy_state.set(CopyState::Copied);
        });
    };
    Effect::new(move |_| {
        let is_copied = copy_state.get() == CopyState::Copied;
        if !is_copied {
            return;
        }
        let timeout = start_timeout(move || copy_state.set(CopyState::Idle), COPIED_RESET_MS);
        on_cleanup(move || timeout.clear());
    });
    view! {
        <div class="flex flex-col gap-2">
            <div
                class="bg-foreground/[0.04] hairline-ring ring-border flex h-11 items-center gap-2 rounded-lg ps-3.5 pe-1.5"
            >
                <code class="relative flex min-w-0 flex-1 overflow-hidden font-mono text-[13px]">
                    <For each=move || swap.rows() key=|row| row.key let:row>
                        <SwapRow command=row.item presence=row.presence motion=swap_motion />
                    </For>
                </code>
                <Tooltip>
                    <TooltipTrigger
                        delay=number_value
                        class=class
                        on_click=copy_command
                        attr:aria-label=copy_label
                    >
                        <For each=move || swap_2.rows() key=|row| row.key let:row>
                            <SwapRow2 glyph=row.item presence=row.presence motion=swap_2_motion />
                        </For>
                    </TooltipTrigger>
                    <TooltipContent>{copy_label}</TooltipContent>
                </Tooltip>
            </div>
            <p aria-live="polite" class="text-destructive-ink min-h-4 text-xs">
                {move || text_when(has_failed(), "Copying is blocked in this window, select the command and copy it by hand")}
            </p>
        </div>
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(
    command: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="truncate" style=move || presence.style() node_ref=presence.node()>
            {command}
        </span>
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow2(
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
