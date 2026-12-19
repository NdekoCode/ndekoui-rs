pub mod composer;
pub mod data;
pub mod run_panel;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FeatherIcon, ListChecksIcon, XIcon};
use ndekoui_dioxus::motion::{PresenceMotion, use_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::hooks::use_session::use_session;
use crate::components::lib::agent_run::{RunSnapshot, pending_approvals_of};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::words::words_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::streamed_text::{StreamedWords, shown_count_of, use_revealed_count};

use self::composer::Composer;
use self::data::{
    ANSWER, CONVERSATION_TITLE, DENIED_LINE, FOLLOW_UP_REPLY, PERSON_NAME, PROMPT, SENT_LINE,
    SOURCES, Source,
};
use self::run_panel::{RunPanel, done_steps_of};
use self::session::{ChatAction, Phase, is_over, session};

const WORD_MS: u32 = 48;

const ASSISTANT_TILE: &str = "gem-plate inline-flex size-7 shrink-0 items-center justify-center rounded-lg [--gem:var(--primary)]";

const SOURCE_TILE: &str = "bg-foreground/[0.04] flex h-9 items-center gap-2 rounded-lg ps-1 pe-2.5 text-xs transition-[opacity,scale] duration-300 ease-(--ease-out-strong) starting:scale-90 starting:opacity-0";

const PERSON_BUBBLE: &str = "bg-foreground/[0.06] max-w-[85%] rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed";

const RUN_ASIDE: &str = "bg-card hairline-ring ring-border hidden w-80 shrink-0 overflow-y-auto rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:flex";

const SUGGESTION: &str = "h-auto max-w-full rounded-xl px-3 py-2 text-start whitespace-normal";

fn status_word_of(phase: Phase) -> Option<&'static str> {
    match phase {
        Phase::Thinking => Some("Thinking"),
        Phase::Reading => Some("Reading your sources"),
        Phase::Sending => Some("Sending the email"),
        _ => None,
    }
}

fn closing_line_of(phase: Phase) -> Option<&'static str> {
    match phase {
        Phase::Done => Some(SENT_LINE),
        Phase::Stopped => Some(DENIED_LINE),
        _ => None,
    }
}

fn announcement_of(phase: Phase) -> &'static str {
    if phase == Phase::Waiting {
        return "The assistant asks to send an email. Allow or deny it.";
    }
    closing_line_of(phase).unwrap_or_default()
}

/// The title of the approval the run waits on, if any.
fn approval_title_of(run: &RunSnapshot) -> Option<String> {
    let pending = pending_approvals_of(run);
    let first = pending.first()?;
    Some(first.title.clone())
}

/// The field sends before the first question and once the run is over.
fn can_send_in(has_asked: bool, phase: Phase) -> bool {
    let is_finished = is_over(phase);
    let is_running = has_asked && !is_finished;
    !is_running
}

fn shown_sources_of(shown: usize) -> Vec<&'static Source> {
    let sources = SOURCES.iter().take(shown);
    sources.collect()
}

fn numbered(texts: &[String]) -> Vec<(usize, String)> {
    let pairs = texts.iter().cloned().enumerate();
    pairs.collect()
}

fn assistant_tile() -> Element {
    rsx! {
        span { aria_hidden: "true", class: ASSISTANT_TILE,
            FeatherIcon { class: "size-4" }
        }
    }
}

/// Only this text draws again while the answer streams.
#[component]
fn StreamedAnswer(phase: Phase, is_active: bool) -> Element {
    let words = words_of(ANSWER);
    let total = words.len();
    let is_streaming = phase == Phase::Streaming;
    let is_running = is_streaming && is_active;
    let count = use_revealed_count(total, is_running, WORD_MS, 1);
    let shown = shown_count_of(is_streaming, count, total);

    rsx! {
        p { class: "text-sm leading-relaxed",
            StreamedWords { words, shown, keeps_place: false }
        }
    }
}

#[component]
fn StatusLine(word: String) -> Element {
    rsx! {
        p { class: "text-muted-foreground flex h-7 items-center gap-2 text-[13px]",
            span {
                aria_hidden: "true",
                class: "bg-primary size-1.5 animate-pulse rounded-full",
            }
            Swap { swap_key: word.clone(), "{word}" }
        }
    }
}

