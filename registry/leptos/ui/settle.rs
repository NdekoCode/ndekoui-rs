//! The parts of a piece arrive in order the first time it is seen: each
//! sharpens and rises 8px, 60ms after the one before. With reduced motion
//! they only fade in.

use leptos::context::Provider;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::use_prefers_reduced_motion;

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
#[derive(Clone, Copy)]
struct SettleGroup {
    has_shown: Signal<bool>,
    next_place: StoredValue<u32>,
}

impl SettleGroup {
    /// The place of a part that joins the group: the parts settle in the
    /// order they joined it, which is the order of the page.
    fn joined(self) -> u32 {
        let place = self.next_place.get_value();
        self.next_place.set_value(place + 1);
        place
    }
}

/// Lets its `SettleItem`s arrive in order the first time `is_shown` is
/// true. The entrance plays once and never again.
#[component]
pub fn Settle(
    /// True once the piece is on screen. The entrance plays the first time
    /// and never again.
    #[prop(into)]
    is_shown: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let has_shown = Memo::new(move |previous: Option<&bool>| {
        let had_shown = previous.copied().unwrap_or_default();
        had_shown || is_shown.get()
    });
    let group = SettleGroup {
        has_shown: has_shown.into(),
        next_place: StoredValue::new(0),
    };

    let classes = move || class.get();

    view! {
        <div class=classes>
            <Provider value=group>{children()}</Provider>
        </div>
    }
}

/// A part of a `Settle`: it waits hidden, then sharpens and rises into
/// place after the parts before it. Outside a `Settle` it stays as it is.
#[component]
pub fn SettleItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let group = use_context::<SettleGroup>();
    let joined = group.map(|group| (group, group.joined()));
    // The preference the page knows as the part joins: false while the page
    // is first drawn, as motion's variants are picked on the first render.
    let fades = use_prefers_reduced_motion().get_untracked();
    let phase = RwSignal::new(Phase::Hidden);
    let node = NodeRef::<Div>::new();
    let timeouts = use_timeouts();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some((group, place)) = joined else {
            return;
        };
        let has_shown = group.has_shown.get();
        let Some(element) = node.get() else {
            return;
        };
        let is_waiting = phase.get_untracked() == Phase::Hidden;
        let should_settle = has_shown && is_waiting;
        if !should_settle {
            return;
        }
        // Reading the element makes the page compute its hidden look, so
        // its next look moves from it.
        let _ = element.offset_height();
        phase.set(Phase::Settling);
        let delay_ms = delay_of(place);
        let wait = settle_wait_of(delay_ms, fades);
        timeouts.schedule(move || phase.set(Phase::Settled), wait);
    });
    let style = move || {
        let (_, place) = joined?;
        let delay_ms = delay_of(place);
        let look = look_of(phase.get(), delay_ms, fades);
        Some(look)
    };

    let classes = move || class.get();

    view! {
        <div node_ref=node class=classes style=style>
            {children()}
        </div>
    }
}
