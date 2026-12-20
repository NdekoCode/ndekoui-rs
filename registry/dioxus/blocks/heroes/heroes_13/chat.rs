use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::visibility::use_document_visible;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::replay_button::ReplayButton;

use super::chat_parts::{AssistantTurn, Composer, EmptyThread, PersonMessage, Suggestions};
use super::chat_session::{
    ChatAction, ChatState, LOOP_AFTER_MS, Phase, initial, is_answering, last_turn_of, reducer,
    resting, script, tick_delay_of,
};
use super::data::{ASSISTANT_NAME, CHAT_ANCHOR, CHAT_SECTION, ExchangeId, exchange_of};

const THREAD: &str = "bg-foreground/[0.03] flex h-80 flex-col overflow-y-auto overscroll-contain rounded-xl [scrollbar-width:thin] sm:h-96";

const THREAD_MASK: &str = "[mask-image:linear-gradient(to_bottom,transparent,black_1.75rem)]";

const CARD: &str = "bg-card hairline-ring ring-border flex w-full flex-col gap-3 rounded-2xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04),0_16px_40px_-20px_rgb(0_0_0/0.18)] sm:p-4";

fn mask_of(has_turns: bool) -> &'static str {
    if has_turns {
        return THREAD_MASK;
    }
    ""
}

/// Reduced motion moves the answer on at once.
fn wait_of(delay: u64, should_reduce_motion: bool) -> u64 {
    if should_reduce_motion {
        return 0;
    }
    delay
}

fn answer_line_of(state: &ChatState) -> String {
    let Some(turn) = last_turn_of(state) else {
        return String::new();
    };
    if state.phase != Phase::Done {
        return String::new();
    }
    exchange_of(turn.exchange_id).answer.to_string()
}

fn is_last_in(state: &ChatState, id: u32) -> bool {
    let last = last_turn_of(state);
    last.is_some_and(|turn| turn.id == id)
}

/// An earlier turn shows its answer whole: only the last one moves.
fn turn_phase_of(state: &ChatState, id: u32) -> Phase {
    if is_last_in(state, id) {
        return state.phase;
    }
    Phase::Done
}

fn turn_tools_shown_of(state: &ChatState, id: u32, exchange_id: ExchangeId) -> usize {
    if is_last_in(state, id) {
        return state.tools_shown;
    }
    exchange_of(exchange_id).tools.len()
}

fn tick_key_of(state: &ChatState) -> (Phase, usize, Option<u64>) {
    let delay = tick_delay_of(state);
    (state.phase, state.tools_shown, delay)
}

/// The sample conversation: it types and sends a question on its own, then
/// hands the thread to whoever clicks or types in it.
#[component]
pub fn Chat() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let state = use_memo(move || session.state());
    let is_autoplaying = use_memo(move || session.is_autoplaying());
    let is_finished = use_memo(move || session.is_finished());
    let pressed = use_memo(move || session.pressed());
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let is_active = use_memo(move || {
        let in_view = session.is_in_view();
        in_view && is_visible()
    });
    let tick_key = use_memo(move || tick_key_of(&state.read()));
    use_cleanup_effect(move || {
        let (_, _, delay) = tick_key();
        let active = is_active();
        let reduces_motion = should_reduce_motion();
        let Some(delay) = delay else {
            return;
        };
        if !active {
            return;
        }
        let wait = wait_of(delay, reduces_motion);
        let timer = start_timeout(move || session.act(ChatAction::Tick), wait);
        on_cleanup(move || timer.clear());
    });
    let current = state();
    let has_turns = !current.turns.is_empty();
    let is_idle_or_done = !is_answering(current.phase);
    let has_draft = !current.draft.trim().is_empty();
    let can_send = is_idle_or_done && has_draft;
    let is_handed_over = !is_autoplaying();
    let can_play_again = !should_reduce_motion();
    let has_ended = is_finished() && is_handed_over;
    let can_replay = has_ended && can_play_again;
    let answer_line = answer_line_of(&current);
    let message = spoken_unless(is_autoplaying(), &answer_line).to_string();
    let thread_class = cn(&[THREAD, mask_of(has_turns)]);
    let active = is_active();
    let ask = move |exchange_id: ExchangeId| {
        let question = exchange_of(exchange_id).prompt.to_string();
        session.act(ChatAction::Asked {
            exchange_id,
            question,
        });
    };

    rsx! {
        section { id: CHAT_ANCHOR, class: "px-4 py-16 sm:px-6 sm:py-24 lg:px-8",
            div { class: "mx-auto flex max-w-2xl flex-col items-center gap-10",
                div { class: "flex flex-col items-center gap-3 text-center",
                    h2 { class: "text-2xl font-semibold text-balance sm:text-3xl",
                        "{CHAT_SECTION.title}"
                    }
                    p { class: "text-muted-foreground max-w-lg text-base text-pretty",
                        "{CHAT_SECTION.description}"
                    }
                }
                div {
                    id: "chat-card",
                    "data-ndekoui-autoplay": session.mark(),
                    onmounted: move |event| session.on_mounted(event),
                    class: CARD,
                    header { class: "flex flex-wrap items-center gap-x-2.5 gap-y-1 px-1 pt-1",
                        MeshTile { seed: ASSISTANT_NAME, size: MeshTileSize::Lg }
                        h3 { class: "text-sm font-medium", "{ASSISTANT_NAME}" }
                        Badge {
                            variant: BadgeVariant::Secondary,
                            class: "text-muted-foreground",
                            "Sample conversation"
                        }
                        div { class: "ms-auto",
                            ReplayButton {
                                is_shown: can_replay,
                                on_replay: move |_| session.restart(),
                                label: "Replay the sample",
                            }
                        }
                    }
                    div {
                        onmounted: move |event| follow.on_mounted(event),
                        onscroll: move |event| follow.update_pinned(event),
                        class: thread_class,
                        div {
                            onresize: move |_| follow.follow(),
                            class: "flex min-h-full flex-col gap-5 p-3 sm:p-4",
                            if !has_turns {
                                EmptyThread {}
                            }
                            for turn in current.turns.iter() {
                                div {
                                    key: "{turn.id}",
                                    class: "flex flex-col gap-4",
                                    PersonMessage { text: turn.question.clone() }
                                    AssistantTurn {
                                        exchange_id: turn.exchange_id,
                                        phase: turn_phase_of(&current, turn.id),
                                        tools_shown: turn_tools_shown_of(&current, turn.id, turn.exchange_id),
                                        is_active: active,
                                    }
                                }
                            }
                        }
                    }
                    Suggestions { phase: current.phase, on_ask: ask }
                    Composer {
                        draft: current.draft.clone(),
                        can_send,
                        is_demonstrating: is_autoplaying(),
                        pressed: pressed(),
                        on_draft_change: move |text: String| session.act(ChatAction::Typed(text)),
                        on_send: move |_| session.act(ChatAction::Sent),
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
