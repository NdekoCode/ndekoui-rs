use leptos::attr::custom::custom_attribute;
use leptos::context::Provider;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::motion::date_from_change;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_timeouts::use_timeouts;

const STAGGER_MS: u64 = 60;

const SETTLE_MS: u64 = 400;

const FADE_MS: u64 = 200;

const HIDDEN_LOOK: &str = "opacity: 0; filter: blur(4px); transform: translateY(8px)";

const SETTLED_LOOK: &str = "opacity: 1; filter: none; transform: none";

const SETTLE_PROPERTIES: [&str; 3] = ["opacity", "transform", "filter"];

const FADE_PROPERTIES: [&str; 1] = ["opacity"];

const FADE_HIDDEN_LOOK: &str = "opacity: 0";

const FADE_SETTLED_LOOK: &str = "opacity: 1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Hidden,
    Settling,
    Settled,
}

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

fn moving_properties_of(fades: bool) -> &'static [&'static str] {
    if fades {
        return &FADE_PROPERTIES;
    }
    &SETTLE_PROPERTIES
}

fn remaining_wait_of(wait: u64, elapsed_ms: f64) -> u64 {
    let elapsed = elapsed_ms.max(0.0);
    let elapsed = elapsed.floor() as u64;
    wait.saturating_sub(elapsed)
}

fn settle_wait_of(delay_ms: u64, fades: bool) -> u64 {
    if fades {
        return delay_ms + FADE_MS;
    }
    delay_ms + SETTLE_MS
}

fn delay_of(place: u32) -> u64 {
    let place = u64::from(place);
    place * STAGGER_MS
}

#[derive(Clone, Copy)]
struct SettleGroup {
    has_shown: Signal<bool>,
    next_place: StoredValue<u32>,
}

impl SettleGroup {
    fn joined(self) -> u32 {
        let place = self.next_place.get_value();
        self.next_place.set_value(place + 1);
        place
    }
}

#[component]
pub fn Settle(
    #[prop(into)] is_shown: Signal<bool>,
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
        <div {..custom_attribute("class", classes)}>
            <Provider value=group>{children()}</Provider>
        </div>
    }
}

#[component]
pub fn SettleItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let group = use_context::<SettleGroup>();
    let joined = group.map(|group| (group, group.joined()));
    let fades = use_prefers_reduced_motion().get_untracked();
    let phase = RwSignal::new(Phase::Hidden);
    let node = NodeRef::<Div>::new();
    let timeouts = use_timeouts();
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
        let _ = element.offset_height();
        let delay_ms = delay_of(place);
        let settling = look_of(Phase::Settling, delay_ms, fades);
        let _ = element.set_attribute("style", &settling);
        let properties = moving_properties_of(fades);
        let elapsed_ms = date_from_change(&element, properties);
        phase.set(Phase::Settling);
        let full_wait = settle_wait_of(delay_ms, fades);
        let wait = remaining_wait_of(full_wait, elapsed_ms);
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
        <div {..custom_attribute("class", classes)} node_ref=node style=style>
            {children()}
        </div>
    }
}
