//! Lets the pieces of a section play one at a time instead of all at once,
//! as `app/_home/ai-kit/turns.tsx` does: demonstrations running together
//! cost the main thread far more than one, and draw the eye everywhere at
//! once. The piece under the pointer or the keyboard keeps playing for as
//! long as it is held.

use std::time::Duration;

use leptos::context::Provider;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::autoplay::AutoplayGateContext;
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::{use_document_visible, use_in_view};

use crate::components::hooks::use_agent_run::ClockGateContext;
use crate::site::offscreen_pause::offscreen_attribute_of;

const IN_VIEW_SHARE: f64 = 0.15;

#[derive(Clone, Copy)]
struct Turns {
    active: RwSignal<&'static str>,
    held: RwSignal<Option<&'static str>>,
}

impl Turns {
    fn hold(self, name: &'static str) {
        self.held.set(Some(name));
    }

    fn release(self, name: &'static str) {
        let is_held_here = self.held.get_untracked() == Some(name);
        if is_held_here {
            self.held.set(None);
        }
    }

    fn is_turn_of(self, name: &'static str) -> bool {
        let Some(held) = self.held.get() else {
            return self.active.get() == name;
        };
        held == name
    }
}

/// A tile hidden at this width (a phone shows fewer) has no box, so its turn
/// is skipped. The turn's own element draws no box: its parent does.
fn is_shown(name: &str) -> bool {
    let selector = format!("[data-turn=\"{name}\"]");
    let turn = document().query_selector(&selector).ok().flatten();
    let stage = turn.and_then(|turn| turn.parent_element());
    let Some(stage) = stage else {
        return false;
    };
    stage.client_width() > 0
}

fn next_shown_of(order: &[&'static str], current: &'static str) -> &'static str {
    let position = order.iter().position(|name| *name == current);
    let start = position.unwrap_or_default();
    for step in 1..=order.len() {
        let index = (start + step) % order.len();
        let name = order[index];
        if is_shown(name) {
            return name;
        }
    }
    current
}

#[component]
pub fn TurnTaking(
    /// The pieces that play a demonstration, in the order they take their
    /// turn.
    order: &'static [&'static str],
    turn_ms: u64,
    class: &'static str,
    children: Children,
) -> impl IntoView {
    let region = NodeRef::<Div>::new();
    let is_in_view = use_in_view(region, IN_VIEW_SHARE);
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let turns = Turns {
        active: RwSignal::new(order[0]),
        held: RwSignal::new(None),
    };
    let is_rotating = Memo::new(move |_| {
        let is_on_screen = is_in_view.get() && is_visible.get();
        let can_rotate = is_on_screen && !should_reduce_motion.get();
        let is_held = turns.held.get().is_some();
        can_rotate && !is_held
    });
    Effect::new(move |_| {
        let current = turns.active.get();
        if !is_rotating.get() {
            return;
        }
        let pass_on = move || turns.active.set(next_shown_of(order, current));
        let turn_time = Duration::from_millis(turn_ms);
        let timer = set_timeout_with_handle(pass_on, turn_time).ok();
        on_cleanup(move || {
            if let Some(timer) = timer {
                timer.clear();
            }
        });
    });
    view! {
        <Provider value=turns>
            <div node_ref=region class=class>
                {children()}
            </div>
        </Provider>
    }
}

/// Opens the gates of one piece while it is its turn: its demonstration
/// steps, its clocks, and its CSS loops, which hold where they are the rest
/// of the time.
#[component]
pub fn Turn(name: &'static str, children: Children) -> impl IntoView {
    let turns = expect_context::<Turns>();
    let is_its_turn = Memo::new(move |_| turns.is_turn_of(name));
    let gate = Signal::from(is_its_turn);
    let offscreen = move || offscreen_attribute_of(is_its_turn.get());
    // Focus moving inside the piece leaves and comes back in the same task,
    // so the piece stays held.
    view! {
        <Provider value=AutoplayGateContext(gate)>
            <Provider value=ClockGateContext(gate)>
                <div
                    data-turn=name
                    class="contents"
                    data-offscreen=offscreen
                    on:pointerenter=move |_| turns.hold(name)
                    on:pointerleave=move |_| turns.release(name)
                    on:focusin=move |_| turns.hold(name)
                    on:focusout=move |_| turns.release(name)
                >
                    {children()}
                </div>
            </Provider>
        </Provider>
    }
}
