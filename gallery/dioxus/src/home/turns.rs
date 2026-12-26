use dioxus::prelude::*;
use ndekoui_dioxus::autoplay::AutoplayGateContext;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::use_prefers_reduced_motion;
use ndekoui_dioxus::visibility::use_document_visible;

use crate::components::answer::parts::in_view::use_in_view;
use crate::components::hooks::use_agent_run::ClockGateContext;
use crate::site::offscreen_pause::offscreen_attribute_of;

const IN_VIEW_SHARE: f64 = 0.15;

const REGION_SELECTOR: &str = "#home-turns";

const REGION_ID: &str = "home-turns";

const FIND_NEXT: &str = r#"
const [order, current] = await dioxus.recv();
const isShown = (name) => {
  const turn = document.querySelector(`[data-turn="${name}"]`);
  const width = turn?.parentElement?.clientWidth ?? 0;
  return width > 0;
};
const start = order.indexOf(current);
let next = start;
for (let step = 1; step <= order.length; step += 1) {
  const index = (start + step) % order.length;
  if (isShown(order[index])) {
    next = index;
    break;
  }
}
dioxus.send(next);
"#;

#[derive(Clone, Copy)]
struct Turns {
    active: Signal<&'static str>,
    held: Signal<Option<&'static str>>,
}

impl Turns {
    fn hold(mut self, name: &'static str) {
        self.held.set(Some(name));
    }

    fn release(mut self, name: &'static str) {
        let is_held_here = *self.held.peek() == Some(name);
        if is_held_here {
            self.held.set(None);
        }
    }

    fn is_turn_of(self, name: &'static str) -> bool {
        let Some(held) = (self.held)() else {
            return (self.active)() == name;
        };
        held == name
    }
}

async fn pass_on(order: &'static [&'static str], mut active: Signal<&'static str>) {
    let mut finder = document::eval(FIND_NEXT);
    let current = *active.peek();
    let _ = finder.send((order, current));
    let found = finder.recv::<usize>().await;
    let Ok(index) = found else {
        return;
    };
    active.set(order[index]);
}

#[component]
pub fn TurnTaking(
    order: &'static [&'static str],
    turn_ms: u64,
    class: &'static str,
    children: Element,
) -> Element {
    let is_in_view = use_in_view(REGION_SELECTOR.to_string(), IN_VIEW_SHARE);
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let active = use_signal(|| order[0]);
    let held = use_signal(|| None);
    let turns = use_context_provider(|| Turns { active, held });
    let is_rotating = use_memo(move || {
        let is_on_screen = is_in_view() && is_visible();
        let can_rotate = is_on_screen && !should_reduce_motion();
        let is_held = (turns.held)().is_some();
        can_rotate && !is_held
    });
    use_cleanup_effect(move || {
        let _ = active();
        if !is_rotating() {
            return;
        }
        let end_turn = move || {
            spawn(pass_on(order, active));
        };
        let timer = start_timeout(end_turn, turn_ms);
        on_cleanup(move || timer.clear());
    });
    rsx! {
        div { id: REGION_ID, class, {children} }
    }
}

#[component]
pub fn Turn(name: &'static str, children: Element) -> Element {
    let turns = use_context::<Turns>();
    let is_its_turn = use_memo(move || turns.is_turn_of(name));
    use_context_provider(|| AutoplayGateContext(is_its_turn.into()));
    use_context_provider(|| ClockGateContext(is_its_turn.into()));
    rsx! {
        div {
            "data-turn": name,
            class: "contents",
            "data-offscreen": offscreen_attribute_of(is_its_turn()),
            onpointerenter: move |_| turns.hold(name),
            onpointerleave: move |_| turns.release(name),
            onfocusin: move |_| turns.hold(name),
            onfocusout: move |_| turns.release(name),
            {children}
        }
    }
}
