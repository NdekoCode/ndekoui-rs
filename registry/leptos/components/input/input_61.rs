use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::TriangleAlertIcon;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;

const LINE: &str = "flex h-5 items-center gap-1.5";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LINE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const LINE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: LINE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: LINE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn line_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LINE_VARIANTS
}

fn line_tone_of(shows_warning: bool) -> &'static str {
    if shows_warning {
        return "text-warning-foreground";
    }
    ""
}

fn status_of(shows_warning: bool) -> Option<&'static str> {
    if shows_warning {
        return Some("Caps Lock is on");
    }
    None
}

fn hint_line_of(shows_warning: bool) -> AnyView {
    if shows_warning {
        return view! {
            <TriangleAlertIcon class="size-3.5" />
            <Kbd>"Caps Lock"</Kbd>
            "is on"
        }
        .into_any();
    }
    "Use 12 or more characters".into_any()
}

/// A password field that warns, below it, while Caps Lock is on.
#[component]
pub fn Input61() -> impl IntoView {
    let is_caps_lock_on = RwSignal::new(false);
    let is_focused = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let line_motion = Signal::derive(move || line_variants_of(should_reduce_motion.get()));
    let shows_warning = Signal::derive(move || {
        let is_on = is_caps_lock_on.get();
        let has_focus = is_focused.get();
        is_on && has_focus
    });
    let swap = use_swap(shows_warning, |shows_warning: &bool| *shows_warning);
    let read_key = move |event: ev::KeyboardEvent| {
        let is_on = event.get_modifier_state("CapsLock");
        is_caps_lock_on.set(is_on);
    };
    let read_pointer = move |event: ev::PointerEvent| {
        let is_on = event.get_modifier_state("CapsLock");
        is_caps_lock_on.set(is_on);
    };
    let mark_focused = move |_| is_focused.set(true);
    let mark_blurred = move |_| is_focused.set(false);
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Password"</FieldLabel>
            <Input
                attr:r#type="password"
                attr:autocomplete="current-password"
                attr:placeholder="Enter your password"
                on:keydown=read_key
                on:keyup=read_key
                on:pointerdown=read_pointer
                on:focus=mark_focused
                on:blur=mark_blurred
            />
            <FieldDescription class="relative flex">
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <LineRow shows_warning=row.item presence=row.presence motion=line_motion />
                </For>
            </FieldDescription>
            <span class="sr-only" role="status">
                {move || status_of(shows_warning.get())}
            </span>
        </Field>
    }
}

/// One hint line, entering and leaving its place.
#[component]
fn LineRow(
    shows_warning: bool,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let class = cn(&[LINE, line_tone_of(shows_warning)]);
    view! {
        <span class=class style=move || presence.style() node_ref=presence.node()>
            {hint_line_of(shows_warning)}
        </span>
    }
}
