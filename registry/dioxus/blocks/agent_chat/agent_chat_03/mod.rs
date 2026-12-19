pub mod cards;
pub mod data;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowUpIcon, FeatherIcon, LoaderIcon, PlayIcon};
use ndekoui_dioxus::motion::{
    EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;

use self::cards::{CanvasCard, CardStatus};
use self::data::{CARD_ORDER, CHECK_LABELS, CardId, FieldId, LIVE_LINE, PROMPT, READY_LINE};
use self::session::{CanvasAction, CanvasState, CheckStatus, Fields, GO_LIVE_MS, session};

const ASSISTANT_TILE: &str = "gem-plate inline-flex size-7 shrink-0 items-center justify-center rounded-lg [--gem:var(--primary)]";

const COMPOSER: &str = "bg-background hairline-ring ring-foreground/12 has-[textarea:focus-visible]:ring-ring/25 dark:bg-foreground/[0.04] dark:ring-foreground/15 flex items-end gap-2 rounded-2xl p-2 transition-[box-shadow] duration-150 has-[textarea:focus-visible]:ring-[3px]";

const TEXTAREA: &str = "placeholder:text-muted-foreground/75 min-h-12 flex-1 resize-none bg-transparent px-1.5 py-1 text-base leading-normal outline-none md:text-[13px]";

const CANVAS: &str = "bg-foreground/[0.03] flex min-w-0 flex-1 flex-col gap-3 rounded-[calc(var(--radius-2xl)-0.75rem)] p-3";

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const CLOSING_FADE: Transition = Transition::tween(0.2, EASE_IN_OUT);

/// The closing line fades in, and out when the next one replaces it.
const CLOSING: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: CLOSING_FADE,
    delay: 0.0,
    exit_transition: CLOSING_FADE,
    exit_delay: 0.0,
};

/// A check the assistant shows, known by its label.
#[derive(Clone, Copy, Debug, PartialEq)]
struct CheckItem {
    label: &'static str,
    status: CheckStatus,
}

/// A card on the canvas, known by its id.
#[derive(Clone, Copy, Debug, PartialEq)]
struct CardItem {
    card: CardId,
    status: CardStatus,
    is_locked: bool,
}

fn check_word_of(status: CheckStatus) -> &'static str {
    match status {
        CheckStatus::Upcoming => "Upcoming",
        CheckStatus::Running => "In progress",
        CheckStatus::Done => "Done",
    }
}

fn card_status_of(index: usize, cards_ready: usize, live: MorphState) -> CardStatus {
    let is_ready = index < cards_ready;
    if !is_ready {
        return CardStatus::Writing;
    }
    if live == MorphState::Done {
        return CardStatus::Live;
    }
    CardStatus::Draft
}

fn closing_line_of(cards_ready: usize, live: MorphState) -> Option<&'static str> {
    if live == MorphState::Done {
        return Some(LIVE_LINE);
    }
    if cards_ready == 3 {
        return Some(READY_LINE);
    }
    None
}

fn visible_checks_of(state: &CanvasState) -> Vec<CheckItem> {
    let pairs = CHECK_LABELS.into_iter().zip(state.checks);
    let items = pairs.map(|(label, status)| CheckItem { label, status });
    let visible = items.filter(|item| item.status != CheckStatus::Upcoming);
    visible.collect()
}

fn cards_of(state: &CanvasState) -> Vec<CardItem> {
    let is_locked = state.live != MorphState::Idle;
    let shown = CARD_ORDER.iter().take(state.cards_shown).enumerate();
    let cards = shown.map(|(index, card)| CardItem {
        card: *card,
        status: card_status_of(index, state.cards_ready, state.live),
        is_locked,
    });
    cards.collect()
}

fn key_of_check(item: &CheckItem) -> &'static str {
    item.label
}

fn key_of_card(item: &CardItem) -> CardId {
    item.card
}

