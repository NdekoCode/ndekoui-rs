pub mod data;
pub mod inbox_list;
pub mod reading_pane;
pub mod session;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, HtmlTextAreaElement};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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
    InboxAction, InboxState, LOOP_AFTER_MS, SEND_MS, handled_count_of, initial, live_of,
    next_open_after, reducer, resting, script,
};

const PANE_HEADING: &str = "[data-pane-heading]";

const SEND: &str = "[data-send]";

const EDIT: &str = "[data-edit]";

const DRAFT_FIELD: &str = "[data-draft-field]";

const NEXT: &str = "[data-next]";

const REOPEN: &str = "[data-reopen]";

const LIST: &str = "w-full @3xl:flex @3xl:w-80 @3xl:shrink-0";

const PANE: &str = "min-w-0 flex-1 @3xl:sticky @3xl:top-8 @3xl:flex @3xl:self-start";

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

fn is_streaming_in(state: &InboxState) -> bool {
    state.streaming_id == Some(state.selected_id)
}

fn found_in(root: NodeRef<Div>, selector: &str) -> Option<HtmlElement> {
    let root = root.get_untracked()?;
    let found = root.query_selector(selector).ok()?;
    let target = found?;
    target.dyn_into::<HtmlElement>().ok()
}

/// Whether the element `selector` finds in the block holds the focus.
fn has_focus_in(root: NodeRef<Div>, selector: &str) -> bool {
    let Some(target) = found_in(root, selector) else {
        return false;
    };
    let active = document().active_element();
    let target_element: &Element = &target;
    active.as_ref() == Some(target_element)
}

fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(target) = found_in(root, selector) else {
        return;
    };
    let _ = target.focus();
}

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || focus_in(root, &selector));
}

/// Whether the row of `id` is out of the page: a narrow page hides the
/// list while a conversation is open.
fn is_row_hidden(root: NodeRef<Div>, id: &str) -> bool {
    let selector = row_selector_of(id);
    let Some(row) = found_in(root, &selector) else {
        return false;
    };
    let parent = row.offset_parent();
    parent.is_none()
}

/// Focuses what can be done once a reply is sent: the next conversation,
/// or else Reopen.
fn focus_what_comes_next(root: NodeRef<Div>) {
    request_animation_frame(move || {
        let next = found_in(root, NEXT);
        let target = next.or_else(|| found_in(root, REOPEN));
        let Some(target) = target else {
            return;
        };
        let _ = target.focus();
    });
}

/// Focuses the draft field with the caret after its last character.
fn focus_draft_end(root: NodeRef<Div>) {
    let Some(field) = found_in(root, DRAFT_FIELD) else {
        return;
    };
    let Ok(field) = field.dyn_into::<HtmlTextAreaElement>() else {
        return;
    };
    let value = field.value();
    let end = value.encode_utf16().count() as u32;
    let _ = field.focus();
    let _ = field.set_selection_range(end, end);
}

