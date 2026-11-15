use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, CopyIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const COPIED_FOR_MS: u64 = 1600;

const SWAP_FRAME: &str = "relative inline-flex items-center";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const SWAP: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: SWAP_SHOWN,
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

/// The leaving icon shrinks and blurs as the other grows in; with reduced
/// motion they only fade.
fn swap_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    SWAP
}

fn accessible_label_of(is_copied: bool, label: String) -> String {
    if is_copied {
        return "Copied".to_string();
    }
    label
}

fn glyph_key_of(is_copied: &bool) -> String {
    is_copied.to_string()
}

fn glyph_of(is_copied: bool) -> Element {
    if is_copied {
        return rsx! {
            CheckIcon { class: "size-3.5" }
        };
    }
    rsx! {
        CopyIcon { class: "size-3.5" }
    }
}

/// A small ghost button that copies `text`: for a moment, its copy icon
/// gives way to a check and screen readers hear "Copied".
#[component]
pub fn CopyButton(
    /// The text the button copies.
    #[props(into)]
    text: String,
    /// What the button copies, as an action: "Copy the command".
    #[props(into)]
    label: String,
    #[props(into)] class: Option<String>,
) -> Element {
    let mut is_copied = use_signal(|| false);
    let timeouts = use_timeouts();
    let copied = is_copied();
    let accessible_label = accessible_label_of(copied, label);
    let copy = move |_| {
        let copied_text = text.clone();
        spawn(async move {
            let has_written = write_text(copied_text).await;
            if !has_written {
                return;
            }
            is_copied.set(true);
            let reset = move || is_copied.set(false);
            timeouts.schedule(reset, COPIED_FOR_MS);
        });
    };
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["text-muted-foreground size-6", &caller_classes]);
    let glyphs = use_swap(&copied, glyph_key_of);
    let rows = glyphs.rows();

    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            aria_label: accessible_label,
            onclick: copy,
            class: classes,
            span { "data-slot": "swap", class: SWAP_FRAME,
                for row in rows {
                    CopyGlyph {
                        key: "{row.key}",
                        is_copied: row.item,
                        presence: row.presence,
                    }
                }
            }
        }
    }
}

/// The copy icon or the check, entering and leaving its place.
#[component]
fn CopyGlyph(is_copied: bool, presence: PresenceRow) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = swap_motion_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let glyph = glyph_of(is_copied);

    rsx! {
        span {
            class: "inline-flex items-center",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {glyph}
        }
    }
}