/// The sources read so far, each tile scaling in as it lands.
#[component]
fn SourceTiles(shown: usize) -> Element {
    let sources = shown_sources_of(shown);

    rsx! {
        ul { aria_label: "Sources read", class: "flex flex-wrap gap-1.5",
            for source in sources {
                li { key: "{source.id}", class: SOURCE_TILE,
                    BrandTile { brand: source.brand, size: BrandTileSize::Lg }
                    span { class: "flex flex-col leading-tight",
                        span { class: "font-medium", "{source.title}" }
                        span { class: "text-muted-foreground", "{source.product}" }
                    }
                }
            }
        }
    }
}

#[component]
fn PersonMessage(text: String) -> Element {
    rsx! {
        div { class: "flex items-end justify-end gap-2",
            p { class: PERSON_BUBBLE, "{text}" }
            Avatar {
                class: "hidden size-7 @md:inline-flex",
                seed: PERSON_NAME,
                role: "img",
                aria_label: PERSON_NAME,
            }
        }
    }
}

/// The assistant's turn: what it is doing, the sources it read, the
/// answer, then how the run ended. Mounted with the question, so the
/// first status shows at rest.
#[component]
fn AssistantTurn(
    phase: Phase,
    sources_shown: usize,
    is_active: bool,
    motion: PresenceMotion,
) -> Element {
    let status_word = status_word_of(phase);
    let closing_line = closing_line_of(phase);
    let status_presence = use_presence(status_word.is_some(), motion);
    let closing_presence = use_presence(closing_line.is_some(), motion);
    // A leaving line keeps the text it last showed.
    let mut kept_word = use_hook(|| CopyValue::new(String::new()));
    if let Some(word) = status_word {
        kept_word.set(word.to_string());
    }
    let mut kept_line = use_hook(|| CopyValue::new(String::new()));
    if let Some(line) = closing_line {
        kept_line.set(line.to_string());
    }
    let word = kept_word.cloned();
    let line = kept_line.cloned();
    let shows_answer = phase >= Phase::Streaming;

    rsx! {
        div { class: "flex items-start gap-2.5",
            {assistant_tile()}
            div { class: "flex min-w-0 flex-1 flex-col gap-3",
                if status_presence.is_mounted() {
                    div {
                        class: "overflow-hidden",
                        style: status_presence.style(),
                        "data-ndekoui-presence": status_presence.mark(),
                        onmounted: move |event| status_presence.on_mounted(event),
                        StatusLine { word }
                    }
                }
                SourceTiles { shown: sources_shown }
                if shows_answer {
                    StreamedAnswer { phase, is_active }
                }
                if closing_presence.is_mounted() {
                    p {
                        class: "overflow-hidden text-sm leading-relaxed",
                        style: closing_presence.style(),
                        "data-ndekoui-presence": closing_presence.mark(),
                        onmounted: move |event| closing_presence.on_mounted(event),
                        "{line}"
                    }
                }
            }
        }
    }
}