fn key_of_line(line: &&'static str) -> &'static str {
    line
}

fn is_send_key(event: &KeyboardEvent) -> bool {
    let is_enter = event.key() == Key::Enter;
    let is_new_line = event.modifiers().shift();
    let is_composing = event.is_composing();
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

/// A spinner while the check runs, a drawn check once done.
#[component]
fn CheckGlyph(status: CheckStatus) -> Element {
    if status == CheckStatus::Done {
        return rsx! {
            DrawnCheck { entrance: DrawnCheckEntrance::Draw }
        };
    }
    rsx! {
        LoaderIcon { class: "text-primary-ink size-4 animate-spin" }
    }
}

/// A check the assistant ran, entering, at rest or leaving.
#[component]
fn CheckRow(item: CheckItem, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let word = check_word_of(item.status);

    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex h-8 items-center gap-2.5 text-[13px]",
                span { class: "flex size-[18px] shrink-0 items-center justify-center",
                    Swap { swap_key: word,
                        CheckGlyph { status: item.status }
                    }
                    span { class: "sr-only", "{word}" }
                }
                "{item.label}"
            }
        }
    }
}

/// A card's row on the canvas, opening in when the card is drafted.
#[component]
fn CardRow(
    item: CardItem,
    presence: PresenceRow,
    motion: PresenceMotion,
    is_active: bool,
    fields: Fields,
    on_edit: EventHandler<(FieldId, String)>,
) -> Element {
    let presence = use_row_presence(presence, motion);

    rsx! {
        li {
            class: "-mx-1 overflow-hidden px-1",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "py-1.5",
                CanvasCard {
                    card: item.card,
                    status: item.status,
                    is_active,
                    fields,
                    is_locked: item.is_locked,
                    on_edit,
                }
            }
        }
    }
}

/// What the assistant says once the cards are drafted, then once the rule
/// is live.
#[component]
fn ClosingLine(line: &'static str, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, CLOSING);

    rsx! {
        p {
            class: "text-sm leading-relaxed",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{line}"
        }
    }
}

