pub mod artifact_panel;
pub mod data;
pub mod session;
pub mod split;

use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowUpIcon, CodeIcon, FeatherIcon};

use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::artifact_panel::ArtifactPanel;
use self::data::{FILE_NAME, FIRST_REPLY, SECOND_REPLY};
use self::session::{APPLY_MS, ArtifactAction, Stage, can_send_at, session};
use self::split::{DEFAULT_SPLIT, ResizeHandle, split_value_of};

const ASSISTANT_TILE: &str = "gem-plate inline-flex size-7 shrink-0 items-center justify-center rounded-lg [--gem:var(--primary)]";

const VERSION_CARD: &str = "bg-card hairline-ring hover:bg-foreground/[0.03] focus-visible:ring-ring dark:bg-foreground/[0.04] flex h-11 w-fit max-w-full cursor-pointer items-center gap-2.5 rounded-xl ps-2 pe-3 text-start shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[background-color,box-shadow] duration-150 outline-none focus-visible:ring-2 active:scale-[0.97]";

const COMPOSER: &str = "bg-card hairline-ring ring-foreground/12 has-[textarea:focus-visible]:ring-ring/25 dark:bg-foreground/[0.04] dark:ring-foreground/15 flex items-end gap-2 rounded-2xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[box-shadow] duration-150 has-[textarea:focus-visible]:ring-[3px]";

const TEXTAREA: &str = "placeholder:text-muted-foreground/75 min-h-12 flex-1 resize-none bg-transparent px-1.5 py-1 text-base leading-normal outline-none md:text-[13px]";

const ARTIFACT_ASIDE: &str = "bg-card hairline-ring ring-border hidden min-w-0 flex-1 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:flex";

fn placeholder_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Idle => "Ask for a section of your page",
        Stage::Written => "Ask for a change",
        Stage::Revised => "Replay to run the demonstration again",
        _ => "The assistant is writing",
    }
}

fn announcement_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Written => "The first version is ready in the artifact.",
        Stage::Revised => "The second version is ready. Changes shows what moved.",
        _ => "",
    }
}

fn is_send_key(event: &KeyboardEvent) -> bool {
    let is_enter = event.key() == Key::Enter;
    let is_new_line = event.modifiers().shift();
    let is_composing = event.is_composing();
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

fn current_card_of(is_current: bool) -> &'static str {
    if is_current {
        return "ring-primary/50";
    }
    "ring-foreground/12"
}

fn assistant_tile() -> Element {
    rsx! {
        span { aria_hidden: "true", class: ASSISTANT_TILE,
            FeatherIcon { class: "size-4" }
        }
    }
}

/// A message the person sent.
#[component]
fn PersonMessage(text: String) -> Element {
    rsx! {
        p { class: "bg-foreground/[0.06] max-w-[85%] self-end rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed",
            "{text}"
        }
    }
}

/// What the assistant is doing while it writes.
#[component]
fn WorkingLine(word: String) -> Element {
    rsx! {
        p { class: "text-muted-foreground flex h-7 items-center gap-2 text-[13px]",
            span {
                aria_hidden: "true",
                class: "bg-primary size-1.5 animate-pulse rounded-full",
            }
            "{word}"
        }
    }
}

/// The version a reply wrote, which opens it in the artifact.
#[component]
fn VersionCard(version: u8, is_current: bool, on_open: EventHandler<u8>) -> Element {
    let classes = cn(&[VERSION_CARD, current_card_of(is_current)]);

    rsx! {
        button {
            r#type: "button",
            aria_pressed: "{is_current}",
            onclick: move |_| on_open.call(version),
            class: classes,
            span {
                aria_hidden: "true",
                class: "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md",
                CodeIcon { class: "size-3.5" }
            }
            span { class: "flex min-w-0 flex-col leading-tight",
                span { class: "truncate font-mono text-xs font-medium", "{FILE_NAME}" }
                span { class: "text-muted-foreground text-xs", "Version {version}" }
            }
        }
    }
}

/// The assistant's turn: what it is doing, then its reply and the version
/// it wrote.
#[component]
fn Reply(
    is_working: bool,
    #[props(into)] working_word: String,
    text: &'static str,
    version: u8,
    current_version: u8,
    on_open: EventHandler<u8>,
) -> Element {
    let is_current = version == current_version;

    rsx! {
        div { class: "flex items-start gap-2.5",
            {assistant_tile()}
            if is_working {
                WorkingLine { word: working_word }
            } else {
                div { class: "flex min-w-0 flex-1 flex-col gap-2.5 pt-1",
                    p { class: "text-sm leading-relaxed transition-opacity duration-300 starting:opacity-0",
                        "{text}"
                    }
                    VersionCard { version, is_current, on_open }
                }
            }
        }
    }
}

