use leptos::html::{Div, Span};
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

use super::parts::ring_geometry::{
    RingSpec, SoundRingSize, rest_style_of, ring_spec_of, ring_style_of, still_style_of,
};
use super::parts::use_play_while_seen::use_play_while_seen;
use super::parts::use_ring_motion::use_ring_motion;

const BAR: &str = "absolute bottom-1/2 left-1/2 origin-bottom rounded-full bg-current transition-[transform,opacity] duration-300 ease-(--ease-out-strong)";

const RING: &str = "text-primary relative inline-block shrink-0";

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const LISTEN: &str = "listen";

fn bar_style_of(index: usize, spec: RingSpec, shows_still: bool) -> String {
    if shows_still {
        return still_style_of(index, spec);
    }
    rest_style_of(index, spec)
}

fn hidden_of(is_named: bool) -> Option<&'static str> {
    if is_named {
        return None;
    }
    Some("true")
}

fn state_word_of(is_active: bool) -> &'static str {
    if is_active {
        return "Listening";
    }
    "Idle"
}

fn state_words() -> Vec<String> {
    vec!["Idle".to_string(), "Listening".to_string()]
}

/// A ring of bars whose peak turns round while it is active, faster as the
/// simulated voice gets louder. It rests while quiet, off screen and in a
/// hidden tab, and stands on one frame under reduced motion. With a
/// `label` it is an image for screen readers, else it is decorative.
#[component]
fn SoundRing(
    #[prop(into)] is_active: Signal<bool>,
    #[prop(optional)] size: SoundRingSize,
    #[prop(into, optional)] label: MaybeProp<String>,
) -> impl IntoView {
    let spec = ring_spec_of(size);
    let seen = use_play_while_seen::<Span>();
    let is_still = seen.is_still;
    let shows_still = Signal::derive(move || {
        let active = is_active.get();
        let still = is_still.get();
        active && still
    });
    use_ring_motion(seen.node_ref, spec, is_active, is_still, seen.is_on_screen);
    let role = move || label.get().map(|_| "img");
    let hidden = move || hidden_of(label.get().is_some());
    let bars = (0..spec.bars)
        .map(move |index| {
            view! {
                <span
                    data-bar=""
                    style=move || bar_style_of(index, spec, shows_still.get())
                    class=BAR
                ></span>
            }
        })
        .collect_view();
    view! {
        <span
            node_ref=seen.node_ref
            aria-hidden=hidden
            role=role
            aria-label=move || label.get()
            style=ring_style_of(spec)
            class=RING
        >
            {bars}
        </span>
    }
}

/// A voice indicator: a ring of bars whose peak turns while it listens,
/// shown alone, beside its state and inside a listen button.
#[component]
pub fn Voice05() -> impl IntoView {
    let is_active = RwSignal::new(true);
    let (pressed, press) = use_press::<&'static str>();
    let state_word = Signal::derive(move || state_word_of(is_active.get()).to_string());
    let toggle = move |_| is_active.update(|current| *current = !*current);
    let steps = vec![
        AutoplayStep::new(5200.0, move || press.run(LISTEN)),
        AutoplayStep::new(PRESS_LEAD, move || is_active.set(false)),
        AutoplayStep::new(2200.0, move || press.run(LISTEN)),
        AutoplayStep::new(PRESS_LEAD, move || is_active.set(true)),
        AutoplayStep::new(2600.0, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(600.0)
        .on_reset(move || is_active.set(true));
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    let message = Signal::derive(move || {
        let is_silent = autoplay.is_autoplaying.get();
        let word = state_word_of(is_active.get());
        spoken_unless(is_silent, word).to_string()
    });
    let button_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(LISTEN);
        cn(&["size-14 p-0", pressed_quiet_of(is_pressed)])
    });
    let pressed_text = move || is_active.get().to_string();
    view! {
        <div node_ref=autoplay.node_ref class="flex w-full max-w-[22rem] flex-col items-center gap-4">
            <div class="bg-card hairline-ring ring-border flex w-full flex-col items-center gap-6 rounded-xl px-4 py-6 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                <SoundRing size=SoundRingSize::Lg is_active=is_active label=state_word />
                <div class="flex w-full items-center justify-between gap-3">
                    <p class="flex min-w-0 items-center gap-2 text-[13px] font-medium">
                        <SoundRing size=SoundRingSize::Sm is_active=is_active />
                        <WordRoll text=state_word labels=state_words() />
                    </p>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        attr:aria-label="Listen"
                        attr:aria-pressed=pressed_text
                        on_click=toggle
                        class=button_class
                    >
                        <SoundRing size=SoundRingSize::Md is_active=is_active />
                    </Button>
                </div>
            </div>
            <LiveRegion message=message />
        </div>
    }
}
