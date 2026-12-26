use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::motion::{date_look_from_change, use_moves_mark};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_timeouts::use_timeouts;

const STAGGER_MS: u64 = 60;

const SETTLE_MS: u64 = 400;

const FADE_MS: u64 = 200;

const HIDDEN_LOOK: &str = "opacity: 0; filter: blur(4px); transform: translateY(8px)";

const SETTLED_LOOK: &str = "opacity: 1; filter: none; transform: none; \
     transition-property: all; transition-duration: 0s; \
     transition-timing-function: ease; transition-delay: 0s";

const SETTLE_PROPERTIES: [&str; 3] = ["opacity", "transform", "filter"];

const FADE_PROPERTIES: [&str; 1] = ["opacity"];

const FADE_HIDDEN_LOOK: &str = "opacity: 0";

const FADE_SETTLED_LOOK: &str = "opacity: 1; transition-property: all; \
     transition-duration: 0s; transition-timing-function: ease; transition-delay: 0s";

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

fn mounted_mark_of(element: Signal<Option<Rc<MountedData>>>, mark: &str) -> Option<String> {
    let is_mounted = element.read().is_some();
    if !is_mounted {
        return None;
    }
    let value = mark.to_string();
    Some(value)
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

#[derive(Clone)]
struct SettleGroup {
    has_shown: Signal<bool>,
    next_place: Rc<Cell<u32>>,
}

impl SettleGroup {
    fn joined(&self) -> u32 {
        let place = self.next_place.get();
        self.next_place.set(place + 1);
        place
    }
}

#[component]
pub fn Settle(is_shown: bool, #[props(into)] class: Option<String>, children: Element) -> Element {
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

#[component]
pub fn SettleItem(#[props(into)] class: Option<String>, children: Element) -> Element {
    let group = try_use_context::<SettleGroup>();
    let has_shown = group.as_ref().map(|group| group.has_shown);
    let place = use_hook(|| group.as_ref().map(SettleGroup::joined));
    let delay_ms = place.map(delay_of);
    let should_reduce_motion = use_prefers_reduced_motion();
    let fades = use_hook(|| *should_reduce_motion.peek());
    let mut phase = use_signal(|| Phase::Hidden);
    let mut element = use_signal(|| None::<Rc<MountedData>>);
    let timeouts = use_timeouts();
    let has_started = use_hook(|| Rc::new(Cell::new(false)));
    let mark = use_moves_mark();
    let dating_mark = mark.clone();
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
        let is_mounted = mounted.is_some();
        if !is_mounted {
            return;
        }
        has_started.set(true);
        let full_wait = settle_wait_of(delay_ms, fades);
        let mark = dating_mark.clone();
        spawn(async move {
            let settling = look_of(Phase::Settling, delay_ms, fades);
            let properties = moving_properties_of(fades);
            let elapsed_ms = date_look_from_change(&mark, &settling, properties).await;
            phase.set(Phase::Settling);
            let wait = remaining_wait_of(full_wait, elapsed_ms);
            timeouts.schedule(move || phase.set(Phase::Settled), wait);
        });
    });
    let style = delay_ms.map(|delay_ms| look_of(phase(), delay_ms, fades));

    rsx! {
        div {
            class,
            style,
            "data-ndekoui-moves": mounted_mark_of(element, &mark),
            onmounted: move |event| element.set(Some(event.data())),
            {children}
        }
    }
}