/// A conversation beside its run: the assistant reads three sources,
/// streams its answer and asks before it sends an email, in the place of
/// the field, while the plan, each tool call and the cost tick in the run
/// panel, a sheet in a narrow container. Clicking in the block lets the
/// person answer; Replay plays it again.
#[component]
pub fn AgentChat01() -> Element {
    let session = use_session(session());
    let follow = use_follow_bottom(FollowBottomOptions::default());
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut is_sheet_open = use_signal(|| false);
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let is_in_view = session.is_in_view();
    let pressed = session.pressed();
    let row_motion = row_presence_of(should_reduce_motion());
    let phase = state.phase;
    let sources_shown = state.sources_shown;
    let approval = approval_title_of(&state.run);
    let has_asked = state.question.is_some();
    let can_send = can_send_in(has_asked, phase);
    let done_steps = done_steps_of(&state.run);
    let total_steps = state.run.plan.len();
    let follow_count = state.follow_ups.len();
    let follow_ups = numbered(&state.follow_ups);
    let question = state.question.clone().unwrap_or_default();
    let can_replay = session.is_finished() && !is_autoplaying;
    let announcement = announcement_of(phase);
    let message = spoken_unless(is_autoplaying, announcement);
    let sheet_expanded = is_sheet_open().to_string();
    // Effects run once the page has the render, and never on the server.
    let follow_list = use_reactive((&phase, &sources_shown, &follow_count), move |_| {
        follow.follow();
    });
    use_effect(follow_list);

    rsx! {
        ClockGate { is_active: is_in_view,
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container relative h-dvh min-h-[36rem] w-full overflow-hidden",
                div { class: "mx-auto flex h-full max-w-6xl gap-3 p-3 @3xl:p-4",
                    section {
                        aria_label: "Conversation",
                        class: "flex min-w-0 flex-1 flex-col gap-3",
                        header { class: "flex h-9 shrink-0 items-center gap-2.5",
                            {assistant_tile()}
                            div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                                h2 { class: "truncate text-sm font-medium", "{CONVERSATION_TITLE}" }
                                span { class: "text-muted-foreground text-xs", "Assistant" }
                            }
                            ReplayButton {
                                is_shown: can_replay,
                                on_replay: move |_| session.restart(),
                            }
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                aria_expanded: sheet_expanded,
                                onclick: move |_| is_sheet_open.set(true),
                                class: "@3xl:hidden",
                                ListChecksIcon {}
                                "Run"
                                span { class: "text-muted-foreground tabular-nums",
                                    "{done_steps}/{total_steps}"
                                }
                            }
                        }

                        div {
                            onmounted: move |event| follow.on_mounted(event),
                            class: "flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto py-2",
                            if !has_asked {
                                div { class: "m-auto flex max-w-sm flex-col items-center gap-3 text-center",
                                    p { class: "text-muted-foreground text-[13px]",
                                        "Ask about your accounts. The assistant reads your tools and asks before it sends anything."
                                    }
                                    Button {
                                        r#type: "button",
                                        variant: ButtonVariant::Outline,
                                        onclick: move |_| {
                                            let text = PROMPT.to_string();
                                            session.act(ChatAction::Typed(text));
                                        },
                                        class: SUGGESTION,
                                        "{PROMPT}"
                                    }
                                }
                            }

                            if has_asked {
                                PersonMessage { text: question }
                                AssistantTurn {
                                    phase,
                                    sources_shown,
                                    is_active: is_in_view,
                                    motion: row_motion,
                                }
                            }

                            for (index, text) in follow_ups {
                                div {
                                    key: "{index}",
                                    class: "flex flex-col gap-4",
                                    PersonMessage { text }
                                    div { class: "flex items-start gap-2.5",
                                        {assistant_tile()}
                                        p { class: "pt-1 text-sm leading-relaxed",
                                            "{FOLLOW_UP_REPLY}"
                                        }
                                    }
                                }
                            }
                        }

                        Composer {
                            approval,
                            draft: state.draft.clone(),
                            can_send,
                            pressed,
                            on_draft_change: move |text: String| session.act(ChatAction::Typed(text)),
                            on_send: move |_| session.act(ChatAction::Sent),
                            on_decide: move |decision| session.act(ChatAction::Decided(decision)),
                        }
                    }

                    aside { aria_label: "Run", class: RUN_ASIDE,
                        RunPanel { run: state.run.clone(), class: "w-full" }
                    }

                    InlineSheet {
                        label: "Run",
                        close_label: "Close the run",
                        side: InlineSheetSide::Bottom,
                        closer: InlineSheetCloser::None,
                        is_modal: false,
                        is_open: is_sheet_open(),
                        on_close: move |_| is_sheet_open.set(false),
                        class: "z-10 @3xl:hidden",
                        panel_class: "max-h-[80%] gap-3 overflow-y-auto p-4",
                        div { class: "flex items-center justify-between",
                            h2 { class: "text-sm font-medium", "Run" }
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                aria_label: "Close the run",
                                onclick: move |_| is_sheet_open.set(false),
                                class: "text-muted-foreground",
                                XIcon {}
                            }
                        }
                        RunPanel { run: state.run.clone() }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
