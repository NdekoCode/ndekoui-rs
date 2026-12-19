pub mod cards;
pub mod data;
pub mod session;

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowUpIcon, FeatherIcon, LoaderIcon, PlayIcon};
use ndekoui_leptos::motion::{
    EASE_IN_OUT, PresenceList, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

fn check_glyph_of(status: CheckStatus) -> AnyView {
    if status == CheckStatus::Done {
        return view! { <DrawnCheck entrance=DrawnCheckEntrance::Draw /> }.into_any();
    }
    view! { <LoaderIcon class="text-primary-ink size-4 animate-spin" /> }.into_any()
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

fn closing_lines_of(state: &CanvasState) -> Vec<&'static str> {
    let line = closing_line_of(state.cards_ready, state.live);
    line.into_iter().collect()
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

/// The item of the row `key`: the latest while it is in the list, the last
/// one while it leaves.
fn item_in<K, T>(list: &PresenceList<K, T>, key: &K) -> Option<T>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
{
    let rows = list.rows();
    let row = rows.into_iter().find(|row| row.key == *key);
    row.map(|row| row.item)
}

fn is_send_key(event: &leptos::ev::KeyboardEvent) -> bool {
    let is_enter = event.key() == "Enter";
    let is_new_line = event.shift_key();
    let is_composing = event.is_composing();
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

/// A check the assistant ran: a spinner while it runs, a drawn check once
/// done.
#[component]
fn CheckRow(
    fallback: CheckItem,
    list: PresenceList<&'static str, CheckItem>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let status = Memo::new(move |_| {
        let item = item_in(&list, &fallback.label);
        let current = item.unwrap_or(fallback);
        current.status
    });
    let word = Signal::derive(move || check_word_of(status.get()).to_string());

    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex h-8 items-center gap-2.5 text-[13px]">
                <span class="flex size-[18px] shrink-0 items-center justify-center">
                    <Swap swap_key=word>{check_glyph_of(status.get_untracked())}</Swap>
                    <span class="sr-only">{word}</span>
                </span>
                {fallback.label}
            </div>
        </li>
    }
}

/// A card's row on the canvas, opening in when the card is drafted.
#[component]
fn CardRow(
    fallback: CardItem,
    list: PresenceList<CardId, CardItem>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    #[prop(into)] is_active: Signal<bool>,
    #[prop(into)] fields: Signal<Fields>,
    on_edit: Callback<(FieldId, String)>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let item = Memo::new(move |_| {
        let item = item_in(&list, &fallback.card);
        item.unwrap_or(fallback)
    });
    let status = Signal::derive(move || item.get().status);
    let is_locked = Signal::derive(move || item.get().is_locked);

    view! {
        <li class="-mx-1 overflow-hidden px-1" style=move || presence.style() node_ref=presence.node()>
            <div class="py-1.5">
                <CanvasCard
                    card=fallback.card
                    status=status
                    is_active=is_active
                    fields=fields
                    is_locked=is_locked
                    on_edit=on_edit
                />
            </div>
        </li>
    }
}

/// What the assistant says once the cards are drafted, then once the rule
/// is live.
#[component]
fn ClosingLine(line: &'static str, presence: PresenceRow) -> impl IntoView {
    let presence = use_row_presence(presence, CLOSING);

    view! {
        <p class="text-sm leading-relaxed" style=move || presence.style() node_ref=presence.node()>
            {line}
        </p>
    }
}