/// A chat beside the artifact it writes: a first version streams into the
/// panel, a revision follows, its changes show and a version is applied.
/// On a narrow piece the artifact opens in a sheet under the chat.
#[component]
pub fn AgentChat02() -> Element {
    let session = use_session(session());
    let timeouts = use_timeouts();
    let mut split = use_signal(|| DEFAULT_SPLIT);
    let mut dragged_split = use_signal(|| None::<f64>);
    let mut layout = use_signal(|| None::<Rc<MountedData>>);
    let mut is_field_mounted = use_signal(|| false);
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let is_in_view = session.is_in_view();
    let stage = state.stage;
    let first_ask = state.asks.first().cloned();
    let second_ask = state.asks.get(1).cloned();
    let can_send = can_send_at(stage);
    let can_replay = session.is_finished() && !is_autoplaying;
    let announcement = announcement_of(stage);
    let message = spoken_unless(is_autoplaying, announcement);
    let current_split = split();
    let shown_split = dragged_split().unwrap_or(current_split);
    let split_style = format!("--split:{}", split_value_of(shown_split));
    let is_send_pressed = pressed == Some("send");
    let send_class = pressed_solid_of(is_send_pressed);
    // The server leaves the empty field without a value, as React does;
    // once mounted, the field's value follows the draft.
    let shown_draft = is_field_mounted().then_some(state.draft.clone());
    let handle_keys = move |event: KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        session.act(ArtifactAction::Sent);
    };
    let open_version = move |version: u8| {
        session.act(ArtifactAction::Version(version));
        session.act(ArtifactAction::Sheet(true));
    };
    let apply = move |_: ()| {
        session.act(ArtifactAction::Applying);
        let applied = move || session.act(ArtifactAction::Applied);
        timeouts.schedule(applied, u64::from(APPLY_MS));
    };
    let change_split = move |next: f64| {
        dragged_split.set(None);
        split.set(next);
    };
    let act = move |action: ArtifactAction| session.act(action);

    rsx! {
        ClockGate { is_active: is_in_view,
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container relative h-dvh min-h-[36rem] w-full overflow-hidden",
                div {
                    onmounted: move |event| layout.set(Some(event.data())),
                    style: split_style,
                    class: "mx-auto flex h-full max-w-6xl p-3 @3xl:p-4",
                    section {
                        aria_label: "Conversation",
                        class: "flex w-full min-w-0 shrink-0 flex-col gap-3 @3xl:w-(--split)",
                        header { class: "flex h-9 shrink-0 items-center gap-2.5",
                            {assistant_tile()}
                            div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                                h2 { class: "truncate text-sm font-medium", "Tallis landing page" }
                                span { class: "text-muted-foreground text-xs", "Assistant" }
                            }
                            ReplayButton {
                                is_shown: can_replay,
                                on_replay: move |_| session.restart(),
                            }
                        }

                        div { class: "flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto py-2",
                            if stage == Stage::Idle {
                                p { class: "text-muted-foreground m-auto max-w-xs text-center text-[13px]",
                                    "Ask for a section. The code is written in the artifact, where you can compare versions and apply one."
                                }
                            }
                            if let Some(text) = first_ask {
                                PersonMessage { text }
                            }
                            if stage >= Stage::Writing {
                                Reply {
                                    is_working: stage == Stage::Writing,
                                    working_word: format!("Writing {FILE_NAME}"),
                                    text: FIRST_REPLY,
                                    version: 1,
                                    current_version: state.version,
                                    on_open: open_version,
                                }
                            }
                            if let Some(text) = second_ask {
                                PersonMessage { text }
                            }
                            if stage >= Stage::Revising {
                                Reply {
                                    is_working: stage == Stage::Revising,
                                    working_word: "Revising two places",
                                    text: SECOND_REPLY,
                                    version: 2,
                                    current_version: state.version,
                                    on_open: open_version,
                                }
                            }
                        }

                        div { class: COMPOSER,
                            textarea {
                                value: shown_draft,
                                rows: "2",
                                aria_label: "Message to the assistant",
                                placeholder: placeholder_of(stage),
                                oninput: move |event| session.act(ArtifactAction::Typed(event.value())),
                                onkeydown: handle_keys,
                                onmounted: move |_| is_field_mounted.set(true),
                                class: TEXTAREA,
                            }
                            Button {
                                r#type: "button",
                                size: ButtonSize::Icon,
                                aria_label: "Send the message",
                                disabled: !can_send,
                                onclick: move |_| session.act(ArtifactAction::Sent),
                                class: send_class,
                                ArrowUpIcon {}
                            }
                        }
                    }

                    ResizeHandle {
                        split: current_split,
                        container: layout,
                        on_drag: move |next| dragged_split.set(Some(next)),
                        on_split_change: change_split,
                    }

                    aside { aria_label: "Artifact", class: ARTIFACT_ASIDE,
                        ArtifactPanel {
                            state: state.clone(),
                            pressed,
                            is_active: is_in_view,
                            on_action: act,
                            on_apply: apply,
                            class: "w-full",
                        }
                    }
                }

                InlineSheet {
                    label: "Artifact",
                    close_label: "Close the artifact",
                    side: InlineSheetSide::Bottom,
                    closer: InlineSheetCloser::Grip,
                    is_modal: false,
                    is_open: state.is_sheet_open,
                    on_close: move |_| session.act(ArtifactAction::Sheet(false)),
                    class: "z-10 @3xl:hidden",
                    panel_class: "h-[78%] px-4 pb-4",
                    ArtifactPanel {
                        state: state.clone(),
                        pressed,
                        is_active: is_in_view,
                        on_action: act,
                        on_apply: apply,
                        class: "flex-1",
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
