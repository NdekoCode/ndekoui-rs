pub mod data;
pub mod inbox_list;
pub mod reading_pane;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::replay_button::ReplayButton;

use self::data::{CONVERSATIONS, WRITER, conversation_of};
use self::inbox_list::InboxList;
use self::reading_pane::ReadingPane;
use self::session::{
    InboxAction, LOOP_AFTER_MS, SEND_MS, handled_count_of, initial, live_of, next_open_after,
    reducer, resting, script,
};

const PANE_HEADING: &str = "[data-pane-heading]";

const SEND: &str = "[data-send]";

const EDIT: &str = "[data-edit]";

const LIST: &str = "w-full @3xl:flex @3xl:w-80 @3xl:shrink-0";

const PANE: &str = "min-w-0 flex-1 @3xl:sticky @3xl:top-8 @3xl:flex @3xl:self-start";

/// Focuses what the selector finds in the block whose autoplay mark it
/// receives, once the page has drawn the change.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${mark}"] ${selector}`)?.focus();
});
"#;

/// Once the page has drawn the opened conversation, focuses its heading
/// when the row that opened it is out of the page: a narrow page hides the
/// list while a conversation is open.
const FOCUS_HEADING_IF_ROW_HIDDEN: &str = r#"
const [mark, id] = await dioxus.recv();
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
  const row = root?.querySelector(`[data-row="${id}"]`);
  const isRowHidden = row?.offsetParent === null;
  if (!isRowHidden) {
    return;
  }
  requestAnimationFrame(() => {
    root.querySelector("[data-pane-heading]")?.focus();
  });
});
"#;

/// Where `FOCUS_NEXT_STEP` takes the autoplay mark of the block.
const MARK_SLOT: &str = "__MARK__";

/// Sends the focus to what can be done next when Send, about to leave with
/// the draft, holds it: the next conversation, or else Reopen. It reads the
/// focus at once, before the page drops the button.
const FOCUS_NEXT_STEP: &str = r#"
const root = document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"]`);
const send = root?.querySelector("[data-send]");
if (send && send === document.activeElement) {
  requestAnimationFrame(() => {
    const next = root.querySelector("[data-next]");
    const reopen = root.querySelector("[data-reopen]");
    const target = next ?? reopen;
    target?.focus();
  });
}
"#;

/// Focuses the draft field once the page has drawn it, with the caret after
/// its last character.
const FOCUS_DRAFT_END: &str = r#"
const mark = await dioxus.recv();
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
  const field = root?.querySelector("[data-draft-field]");
  if (!field) {
    return;
  }
  const end = field.value.length;
  field.focus();
  field.setSelectionRange(end, end);
});
"#;

/// A narrow page shows the list until a conversation is opened. A wide one
/// shows both.
fn list_visibility_of(is_reading: bool) -> &'static str {
    if is_reading {
        return "hidden";
    }
    "flex"
}

fn pane_visibility_of(is_reading: bool) -> &'static str {
    if is_reading {
        return "flex";
    }
    "hidden"
}

fn row_selector_of(id: &str) -> String {
    format!("[data-row=\"{id}\"]")
}

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

fn focus_heading_if_row_hidden(mark: Option<String>, id: &str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_HEADING_IF_ROW_HIDDEN);
    let _ = script.send((mark, id));
}

fn focus_next_step(mark: Option<String>) {
    let Some(mark) = mark else {
        return;
    };
    let quoted_mark = format!("{mark:?}");
    let source = FOCUS_NEXT_STEP.replace(MARK_SLOT, &quoted_mark);
    let _ = document::eval(&source);
}

fn focus_draft_end(mark: Option<String>) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_DRAFT_END);
    let _ = script.send(mark);
}