/// An assistant beside a canvas: asked for an automation, it checks what it
/// needs and drafts the rule, the issue and the post as cards that can be
/// changed until the rule is run.
#[component]
pub fn AgentChat03() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let is_in_view = session.is_in_view;
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let ask = Memo::new(move |_| state.with(|state| state.ask.clone()));
    let has_asked = Memo::new(move |_| ask.with(Option::is_some));
    let draft = Memo::new(move |_| state.with(|state| state.draft.clone()));
    let fields = Memo::new(move |_| state.with(|state| state.fields.clone()));
    let live = Memo::new(move |_| state.with(|state| state.live));
    let cards_shown = Memo::new(move |_| state.with(|state| state.cards_shown));
    let cards_ready = Memo::new(move |_| state.with(|state| state.cards_ready));
    let checks = Signal::derive(move || state.with(visible_checks_of));
    let cards = Signal::derive(move || state.with(cards_of));
    let closing_lines = Signal::derive(move || state.with(closing_lines_of));
    let check_list = use_presence_list(checks, key_of_check, PresenceMode::Sync);
    let card_list = use_presence_list(cards, key_of_card, PresenceMode::Sync);
    let closing_list = use_presence_list(closing_lines, key_of_line, PresenceMode::PopLayout);
    let has_cards = move || cards_shown.get() > 0;
    let is_drafted = move || cards_ready.get() == 3;
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let message = Signal::derive(move || {
        let line = closing_line_of(cards_ready.get(), live.get());
        let announcement = line.unwrap_or_default();
        spoken_unless(is_autoplaying.get(), announcement).to_string()
    });
    let send_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("send");
        pressed_solid_of(is_pressed).to_string()
    });
    let run_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("run");
        pressed_solid_of(is_pressed).to_string()
    });
    let send = move || act.run(CanvasAction::Sent);
    let handle_keys = move |event: leptos::ev::KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        send();
    };
    let change_draft = move |event: leptos::ev::Event| {
        let text = event_target_value(&event);
        act.run(CanvasAction::Typed(text));
    };
    let run_rule = move |_: leptos::ev::MouseEvent| {
        act.run(CanvasAction::Run);
        let go_live = move || act.run(CanvasAction::Live);
        timeouts.schedule(go_live, u64::from(GO_LIVE_MS));
    };
    let edit = Callback::new(move |(id, text): (FieldId, String)| {
        act.run(CanvasAction::Edited(id, text));
    });
    let fill_prompt = move |_: leptos::ev::MouseEvent| {
        let text = PROMPT.to_string();
        act.run(CanvasAction::Typed(text));
    };
    let ask_text = move || ask.get().unwrap_or_default();

    view! {
        <ClockGate is_active=is_in_view>
            <div
                node_ref=session.node_ref
                class="bg-background text-foreground @container min-h-dvh w-full p-3 @3xl:p-6"
            >
                <div class="bg-card hairline-ring ring-border dark:bg-foreground/[0.02] mx-auto flex max-w-5xl flex-col rounded-2xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                    <header class="flex h-12 items-center gap-2.5 px-3">
                        <span aria-hidden="true" class=ASSISTANT_TILE>
                            <FeatherIcon class="size-4" />
                        </span>
                        <h2 class="text-sm font-medium">"Assistant"</h2>
                        <Badge variant=BadgeVariant::Secondary>"Support automations"</Badge>
                        <span class="ms-auto">
                            <ReplayButton is_shown=can_replay on_replay=session.restart />
                        </span>
                    </header>

                    <div class="flex flex-col gap-3 p-3 pt-0 @3xl:min-h-[34rem] @3xl:flex-row">
                        <section
                            aria-label="Conversation"
                            class="flex min-w-0 flex-col gap-3 @3xl:w-80 @3xl:shrink-0"
                        >
                            <div class="flex min-h-40 flex-1 flex-col gap-3 px-1 py-2">
                                <Show when=move || !has_asked.get()>
                                    <div class="m-auto flex max-w-xs flex-col items-center gap-3 text-center">
                                        <p class="text-muted-foreground text-[13px]">
                                            "Say what should happen. The rule, the issue and the post are drafted on the canvas."
                                        </p>
                                        <Button
                                            r#type="button"
                                            variant=ButtonVariant::Outline
                                            on_click=fill_prompt
                                            class="h-auto max-w-full rounded-xl px-3 py-2 text-start whitespace-normal"
                                        >
                                            {PROMPT}
                                        </Button>
                                    </div>
                                </Show>
                                <Show when=move || has_asked.get()>
                                    <p class="bg-foreground/[0.06] max-w-[90%] self-end rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed">
                                        {ask_text}
                                    </p>
                                </Show>
                                <ul aria-label="What the assistant did" class="flex flex-col">
                                    <For each=move || check_list.rows() key=|row| row.key let:row>
                                        <CheckRow
                                            fallback=row.item
                                            list=check_list
                                            presence=row.presence
                                            motion=row_motion
                                        />
                                    </For>
                                </ul>
                                <For each=move || closing_list.rows() key=|row| row.key let:row>
                                    <ClosingLine line=row.item presence=row.presence />
                                </For>
                            </div>

                            <div class=COMPOSER>
                                <textarea
                                    prop:value=move || draft.get()
                                    rows="2"
                                    aria-label="Message to the assistant"
                                    placeholder="Say what should happen"
                                    on:input=change_draft
                                    on:keydown=handle_keys
                                    class=TEXTAREA
                                ></textarea>
                                <Button
                                    r#type="button"
                                    size=ButtonSize::Icon
                                    attr:aria-label="Send the message"
                                    disabled=has_asked
                                    on_click=move |_| send()
                                    class=send_class
                                >
                                    <ArrowUpIcon />
                                </Button>
                            </div>
                        </section>

                        <section aria-label="Canvas" class=CANVAS>
                            <Show when=move || !has_cards()>
                                <p class="text-muted-foreground m-auto max-w-xs py-10 text-center text-[13px]">
                                    "The canvas is empty. What the assistant drafts is written here, card by card."
                                </p>
                            </Show>
                            <ul class="flex flex-col">
                                <For each=move || card_list.rows() key=|row| row.key let:row>
                                    <CardRow
                                        fallback=row.item
                                        list=card_list
                                        presence=row.presence
                                        motion=row_motion
                                        is_active=is_in_view
                                        fields=fields
                                        on_edit=edit
                                    />
                                </For>
                            </ul>
                            <Show when=is_drafted>
                                <div class="mt-auto flex items-center justify-between gap-3 transition-opacity duration-300 starting:opacity-0">
                                    <span class="text-muted-foreground text-xs">
                                        "Editable until the rule is live"
                                    </span>
                                    <MorphButton
                                        r#type="button"
                                        state=live
                                        labels=MorphLabels::new("Run it", "Going live", "Live")
                                        idle_icon=|| view! { <PlayIcon /> }
                                        on_click=run_rule
                                        class=run_class
                                    />
                                </div>
                            </Show>
                        </section>
                    </div>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
