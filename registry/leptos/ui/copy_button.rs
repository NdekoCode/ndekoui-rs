use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

fn glyph_of(is_copied: bool) -> AnyView {
    if is_copied {
        return view! { <CheckIcon class="size-3.5" /> }.into_any();
    }
    view! { <CopyIcon class="size-3.5" /> }.into_any()
}

/// A small ghost button that copies `text`: for a moment, its copy icon
/// gives way to a check and screen readers hear "Copied".
#[component]
pub fn CopyButton(
    /// The text the button copies.
    #[prop(into)]
    text: Signal<String>,
    /// What the button copies, as an action: "Copy the command".
    #[prop(into)]
    label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let is_copied = RwSignal::new(false);
    let timeouts = use_timeouts();
    let accessible_label = move || {
        let copied = is_copied.get();
        accessible_label_of(copied, label.get())
    };
    let copy = move |_| {
        let copied_text = text.get_untracked();
        spawn_local(async move {
            let has_written = write_text(&copied_text).await;
            if !has_written {
                return;
            }
            is_copied.try_set(true);
            let reset = move || {
                is_copied.try_set(false);
            };
            timeouts.schedule(reset, COPIED_FOR_MS);
        });
    };
    let classes = Signal::derive(move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&["text-muted-foreground size-6", &caller_classes])
    });
    let glyphs = use_swap(is_copied, glyph_key_of);

    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            attr:aria-label=accessible_label
            on_click=copy
            class=classes
        >
            <span data-slot="swap" class=SWAP_FRAME>
                <For each=move || glyphs.rows() key=|row| row.key.clone() let:row>
                    <CopyGlyph is_copied=row.item presence=row.presence />
                </For>
            </span>
        </Button>
    }
}

/// The copy icon or the check, entering and leaving its place.
#[component]
fn CopyGlyph(is_copied: bool, presence: PresenceRow) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || swap_motion_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let glyph = glyph_of(is_copied);

    view! {
        <span
            class="inline-flex items-center"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {glyph}
        </span>
    }
}
