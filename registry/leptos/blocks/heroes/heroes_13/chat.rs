use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::visibility::use_document_visible;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::replay_button::ReplayButton;

use super::chat_parts::{AssistantTurn, Composer, EmptyThread, PersonMessage, Suggestions};
use super::chat_session::{
    ChatAction, ChatState, LOOP_AFTER_MS, Phase, Turn, initial, is_answering, last_turn_of,
    reducer, resting, script, tick_delay_of,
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

#[component]
fn ThreadTurn(turn: Turn, state: Signal<ChatState>, is_active: Signal<bool>) -> impl IntoView {
    let id = turn.id;
    let exchange_id = turn.exchange_id;
    let phase = Signal::derive(move || state.with(|state| turn_phase_of(state, id)));
    let tools_shown =
        Signal::derive(move || state.with(|state| turn_tools_shown_of(state, id, exchange_id)));

    view! {
        <div class="flex flex-col gap-4">
            <PersonMessage text=turn.question />
            <AssistantTurn
                exchange_id=exchange_id
                phase=phase
                tools_shown=tools_shown
                is_active=is_active
            />
        </div>
    }
}

/// The sample conversation: it types and sends a question on its own, then
/// hands the thread to whoever clicks or types in it.
#[component]
pub fn Chat() -> impl IntoView {
    let session = use_session::<Div, _, _>(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let state = session.state;
    let act = session.act;
    let is_in_view = session.is_in_view;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let is_visible = use_document_visible();
    let should_reduce_motion = use_prefers_reduced_motion();
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let is_active = Signal::derive(move || {
        let in_view = is_in_view.get();
        in_view && is_visible.get()
    });
    let tick_key = Memo::new(move |_| {
        state.with(|state| (state.phase, state.tools_shown, tick_delay_of(state)))
    });
    let has_turns = move || state.with(|state| !state.turns.is_empty());
    let has_no_turns = move || !has_turns();
    let can_send = Signal::derive(move || {
        state.with(|state| {
            let is_idle_or_done = !is_answering(state.phase);
            let has_draft = !state.draft.trim().is_empty();
            is_idle_or_done && has_draft
        })
    });
    let can_replay = Signal::derive(move || {
        let is_handed_over = !is_autoplaying.get();
        let can_play_again = !should_reduce_motion.get();
        let has_ended = is_finished.get() && is_handed_over;
        has_ended && can_play_again
    });
    let message = Signal::derive(move || {
        let answer_line = state.with(answer_line_of);
        spoken_unless(is_autoplaying.get(), &answer_line).to_string()
    });
    let thread_class = move || cn(&[THREAD, mask_of(has_turns())]);
    let phase = Signal::derive(move || state.with(|state| state.phase));
    let draft = Signal::derive(move || state.with(|state| state.draft.clone()));
    let turns = move || state.with(|state| state.turns.clone());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let (_, _, delay) = tick_key.get();
        let active = is_active.get();
        let reduces_motion = should_reduce_motion.get();
        let Some(delay) = delay else {
            return;
        };
        if !active {
            return;
        }
        let wait = wait_of(delay, reduces_motion);
        let timer = start_timeout(move || act.run(ChatAction::Tick), wait);
        on_cleanup(move || timer.clear());
    });
    let ask = move |exchange_id: ExchangeId| {
        let question = exchange_of(exchange_id).prompt.to_string();
        act.run(ChatAction::Asked {
            exchange_id,
            question,
        });
    };

    view! {
        <section id=CHAT_ANCHOR class="px-4 py-16 sm:px-6 sm:py-24 lg:px-8">
            <div class="mx-auto flex max-w-2xl flex-col items-center gap-10">
                <div class="flex flex-col items-center gap-3 text-center">
                    <h2 class="text-2xl font-semibold text-balance sm:text-3xl">
                        {CHAT_SECTION.title}
                    </h2>
                    <p class="text-muted-foreground max-w-lg text-base text-pretty">
                        {CHAT_SECTION.description}
                    </p>
                </div>
                <div id="chat-card" node_ref=session.node_ref class=CARD>
                    <header class="flex flex-wrap items-center gap-x-2.5 gap-y-1 px-1 pt-1">
                        <MeshTile seed=ASSISTANT_NAME size=MeshTileSize::Lg />
                        <h3 class="text-sm font-medium">{ASSISTANT_NAME}</h3>
                        <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                            "Sample conversation"
                        </Badge>
                        <div class="ms-auto">
                            <ReplayButton
                                is_shown=can_replay
                                on_replay=move |_| session.restart.run(())
                                label="Replay the sample"
                            />
                        </div>
                    </header>
                    <div
                        node_ref=follow.scroller
                        on:scroll=move |_| follow.update_pinned()
                        class=thread_class
                    >
                        <div
                            node_ref=follow.content.node()
                            class="flex min-h-full flex-col gap-5 p-3 sm:p-4"
                        >
                            <Show when=has_no_turns>
                                <EmptyThread />
                            </Show>
                            <For each=turns key=|turn| turn.id let:turn>
                                <ThreadTurn turn=turn state=state is_active=is_active />
                            </For>
                        </div>
                    </div>
                    <Suggestions phase=phase on_ask=Callback::new(ask) />
                    <Composer
                        draft=draft
                        can_send=can_send
                        is_demonstrating=is_autoplaying
                        pressed=session.pressed
                        on_draft_change=Callback::new(move |text: String| {
                            act.run(ChatAction::Typed(text))
                        })
                        on_send=Callback::new(move |()| act.run(ChatAction::Sent))
                    />
                </div>
            </div>
            <LiveRegion message=message />
        </section>
    }
}
