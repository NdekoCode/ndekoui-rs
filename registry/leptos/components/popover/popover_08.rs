use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CircleCheckIcon;
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTitle, PopoverTrigger};
use crate::components::ui::textarea::Textarea;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const NOTICE_VARIANTS: PresenceMotion = PresenceMotion {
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

fn notice_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    NOTICE_VARIANTS
}

/// A short form that confirms when the message is sent.
#[component]
pub fn Popover08() -> impl IntoView {
    let message = RwSignal::new("".to_string());
    let is_sent = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let notice_variants = move || notice_variants_of(should_reduce_motion.get());
    let trimmed_message = move || message.get().trim().to_string();
    let has_message = move || trimmed_message().encode_utf16().count() > 0;
    let presence = use_presence(
        Signal::derive(move || is_sent.get()),
        Signal::derive(notice_variants),
    );
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let value = Signal::derive(move || message.get());
    let disabled = Signal::derive(move || !has_message());
    let update_message = move |value: String| {
        message.set(value.clone());
        is_sent.set(false);
    };
    let send_feedback = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        if !has_message() {
            return;
        }
        message.set("".to_string());
        is_sent.set(true);
    };
    let reset_after_closing = move |is_open: bool| {
        if is_open {
            return;
        }
        message.set("".to_string());
        is_sent.set(false);
    };
    view! {
        <Popover on_open_change_complete=reset_after_closing>
            <PopoverTrigger class=class>"Feedback"</PopoverTrigger>
            <PopoverContent class="flex flex-col gap-3">
                <PopoverTitle>"Send us feedback"</PopoverTitle>
                <form on:submit=send_feedback class="flex flex-col gap-3">
                    <Textarea
                        value=value
                        on_value_change=update_message
                        attr:placeholder="What would make this page better?"
                        attr:aria-label="Feedback"
                    />
                    <div class="flex items-center justify-between gap-3">
                        <div role="status" class="flex">
                            <Show when=move || presence.is_mounted()>
                                <span
                                    class="text-muted-foreground flex items-center gap-1.5 text-xs"
                                    style=move || presence.style()
                                    node_ref=presence.node()
                                >
                                    <CircleCheckIcon class="text-success-foreground size-3.5" />
                                    "Sent. Thank you."
                                </span>
                            </Show>
                        </div>
                        <Button
                            r#type="submit"
                            size=ButtonSize::Sm
                            disabled=disabled
                            focusable_when_disabled=true
                            class="ml-auto"
                        >
                            "Send feedback"
                        </Button>
                    </div>
                </form>
            </PopoverContent>
        </Popover>
    }
}
