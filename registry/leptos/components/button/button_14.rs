use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::LoaderIcon;
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::Button;

const SAVE_DURATION_MS: u64 = 1000;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SPINNER: &str = "absolute inset-0 flex items-center justify-center";

const LABEL_SHOWN: &str = "opacity:1;filter:blur(0px)";

const LABEL_HIDDEN: &str = "opacity:0;filter:blur(2px)";

const FADE_SHOWN: &str = "opacity:1";

const FADE_HIDDEN: &str = "opacity:0";

const SPINNER_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SPINNER_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SPINNER_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SPINNER_HIDDEN,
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

fn spinner_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SPINNER_VARIANTS
}

fn fade_look_of(is_saving: bool) -> &'static str {
    if is_saving {
        return FADE_HIDDEN;
    }
    FADE_SHOWN
}

fn label_look_of(is_saving: bool, should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return fade_look_of(is_saving);
    }
    if is_saving {
        return LABEL_HIDDEN;
    }
    LABEL_SHOWN
}

/// The label's look, then, once the page is live, the transition that
/// moves it there, as motion animates a changed `animate`.
fn label_style_of(is_saving: bool, should_reduce_motion: bool, is_live: bool) -> String {
    let look = label_look_of(is_saving, should_reduce_motion);
    if !is_live {
        return look.to_string();
    }
    let timing = SWAP_TRANSITION.css_timing();
    let opacity = timing.transition("opacity");
    let filter = timing.transition("filter");
    format!("{look};transition:{opacity}, {filter}")
}

/// A save button whose label blurs away behind a spinner while it saves.
#[component]
pub fn Button14() -> impl IntoView {
    let is_saving = RwSignal::new(false);
    let is_live = RwSignal::new(false);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| is_live.set(true));
    let should_reduce_motion = use_prefers_reduced_motion();
    let spinner_variants = Signal::derive(move || spinner_variants_of(should_reduce_motion.get()));
    let spinner = use_presence(is_saving, spinner_variants);
    Effect::new(move |_| {
        if !is_saving.get() {
            return;
        }
        let timeout = start_timeout(move || is_saving.set(false), SAVE_DURATION_MS);
        on_cleanup(move || timeout.clear());
    });
    let label_style =
        move || label_style_of(is_saving.get(), should_reduce_motion.get(), is_live.get());
    let start_saving = move |_event: ev::MouseEvent| is_saving.set(true);
    view! {
        <Button
            on_click=start_saving
            disabled=is_saving
            focusable_when_disabled=true
            class="data-disabled:opacity-100"
        >
            <span style=label_style>"Save changes"</span>
            <Show when=move || spinner.is_mounted()>
                <span class=SPINNER style=move || spinner.style() node_ref=spinner.node()>
                    <LoaderIcon class="animate-spin" />
                </span>
            </Show>
        </Button>
    }
}