/// An inbox an agent already sorted by topic and drafted a reply for: a
/// person opens a conversation, rewrites, edits or sends the draft, then
/// reopens it or moves on to the next one that waits.
#[component]
pub fn AiData03() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let selected_id = state.selected_id;
    let conversation = conversation_of(selected_id);
    let live = live_of(&state.live, selected_id);
    let handled = handled_count_of(&state);
    let handled_value = handled as f64;
    let next = next_open_after(&state, selected_id);
    let has_next = next.is_some();
    let is_selected_streaming = state.streaming_id == Some(selected_id);
    let reduces_motion = should_reduce_motion();
    let is_streaming = is_selected_streaming && !reduces_motion;
    let message = spoken_unless(is_autoplaying, &state.spoken);
    let can_replay = session.is_finished() && !is_autoplaying;
    let list_class = cn(&[LIST, list_visibility_of(state.is_reading)]);
    let pane_class = cn(&[PANE, pane_visibility_of(state.is_reading)]);
    let total = CONVERSATIONS.len();
    // On a narrow page the list leaves when a conversation opens and takes
    // the pressed row with it: the focus then goes to the heading of the
    // conversation. On a wide page the row keeps it.
    let open = move |id: &'static str| {
        session.act(InboxAction::Opened(id));
        focus_heading_if_row_hidden(session.mark(), id);
    };
    let back = move |_: ()| {
        session.act(InboxAction::Closed);
        let selector = row_selector_of(selected_id);
        focus_later(session.mark(), &selector);
    };
    // Send leaves with the draft once the reply is gone: a focus that sat
    // on it goes to what can be done next.
    let deliver = move |id: &'static str| {
        focus_next_step(session.mark());
        session.act(InboxAction::Delivered(id));
    };
    let send = move |_: ()| {
        session.act(InboxAction::SendPressed(selected_id));
        timeouts.schedule(move || deliver(selected_id), SEND_MS);
    };
    let edit = move |_: ()| {
        session.act(InboxAction::EditStarted(selected_id));
        focus_draft_end(session.mark());
    };
    let on_type = move |text: String| {
        let action = InboxAction::DraftTyped {
            id: selected_id,
            text,
        };
        session.act(action);
    };
    let save = move |_: ()| {
        session.act(InboxAction::EditSaved(selected_id));
        focus_later(session.mark(), EDIT);
    };
    let cancel = move |_: ()| {
        session.act(InboxAction::EditCancelled(selected_id));
        focus_later(session.mark(), EDIT);
    };
    let regenerate = move |_: ()| session.act(InboxAction::Regenerated(selected_id));
    let reopen = move |_: ()| {
        session.act(InboxAction::Reopened(selected_id));
        focus_later(session.mark(), SEND);
    };
    let open_next = move |_: ()| {
        let Some(conversation) = next else {
            return;
        };
        session.act(InboxAction::Opened(conversation.id));
        focus_later(session.mark(), PANE_HEADING);
    };
    // A reply on its way belongs to the round it was sent in.
    let replay = move |_: ()| {
        timeouts.clear_all();
        session.restart();
    };
    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "mx-auto flex max-w-6xl flex-col gap-5 p-4 @3xl:gap-6 @3xl:p-8",
                    header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                        div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                            h1 { class: "text-lg font-semibold text-balance", "Inbox" }
                            p { class: "text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs",
                                span { class: "flex items-center gap-1.5",
                                    MeshTile {
                                        seed: WRITER.name,
                                        size: MeshTileSize::Sm,
                                        color: series_color_of(WRITER.series),
                                    }
                                    "Sorted and drafted by {WRITER.name}"
                                }
                                Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                            }
                        }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: replay,
                            label: "Replay",
                        }
                        p { class: "flex items-baseline gap-1.5",
                            MotionNumber {
                                value: handled_value,
                                class: "text-2xl leading-8 font-semibold",
                            }
                            span { class: "text-muted-foreground text-xs tabular-nums",
                                "of {total} handled"
                            }
                        }
                    }
                    div { class: "flex gap-6",
                        div { class: list_class,
                            InboxList {
                                live: state.live.clone(),
                                selected_id,
                                pressed,
                                on_open: open,
                            }
                        }
                        // The pane is drawn again for each conversation, as
                        // the React item keys it by id; the list keeps its
                        // rows.
                        div { class: pane_class,
                            for id in [selected_id] {
                                ReadingPane {
                                    key: "{id}",
                                    conversation,
                                    live: live.clone(),
                                    is_streaming,
                                    has_next,
                                    pressed,
                                    on_back: back,
                                    on_send: send,
                                    on_edit: edit,
                                    on_type,
                                    on_save: save,
                                    on_cancel: cancel,
                                    on_regenerate: regenerate,
                                    on_reopen: reopen,
                                    on_next: open_next,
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
