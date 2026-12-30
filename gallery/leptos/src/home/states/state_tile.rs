use std::time::Duration;

use leptos::html::Article;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{PauseIcon, PlayIcon};
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::use_in_view;

use super::data::States;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::timer_ring::{TimerRing, TimerRingSize};
use crate::site::tray_style::TRAY_CELL;

const IN_VIEW_SHARE: f64 = 0.5;

const HOLD_MS: u64 = 2600;

const HOLD_SECONDS: f64 = HOLD_MS as f64 / 1000.0;

const TILE: &str = "flex flex-col gap-3 p-3.5";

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
pub fn StateTile<State, Picture, PictureView>(
    title: &'static str,
    name: &'static str,
    href: &'static str,
    states: States<State>,
    #[prop(optional)] class: &'static str,
    picture: Picture,
) -> impl IntoView
where
    State: Copy + Send + Sync + 'static,
    Picture: FnOnce(Signal<State>, Signal<f64>) -> PictureView,
    PictureView: IntoView + 'static,
{
    let tile = NodeRef::<Article>::new();
    let is_in_view = use_in_view(tile, IN_VIEW_SHARE);
    let should_reduce_motion = use_prefers_reduced_motion();
    let index = RwSignal::new(0_usize);
    let entered_at = RwSignal::new(0.0_f64);
    let is_pinned = RwSignal::new(false);
    let can_autoplay = move || !should_reduce_motion.get();
    let is_playing = Memo::new(move |_| {
        let is_free = !is_pinned.get();
        let can_play = is_free && can_autoplay();
        is_in_view.get() && can_play
    });
    let enter = move |next: usize| {
        entered_at.set(now_ms());
        index.set(next);
    };
    Effect::new(move |_| {
        let current = index.get();
        if !is_playing.get() {
            return;
        }
        let enter_next = move || enter(next_index_of(current, states.len()));
        let hold_time = Duration::from_millis(HOLD_MS);
        let timer = set_timeout_with_handle(enter_next, hold_time).ok();
        on_cleanup(move || {
            if let Some(timer) = timer {
                timer.clear();
            }
        });
    });
    let pick = move |picked: String| {
        let position = states.iter().position(|(_, label)| *label == picked);
        let Some(position) = position else {
            return;
        };
        is_pinned.set(true);
        enter(position);
    };
    let toggle_play = move |_| is_pinned.update(|is_pinned| *is_pinned = !*is_pinned);
    let state = Signal::derive(move || states[index.get()].0);
    let label = Signal::derive(move || states[index.get()].1.to_string());
    let play_label = move || play_label_of(is_playing.get());
    let is_pressed = move || {
        let is_free = !is_pinned.get();
        is_free.to_string()
    };
    let held_index = move || {
        let is_playing = is_playing.get();
        is_playing.then(|| index.get())
    };
    view! {
        <article node_ref=tile class=cn(&[TRAY_CELL, TILE, class])>
            <header class="flex items-baseline justify-between gap-3 px-1">
                <a
                    href=href
                    class="hover:text-primary-ink focus-visible:ring-ring/25 rounded-sm text-[13px] font-medium outline-none focus-visible:ring-[3px]"
                >
                    {title}
                </a>
                <span class="text-muted-foreground font-mono text-[11px]">{name}</span>
            </header>
            <div class="flex min-h-72 flex-1 items-center justify-center px-1 py-2">
                <div inert=true class="w-full max-w-sm">
                    {picture(state, entered_at.into())}
                </div>
            </div>
            <div class="flex items-center gap-2">
                <Segments
                    value=label
                    segments=segments_of(states)
                    on_value_change=pick
                    label=format!("States of {title}")
                    class="min-w-0 flex-1"
                    item_class="flex-auto px-1 sm:flex-1 sm:px-2.5"
                />
                <Show when=can_autoplay>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label=play_label
                        attr:aria-pressed=is_pressed
                        on_click=toggle_play
                        class="rounded-full"
                    >
                        <For
                            each=held_index
                            key=|index| *index
                            children=|_| {
                                view! {
                                    <TimerRing
                                        size=TimerRingSize::Around
                                        share=1.0
                                        from=0.0
                                        seconds=HOLD_SECONDS
                                        class="text-primary"
                                    />
                                }
                            }
                        />
                        <Show
                            when=move || is_playing.get()
                            fallback=|| {
                                view! {
                                    <TimerRing
                                        size=TimerRingSize::Around
                                        share=0.0
                                        class="text-primary"
                                    />
                                    <PlayIcon class="size-3" />
                                }
                            }
                        >
                            <PauseIcon class="size-3" />
                        </Show>
                    </Button>
                </Show>
            </div>
        </article>
    }
}
