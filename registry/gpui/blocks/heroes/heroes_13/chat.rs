use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::frames::BoxProbe;
use ndekoui_gpui::html;
use ndekoui_gpui::paint::Edge;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::visibility::use_document_visible;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::replay_button::ReplayButton;

use super::abilities::section_title_look;
use super::chat_parts::{AssistantTurn, Composer, empty_thread, person_message, suggestions};
use super::chat_session::{
    ChatAction, ChatState, LOOP_AFTER_MS, Phase, initial, is_answering, last_turn_of, reducer,
    resting, script, tick_delay_of,
};
use super::data::{ASSISTANT_NAME, CHAT_ANCHOR, CHAT_SECTION, ExchangeId, exchange_of};
use super::hero::{section_look, section_name};

fn thread_look(has_turns: bool) -> Look {
    let thread = Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .h(rems(20.0))
        .flex_col()
        .overflow_y_scroll()
        .rounded(theme().radius_xl)
        .sm(|look| look.h(rems(24.0)));
    if has_turns {
        return thread.mask_fade(Edge::Top, relative(0.0), rems(1.75));
    }
    thread
}

fn card_look() -> Look {
    let contact = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04));
    let ground = BoxShadow::new(px(0.0), px(16.0), black().opacity(0.18));
    Look::new()
        .relative()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_2xl)
        .p_3()
        .shadow_css(&[
            contact.blur_radius(px(2.0)),
            ground.blur_radius(px(40.0)).spread_radius(px(-20.0)),
        ])
        .sm(|look| look.p_4())
}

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

fn intro() -> impl IntoElement {
    let description = Look::new()
        .text_color(theme().muted_foreground)
        .max_w(rems(32.0))
        .text_base()
        .line_height(rems(1.5));
    div()
        .look(
            Look::new()
                .flex()
                .flex_col()
                .items_center()
                .gap_3()
                .text_center(),
        )
        .child(
            div()
                .look(section_title_look())
                .role(Role::Heading)
                .child(CHAT_SECTION.title),
        )
        .child(div().look(description).child(CHAT_SECTION.description))
}

fn card_head(can_replay: bool, on_replay: impl Fn() + 'static) -> impl IntoElement {
    let head = Look::new()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x_2p5()
        .gap_y_1()
        .px_1()
        .pt_1();
    let name = Look::new()
        .text_sm()
        .line_height(rems(1.25))
        .font_weight(FontWeight::MEDIUM);
    div()
        .look(head)
        .child(MeshTile::new().seed(ASSISTANT_NAME).size(MeshTileSize::Lg))
        .child(div().look(name).role(Role::Heading).child(ASSISTANT_NAME))
        .child(
            Badge::new()
                .variant(BadgeVariant::Secondary)
                .look(Look::new().text_color(theme().muted_foreground))
                .child("Sample conversation"),
        )
        .child(
            div().look(Look::new().ml_auto()).child(
                ReplayButton::new()
                    .is_shown(can_replay)
                    .on_replay(move |()| on_replay())
                    .label("Replay the sample"),
            ),
        )
}

fn turns_of(state: &ChatState, is_active: bool) -> Vec<AnyElement> {
    let turns = state.turns.iter().map(|turn| {
        let phase = turn_phase_of(state, turn.id);
        let tools_shown = turn_tools_shown_of(state, turn.id, turn.exchange_id);
        let answer = AssistantTurn::new(turn.exchange_id, phase)
            .tools_shown(tools_shown)
            .is_active(is_active);
        div()
            .id(("turn", turn.id))
            .look(Look::new().flex().flex_col().gap_4())
            .child(person_message(&turn.question))
            .child(answer)
            .into_any_element()
    });
    turns.collect()
}

pub struct Chat {
    key: Key,
    place: BoxProbe,
    card_place: BoxProbe,
}

component!(Chat);

impl Chat {
    #[track_caller]
    pub fn new(place: BoxProbe, card_place: BoxProbe) -> Self {
        Self {
            key: Key::here(),
            place,
            card_place,
        }
    }
}

impl RenderOnce for Chat {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let is_visible = use_document_visible(window, cx);
        let should_reduce_motion = prefers_reduced_motion(cx);
        let follow = use_follow_bottom(window, cx, FollowBottomOptions::default());
        let is_active = use_memo(window, cx, {
            let session = session.clone();
            move || {
                let is_in_view = session.is_in_view();
                is_in_view && is_visible()
            }
        });
        let tick_key = use_memo(window, cx, {
            let session = session.clone();
            move || tick_key_of(&session.state())
        });
        use_cleanup_effect(window, cx, {
            let session = session.clone();
            move || {
                let (_, _, delay) = tick_key();
                let is_running = is_active();
                let Some(delay) = delay else {
                    return;
                };
                if !is_running {
                    return;
                }
                let session = session.clone();
                let wait = wait_of(delay, should_reduce_motion);
                let timer = start_timeout(move || session.act(ChatAction::Tick), wait);
                on_cleanup(move || timer.clear());
            }
        });
        let state = session.state();
        let phase = state.phase;
        let is_autoplaying = session.is_autoplaying();
        let has_turns = !state.turns.is_empty();
        let has_draft = !state.draft.trim().is_empty();
        let can_send = has_draft && !is_answering(phase);
        let has_ended = session.is_finished() && !is_autoplaying;
        let can_replay = has_ended && !should_reduce_motion;
        let answer_line = answer_line_of(&state);
        let message = spoken_unless(is_autoplaying, &answer_line).to_string();
        let replay = {
            let session = session.clone();
            move || session.restart()
        };
        let ask = {
            let session = session.clone();
            move |exchange_id: ExchangeId| {
                let question = exchange_of(exchange_id).prompt.to_string();
                session.act(ChatAction::Asked {
                    exchange_id,
                    question,
                });
            }
        };
        let change_draft = {
            let session = session.clone();
            move |text: String| session.act(ChatAction::Typed(text))
        };
        let send = {
            let session = session.clone();
            move |()| session.act(ChatAction::Sent)
        };
        let messages = Look::new()
            .relative()
            .flex()
            .min_h(relative(1.0))
            .flex_col()
            .gap_5()
            .p_3()
            .sm(|look| look.p_4());
        let thread = div()
            .id("thread")
            .look(thread_look(has_turns))
            .track_scroll(&follow.handle())
            .child(
                div()
                    .look(messages)
                    .when(!has_turns, |parent| parent.child(empty_thread()))
                    .children(turns_of(&state, is_active()))
                    .child(follow.probe()),
            );
        let card = div()
            .look(card_look())
            .child(card_head(can_replay, replay))
            .child(thread)
            .child(suggestions(phase, ask))
            .child(
                Composer::new(state.draft.clone(), change_draft, send)
                    .can_send(can_send)
                    .is_demonstrating(is_autoplaying)
                    .is_send_pressed(session.pressed() == Some("send")),
            )
            .child(self.card_place.probe())
            .child(session.probe());
        let column = Look::new()
            .mx_auto()
            .flex()
            .max_w(rems(42.0))
            .flex_col()
            .items_center()
            .gap_10();
        html::tag()
            .look(section_look())
            .data(section_name(CHAT_ANCHOR), true)
            .child(self.place.probe())
            .child(div().look(column).child(intro()).child(card))
            .child(LiveRegion::new().message(message))
    }
}
