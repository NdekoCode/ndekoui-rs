//! The parts of a piece arrive in order the first time it is seen: each
//! sharpens and rises 8px, 60ms after the one before. With reduced motion
//! they only fade in.

use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_timeouts::use_timeouts;

/// The wait between two parts, in milliseconds, as `staggerChildren: 0.06`.
const STAGGER_MS: u64 = 60;

/// How long a part takes to settle, in milliseconds.
const SETTLE_MS: u64 = 400;

/// How long a part takes to fade in with reduced motion, in milliseconds.
const FADE_MS: u64 = 200;

/// A part before it settles: clear, blurred and 8px low, written in the
/// order motion's server render writes it.
const HIDDEN_LOOK: &str = "opacity: 0; filter: blur(4px); transform: translateY(8px)";

/// A part once it has settled, its filter dropped as
/// `transitionEnd: { filter: 'none' }` drops it.
const SETTLED_LOOK: &str = "opacity: 1; filter: none; transform: none";

/// A part before it fades in, with reduced motion.
const FADE_HIDDEN_LOOK: &str = "opacity: 0";

/// A part once it has faded in, with reduced motion.
const FADE_SETTLED_LOOK: &str = "opacity: 1";

/// Where a part stands in its entrance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Hidden,
    Settling,
    Settled,
}

/// The look of a part in `phase`, which waits `delay_ms` before it moves:
/// it sharpens and rises with `ease: [0.23, 1, 0.32, 1]` over 400ms, or
/// fades in over 200ms with reduced motion, eased out as motion eases a
/// transition that names none.
fn look_of(phase: Phase, delay_ms: u64, fades: bool) -> String {
    let look = match (phase, fades) {
        (Phase::Hidden, false) => HIDDEN_LOOK,
        (Phase::Hidden, true) => FADE_HIDDEN_LOOK,
        (Phase::Settled, false) => SETTLED_LOOK,
        (Phase::Settled, true) => FADE_SETTLED_LOOK,
        (Phase::Settling, false) => {
            return format!(
                "opacity: 1; filter: blur(0px); transform: none; \
                 transition-property: opacity, transform, filter; \
                 transition-duration: {SETTLE_MS}ms; \
                 transition-timing-function: cubic-bezier(0.23, 1, 0.32, 1); \
                 transition-delay: {delay_ms}ms"
            );
        }
        (Phase::Settling, true) => {
            return format!("opacity: 1; transition: opacity {FADE_MS}ms ease-out {delay_ms}ms");
        }
    };
    look.to_string()
}

/// How long a part waits and moves before it has settled, in milliseconds.
fn settle_wait_of(delay_ms: u64, fades: bool) -> u64 {
    if fades {
        return delay_ms + FADE_MS;
    }
    delay_ms + SETTLE_MS
}

/// How long the part in `place` waits for the ones before it, in
/// milliseconds.
fn delay_of(place: u32) -> u64 {
    let place = u64::from(place);
    place * STAGGER_MS
}

/// What a `Settle` tells its parts: whether it has been shown, and the
/// place of the next part to join it.
#[derive(Clone)]
struct SettleGroup {
    has_shown: Signal<bool>,
    next_place: Rc<Cell<u32>>,
}

impl SettleGroup {
    /// The place of a part that joins the group: the parts settle in the
    /// order they joined it, which is the order of the page.
    fn joined(&self) -> u32 {
        let place = self.next_place.get();
        self.next_place.set(place + 1);
        place
    }
}

/// Lets its `SettleItem`s arrive in order the first time `is_shown` is
/// true. The entrance plays once and never again.
#[component]
pub fn Settle(
    /// True once the piece is on screen. The entrance plays the first time
    /// and never again.
    is_shown: bool,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let mut has_shown = use_signal(|| is_shown);
    use_effect(use_reactive!(|is_shown| {
        let had_shown = *has_shown.peek();
        let is_first_show = is_shown && !had_shown;
        if is_first_show {
            has_shown.set(true);
        }
    }));
    use_context_provider(|| SettleGroup {
        has_shown,
        next_place: Rc::new(Cell::new(0)),
    });

    rsx! {
        div { class, {children} }
    }
}

/// A part of a `Settle`: it waits hidden, then sharpens and rises into
/// place after the parts before it. Outside a `Settle` it stays as it is.
#[component]
pub fn SettleItem(#[props(into)] class: Option<String>, children: Element) -> Element {
    let group = try_use_context::<SettleGroup>();
    let has_shown = group.as_ref().map(|group| group.has_shown);
    let place = use_hook(|| group.as_ref().map(SettleGroup::joined));
    let delay_ms = place.map(delay_of);
    let should_reduce_motion = use_prefers_reduced_motion();
    // The preference the page knows as the part joins: false while the page
    // is first drawn, as motion's variants are picked on the first render.
    let fades = use_hook(|| *should_reduce_motion.peek());
    let mut phase = use_signal(|| Phase::Hidden);
    let mut element = use_signal(|| None::<Rc<MountedData>>);
    let timeouts = use_timeouts();
    let has_started = use_hook(|| Rc::new(Cell::new(false)));
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let (Some(has_shown), Some(delay_ms)) = (has_shown, delay_ms) else {
            return;
        };
        let is_shown = has_shown();
        let mounted = element();
        let should_settle = is_shown && !has_started.get();
        if !should_settle {
            return;
        }
        let Some(mounted) = mounted else {
            return;
        };
        has_started.set(true);
        let wait = settle_wait_of(delay_ms, fades);
        spawn(async move {
            // Reading the element makes the page compute its hidden look, so
            // its next look moves from it.
            let _ = mounted.get_client_rect().await;
            phase.set(Phase::Settling);
            timeouts.schedule(move || phase.set(Phase::Settled), wait);
        });
    });
    let style = delay_ms.map(|delay_ms| look_of(phase(), delay_ms, fades));

    rsx! {
        div {
            class,
            style,
            onmounted: move |event| element.set(Some(event.data())),
            {children}
        }
    }
}