/// An inbox an agent already sorted by topic and drafted a reply for: a
/// person opens a conversation, rewrites, edits or sends the draft, then
/// reopens it or moves on to the next one that waits.
#[component]
pub fn AiData03() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let timeouts = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let selected_id = Memo::new(move |_| state.with(|current| current.selected_id));
    let is_reading = Memo::new(move |_| state.with(|current| current.is_reading));
    let live = Memo::new(move |_| state.with(|current| current.live.clone()));
    let handled = Signal::derive(move || {
        let count = state.with(handled_count_of);
        count as f64
    });
    let next = Memo::new(move |_| {
        let id = selected_id.get();
        state.with(|current| next_open_after(current, id))
    });
    let has_next = Signal::derive(move || next.with(Option::is_some));
    let is_streaming = Signal::derive(move || {
        let is_selected_streaming = state.with(is_streaming_in);
        let reduces_motion = should_reduce_motion.get();
        is_selected_streaming && !reduces_motion
    });
    let message = Signal::derive(move || {
        let spoken = state.with(|current| current.spoken.clone());
        let said = spoken_unless(is_autoplaying.get(), &spoken);
        said.to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let list_class = move || cn(&[LIST, list_visibility_of(is_reading.get())]);
    let pane_class = move || cn(&[PANE, pane_visibility_of(is_reading.get())]);
    let total = CONVERSATIONS.len();
    let total_line = format!("of {total} handled");
    // On a narrow page the list leaves when a conversation opens and takes
    // the pressed row with it: the focus then goes to the heading of the
    // conversation. On a wide page the row keeps it.
    let open = Callback::new(move |id: &'static str| {
        act.run(InboxAction::Opened(id));
        request_animation_frame(move || {
            if is_row_hidden(node_ref, id) {
                focus_later(node_ref, PANE_HEADING.to_string());
            }
        });
    });
    let back = Callback::new(move |()| {
        let id = selected_id.get_untracked();
        act.run(InboxAction::Closed);
        focus_later(node_ref, row_selector_of(id));
    });
    // Send leaves with the draft once the reply is gone: a focus that sat
    // on it goes to what can be done next.
    let deliver = move |id: &'static str| {
        let had_focus = has_focus_in(node_ref, SEND);
        act.run(InboxAction::Delivered(id));
        if had_focus {
            focus_what_comes_next(node_ref);
        }
    };
    let send = Callback::new(move |()| {
        let id = selected_id.get_untracked();
        act.run(InboxAction::SendPressed(id));
        timeouts.schedule(move || deliver(id), SEND_MS);
    });
    let edit = Callback::new(move |()| {
        let id = selected_id.get_untracked();
        act.run(InboxAction::EditStarted(id));
        request_animation_frame(move || focus_draft_end(node_ref));
    });
    let on_type = Callback::new(move |text: String| {
        let id = selected_id.get_untracked();
        act.run(InboxAction::DraftTyped { id, text });
    });
    let save = Callback::new(move |()| {
        let id = selected_id.get_untracked();
        act.run(InboxAction::EditSaved(id));
        focus_later(node_ref, EDIT.to_string());
    });
    let cancel = Callback::new(move |()| {
        let id = selected_id.get_untracked();
        act.run(InboxAction::EditCancelled(id));
        focus_later(node_ref, EDIT.to_string());
    });
    let regenerate = Callback::new(move |()| {
        let id = selected_id.get_untracked();
        act.run(InboxAction::Regenerated(id));
    });
    let reopen = Callback::new(move |()| {
        let id = selected_id.get_untracked();
        act.run(InboxAction::Reopened(id));
        focus_later(node_ref, SEND.to_string());
    });
    let open_next = Callback::new(move |()| {
        let Some(conversation) = next.get_untracked() else {
            return;
        };
        act.run(InboxAction::Opened(conversation.id));
        focus_later(node_ref, PANE_HEADING.to_string());
    });
    // A reply on its way belongs to the round it was sent in.
    let replay = Callback::new(move |()| {
        timeouts.clear_all();
        restart.run(());
    });
    // The pane is drawn again for each conversation, as the React item
    // keys it by id; the list keeps its rows.
    let pane = move || {
        let id = selected_id.get();
        let conversation = conversation_of(id);
        let pane_live = Memo::new(move |_| live.with(|all| live_of(all, id)));
        view! {
            <ReadingPane
                conversation=conversation
                live=pane_live
                is_streaming=is_streaming
                has_next=has_next
                pressed=pressed
                on_back=back
                on_send=send
                on_edit=edit
                on_type=on_type
                on_save=save
                on_cancel=cancel
                on_regenerate=regenerate
                on_reopen=reopen
                on_next=open_next
            />
        }
    };

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=node_ref
                class="bg-background text-foreground @container min-h-dvh w-full"
            >
                <div class="mx-auto flex max-w-6xl flex-col gap-5 p-4 @3xl:gap-6 @3xl:p-8">
                    <header class="flex flex-wrap items-center gap-x-3 gap-y-2">
                        <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                            <h1 class="text-lg font-semibold text-balance">"Inbox"</h1>
                            <p class="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
                                <span class="flex items-center gap-1.5">
                                    <MeshTile
                                        seed=WRITER.name
                                        size=MeshTileSize::Sm
                                        color=series_color_of(WRITER.series)
                                    />
                                    "Sorted and drafted by "
                                    {WRITER.name}
                                </span>
                                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                            </p>
                        </div>
                        <ReplayButton is_shown=can_replay on_replay=replay label="Replay" />
                        <p class="flex items-baseline gap-1.5">
                            <MotionNumber value=handled class="text-2xl leading-8 font-semibold" />
                            <span class="text-muted-foreground text-xs tabular-nums">{total_line}</span>
                        </p>
                    </header>
                    <div class="flex gap-6">
                        <div class=list_class>
                            <InboxList
                                live=live
                                selected_id=selected_id
                                pressed=pressed
                                on_open=open
                            />
                        </div>
                        <div class=pane_class>{pane}</div>
                    </div>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