/// An assistant beside a canvas: asked for an automation, it checks what it
/// needs and drafts the rule, the issue and the post as cards that can be
/// changed until the rule is run.
#[component]
pub fn AgentChat03() -> Element {
    let session = use_session(session());
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut is_field_mounted = use_signal(|| false);
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let is_in_view = session.is_in_view();
    let row_motion = row_presence_of(should_reduce_motion());
    let has_asked = state.ask.is_some();
    let ask = state.ask.clone().unwrap_or_default();
    let checks = visible_checks_of(&state);
    let cards = cards_of(&state);
    let closing_line = closing_line_of(state.cards_ready, state.live);
    let closing_lines: Vec<&'static str> = closing_line.into_iter().collect();
    let check_list = use_presence_list(&checks, key_of_check, PresenceMode::Sync);
    let card_list = use_presence_list(&cards, key_of_card, PresenceMode::Sync);
    let closing_list = use_presence_list(&closing_lines, key_of_line, PresenceMode::PopLayout);
    let check_rows = check_list.rows();
    let card_rows = card_list.rows();
    let closing_rows = closing_list.rows();
    let has_cards = state.cards_shown > 0;
    let is_drafted = state.cards_ready == 3;
    let announcement = closing_line.unwrap_or_default();
    let message = spoken_unless(is_autoplaying, announcement);
    let can_replay = session.is_finished() && !is_autoplaying;
    let is_send_pressed = pressed == Some("send");
    let send_class = pressed_solid_of(is_send_pressed);
    let is_run_pressed = pressed == Some("run");
    let run_class = pressed_solid_of(is_run_pressed);
    // The server leaves the empty field without a value, as React does;
    // once mounted, the field's value follows the draft.
    let shown_draft = is_field_mounted().then_some(state.draft.clone());
    let handle_keys = move |event: KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        session.act(CanvasAction::Sent);
    };
    let run_rule = move |_: MouseEvent| {
        session.act(CanvasAction::Run);
        let go_live = move || session.act(CanvasAction::Live);
        timeouts.schedule(go_live, u64::from(GO_LIVE_MS));
    };
    let edit = move |(id, text): (FieldId, String)| session.act(CanvasAction::Edited(id, text));
    let fill_prompt = move |_: MouseEvent| {
        let text = PROMPT.to_string();
        session.act(CanvasAction::Typed(text));
    };

    rsx! {
        ClockGate { is_active: is_in_view,
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full p-3 @3xl:p-6",
                div { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.02] mx-auto flex max-w-5xl flex-col rounded-2xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                    header { class: "flex h-12 items-center gap-2.5 px-3",
                        span { aria_hidden: "true", class: ASSISTANT_TILE,
                            FeatherIcon { class: "size-4" }
                        }
                        h2 { class: "text-sm font-medium", "Assistant" }
                        Badge { variant: BadgeVariant::Secondary, "Support automations" }
                        span { class: "ms-auto",
                            ReplayButton {
                                is_shown: can_replay,
                                on_replay: move |_| session.restart(),
                            }
                        }
                    }

                    div { class: "flex flex-col gap-3 p-3 pt-0 @3xl:min-h-[34rem] @3xl:flex-row",
                        section {
                            aria_label: "Conversation",
                            class: "flex min-w-0 flex-col gap-3 @3xl:w-80 @3xl:shrink-0",
                            div { class: "flex min-h-40 flex-1 flex-col gap-3 px-1 py-2",
                                if !has_asked {
                                    div { class: "m-auto flex max-w-xs flex-col items-center gap-3 text-center",
                                        p { class: "text-muted-foreground text-[13px]",
                                            "Say what should happen. The rule, the issue and the post are drafted on the canvas."
                                        }
                                        Button {
                                            r#type: "button",
                                            variant: ButtonVariant::Outline,
                                            onclick: fill_prompt,
                                            class: "h-auto max-w-full rounded-xl px-3 py-2 text-start whitespace-normal",
                                            "{PROMPT}"
                                        }
                                    }
                                }
                                if has_asked {
                                    p { class: "bg-foreground/[0.06] max-w-[90%] self-end rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed",
                                        "{ask}"
                                    }
                                }
                                ul {
                                    aria_label: "What the assistant did",
                                    class: "flex flex-col",
                                    for row in check_rows {
                                        CheckRow {
                                            key: "{row.key}",
                                            item: row.item,
                                            presence: row.presence,
                                            motion: row_motion,
                                        }
                                    }
                                }
                                for row in closing_rows {
                                    ClosingLine {
                                        key: "{row.key}",
                                        line: row.item,
                                        presence: row.presence,
                                    }
                                }
                            }

                            div { class: COMPOSER,
                                textarea {
                                    value: shown_draft,
                                    rows: "2",
                                    aria_label: "Message to the assistant",
                                    placeholder: "Say what should happen",
                                    oninput: move |event| session.act(CanvasAction::Typed(event.value())),
                                    onkeydown: handle_keys,
                                    onmounted: move |_| is_field_mounted.set(true),
                                    class: TEXTAREA,
                                }
                                Button {
                                    r#type: "button",
                                    size: ButtonSize::Icon,
                                    aria_label: "Send the message",
                                    disabled: has_asked,
                                    onclick: move |_| session.act(CanvasAction::Sent),
                                    class: send_class,
                                    ArrowUpIcon {}
                                }
                            }
                        }

                        section { aria_label: "Canvas", class: CANVAS,
                            if !has_cards {
                                p { class: "text-muted-foreground m-auto max-w-xs py-10 text-center text-[13px]",
                                    "The canvas is empty. What the assistant drafts is written here, card by card."
                                }
                            }
                            ul { class: "flex flex-col",
                                for row in card_rows {
                                    CardRow {
                                        key: "{row.key:?}",
                                        item: row.item,
                                        presence: row.presence,
                                        motion: row_motion,
                                        is_active: is_in_view,
                                        fields: state.fields.clone(),
                                        on_edit: edit,
                                    }
                                }
                            }
                            if is_drafted {
                                div { class: "mt-auto flex items-center justify-between gap-3 transition-opacity duration-300 starting:opacity-0",
                                    span { class: "text-muted-foreground text-xs",
                                        "Editable until the rule is live"
                                    }
                                    MorphButton {
                                        r#type: "button",
                                        state: state.live,
                                        labels: MorphLabels::new("Run it", "Going live", "Live"),
                                        idle_icon: rsx! {
                                            PlayIcon {}
                                        },
                                        onclick: run_rule,
                                        class: run_class,
                                    }
                                }
                            }
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
