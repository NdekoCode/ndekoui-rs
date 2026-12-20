//! One component playing through its states, as
//! `app/_home/states/state-tile.tsx` draws it. It plays while half of it is
//! on screen; picking a state holds it.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon};
use ndekoui_dioxus::time::now_ms;
use ndekoui_dioxus::use_prefers_reduced_motion;

use super::data::States;
use crate::components::answer::parts::in_view::use_in_view;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

const IN_VIEW_SHARE: f64 = 0.5;

/// How long a state holds. The line under the tile fills in the same time.
const HOLD_MS: u64 = 2600;

const HOLD_LINE: &str = "bg-primary h-px origin-left transition-transform duration-[2600ms] ease-linear starting:scale-x-0";

const TILE: &str = "bg-foreground/[0.025] flex min-w-0 flex-col gap-3 rounded-2xl p-3";

fn next_index_of(index: usize, total: usize) -> usize {
    let next = index + 1;
    next % total
}

fn play_label_of(is_playing: bool) -> &'static str {
    if is_playing {
        return "Hold this state";
    }
    "Play the states"
}

fn segments_of<State>(states: States<State>) -> Vec<Segment> {
    let segments = states.iter().map(|(_, label)| Segment::new(*label, *label));
    segments.collect()
}

#[component]
pub fn StateTile<State: Copy + PartialEq + 'static>(
    title: &'static str,
    name: &'static str,
    href: &'static str,
    states: States<State>,
    #[props(default)] class: &'static str,
    /// Draws the component from its state and from when that state began,
    /// for live clocks.
    picture: Callback<(State, f64), Element>,
) -> Element {
    // The page script finds the tile by its id.
    let tile_id = format!("state-tile-{name}");
    let is_in_view = use_in_view(format!("#{tile_id}"), IN_VIEW_SHARE);
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut index = use_signal(|| 0_usize);
    let mut entered_at = use_signal(|| 0.0_f64);
    let mut is_pinned = use_signal(|| false);
    let is_playing = use_memo(move || {
        let is_held = is_pinned() || should_reduce_motion();
        is_in_view() && !is_held
    });
    let mut enter = move |next: usize| {
        entered_at.set(now_ms());
        index.set(next);
    };
    use_cleanup_effect(move || {
        let current = index();
        if !is_playing() {
            return;
        }
        let enter_next = move || enter(next_index_of(current, states.len()));
        let timer = start_timeout(enter_next, HOLD_MS);
        on_cleanup(move || timer.clear());
    });
    let pick = move |picked: String| {
        let position = states.iter().position(|(_, label)| *label == picked);
        let Some(position) = position else {
            return;
        };
        is_pinned.set(true);
        enter(position);
    };
    let (state, label) = states[index()];
    let can_autoplay = !should_reduce_motion();
    let is_free = !is_pinned();
    // A new key at each state, so the line starts again from nothing.
    let held_index = is_playing().then_some(index());
    let hold_line = held_index.into_iter().map(|index| {
        rsx! {
            div { key: "{index}", class: HOLD_LINE }
        }
    });
    rsx! {
        article { id: tile_id, class: cn(&[TILE, class]),
            header { class: "flex items-baseline justify-between gap-3 px-1",
                a {
                    href,
                    class: "hover:text-primary-ink focus-visible:ring-ring/25 rounded-sm text-[13px] font-medium outline-none focus-visible:ring-[3px]",
                    "{title}"
                }
                span { class: "text-muted-foreground font-mono text-[11px]", "{name}" }
            }
            div { class: "flex min-h-72 flex-1 items-center justify-center px-1 py-2",
                div { inert: true, class: "w-full max-w-sm",
                    {picture.call((state, entered_at()))}
                }
            }
            div { class: "flex items-center gap-2",
                Segments {
                    value: label,
                    segments: segments_of(states),
                    on_value_change: pick,
                    label: "States of {title}",
                    class: "min-w-0 flex-1",
                    item_class: "flex-auto px-1 sm:flex-1 sm:px-2.5",
                }
                if can_autoplay {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: play_label_of(is_playing()),
                        aria_pressed: "{is_free}",
                        onclick: move |_| is_pinned.toggle(),
                        if is_playing() {
                            PauseIcon {}
                        } else {
                            PlayIcon {}
                        }
                    }
                }
            }
            div {
                aria_hidden: "true",
                class: "bg-foreground/[0.06] h-px overflow-hidden",
                {hold_line}
            }
        }
    }
}
