use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{
    CheckIcon, CodeIcon, CopyIcon, FacebookBrandIcon, MailIcon, TwitterXIcon,
};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTitle, PopoverTrigger};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

const SHARE_LINK: &str = "https://example.com/s/Avx8HD";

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
    "Copy link"
}

/// Share buttons and a link to copy in one click.
#[component]
pub fn Popover07() -> impl IntoView {
    let is_copied = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let icon_variants = move || icon_variants_of(should_reduce_motion.get());
    let glyph = move || copy_glyph_of(is_copied.get());
    let swap = use_swap(Signal::derive(glyph), |glyph: &&'static str| *glyph);
    let swap_motion = Signal::derive(icon_variants);
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let number_value = 0u32;
    let class_2 = StoredValue::new(cn(&[
        &button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
        "absolute end-0.5 top-0.5 data-disabled:opacity-100",
    ]));
    let button_disabled = Signal::derive(move || is_copied.get());
    let copy_link = move |_| {
        spawn_local(async move {
            let has_written = write_text(SHARE_LINK).await;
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
        <Popover>
            <PopoverTrigger class=class>"Share"</PopoverTrigger>
            <PopoverContent class="flex flex-col gap-3 text-center">
                <PopoverTitle>"Share code"</PopoverTitle>
                <div class="flex flex-wrap justify-center gap-2">
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Icon
                        attr:aria-label="Copy embed code"
                    >
                        <CodeIcon />
                    </Button>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Icon
                        attr:aria-label="Share on X"
                    >
                        <TwitterXIcon />
                    </Button>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Icon
                        attr:aria-label="Share on Facebook"
                    >
                        <FacebookBrandIcon />
                    </Button>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Icon
                        attr:aria-label="Share by email"
                    >
                        <MailIcon />
                    </Button>
                </div>
                <div class="relative">
                    <Input
                        attr:readonly=true
                        default_value=SHARE_LINK
                        attr:aria-label="Share link"
                        class="pe-9"
                    />
                    <Tooltip>
                        <TooltipTrigger
                            delay=number_value
                            class=class_2.get_value()
                            on_click=copy_link
                            button_disabled=button_disabled
                            focusable_when_disabled=true
                            attr:aria-label=move || copy_label_of(is_copied.get())
                        >
                            <For each=move || swap.rows() key=|row| row.key let:row>
                                <SwapRow glyph=row.item presence=row.presence motion=swap_motion />
                            </For>
                        </TooltipTrigger>
                        <TooltipContent>"Copy link"</TooltipContent>
                    </Tooltip>
                </div>
            </PopoverContent>
        </Popover>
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
