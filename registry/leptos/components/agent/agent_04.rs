use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::{Element, EventTarget};
use ndekoui_leptos::icons::{CheckIcon, GripVerticalIcon, LoaderIcon, ShuffleIcon};
use ndekoui_leptos::json::JsonValue;
use ndekoui_leptos::motion::{
    DragDirection, DragElastic, DragOptions, PanInfo, Point, PresenceMode, PresenceMotion,
    PresenceRow, use_drag, use_presence_list, use_row_presence,
};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::lib::agent_run::{
    CallStatus, RunAgent, RunEvent, RunOutcome, RunSnapshot, RunStatus, Timespan, ToolCall,
    ToolCallPatch, series_color_of,
};
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::run_session::{RunBatch, apply_batch_at, batch_of, resting_of};
use crate::components::lib::words::count_of;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chip::Chip;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuTrigger,
};
use crate::components::ui::live_duration::{ClockGate, LiveDuration};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use super::parts::agent_tile::{AgentTile, AgentTileSize};
use super::parts::crew::{RUN_TITLE, coder, crew, planner, researcher, writer};

/// The task goes down the rail from one tile to the next: a box as tall as
/// the rail slides in from above with the task at its foot. One transition
/// on `translate`, played once when the hand-off starts.
const TASK_TRAVEL: &str = "absolute inset-0 transition-[translate] duration-[1100ms] ease-(--ease-in-out-strong) starting:-translate-y-full";

/// The tile that receives the task settles from a little larger, once.
const TILE_LANDING: &str = "starting:scale-110 starting:opacity-55";

const DROP_AGENT: &str = "data-drop-agent";

const DRAG_GRIP: &str = "[data-drag-grip]";

const DRAG_SCALE: &str = "scale(1.03)";

/// The scale settles back as motion's `whileDrag` lets go of it.
const DRAG_SCALE_SETTLE: &str = "transform 0.3s cubic-bezier(0.23, 1, 0.32, 1)";

const DRAG_CARD: &str = "bg-card hairline-ring ring-border relative z-20 flex cursor-grab items-center gap-2 rounded-lg py-1.5 ps-1 pe-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)] active:cursor-grabbing";

const LOOP_AFTER_MS: f64 = 3000.0;

/// A piece of the context a hand-off passes on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandoffItem {
    pub id: &'static str,
    pub label: &'static str,
    /// False when the item did not reach the next agent: it stays in the
    /// view, struck through.
    pub is_passed: bool,
}

/// A station of the relay and the agent who holds it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RelayStation {
    pub id: String,
    pub agent: RunAgent,
    /// The agent the station had before the person moved it.
    pub reassigned_from: Option<RunAgent>,
}

/// A hand-off of the run.
#[derive(Clone, Debug, PartialEq)]
pub struct HandoffEntry {
    /// The hand-off as a call: its label is the note passed along, its
    /// status the delivery.
    pub call: ToolCall,
    pub to_station_id: String,
    pub items: Vec<HandoffItem>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum StationState {
    Holding,
    HandingOff,
    HandedOff,
    #[default]
    Upcoming,
}

impl StationState {
    const fn word(self) -> &'static str {
        match self {
            Self::Holding => "Working",
            Self::HandingOff => "Handing off",
            Self::HandedOff => "Handed off",
            Self::Upcoming => "Next",
        }
    }
}

const STATE_WORDS: [&str; 4] = ["Working", "Handing off", "Handed off", "Next"];

const DELIVERY_WORDS: [&str; 2] = ["Handing off to", "Received by"];

fn labels_of(words: &[&str]) -> Vec<String> {
    let labels = words.iter().map(|word| word.to_string());
    labels.collect()
}

fn tail_style_of(color: &str) -> String {
    format!("background-image:linear-gradient(to bottom, transparent, {color})")
}

fn box_style_of(color: &str) -> String {
    format!("background-color:{color}")
}

/// The task on its way down the rail.
#[component]
fn TravellingTask(color: &'static str) -> impl IntoView {
    view! {
        <span class="absolute -inset-x-1.5 inset-y-0 overflow-hidden">
            <span class=TASK_TRAVEL>
                <span
                    class="absolute bottom-[9px] left-1/2 h-8 w-px -translate-x-1/2"
                    style=tail_style_of(color)
                ></span>
                <span
                    class="absolute bottom-0 left-1/2 size-[9px] -translate-x-1/2 rounded-[3px]"
                    style=box_style_of(color)
                ></span>
            </span>
        </span>
    }
}

fn incoming_of<'a>(handoffs: &'a [HandoffEntry], station_id: &str) -> Option<&'a HandoffEntry> {
    handoffs
        .iter()
        .find(|handoff| handoff.to_station_id == station_id)
}

fn outgoing_of<'a>(
    handoffs: &'a [HandoffEntry],
    stations: &[RelayStation],
    index: usize,
) -> Option<&'a HandoffEntry> {
    let next = stations.get(index + 1)?;
    incoming_of(handoffs, &next.id)
}

fn has_received(
    handoffs: &[HandoffEntry],
    station: &RelayStation,
    index: usize,
    has_started: bool,
) -> bool {
    if index == 0 {
        return has_started;
    }
    let incoming = incoming_of(handoffs, &station.id);
    incoming.is_some_and(|handoff| handoff.call.status == CallStatus::Done)
}

fn state_of(is_received: bool, outgoing: Option<&HandoffEntry>) -> StationState {
    if !is_received {
        return StationState::Upcoming;
    }
    let status = outgoing.map(|handoff| handoff.call.status);
    if status == Some(CallStatus::Done) {
        return StationState::HandedOff;
    }
    if status == Some(CallStatus::Running) {
        return StationState::HandingOff;
    }
    StationState::Holding
}

/// The first station that has not received the work yet: the only one a
/// person can still move.
fn next_station_index_of(stations: &[RelayStation], handoffs: &[HandoffEntry]) -> Option<usize> {
    let mut later = stations.iter().enumerate().skip(1);
    let next = later.find(|(_, station)| incoming_of(handoffs, &station.id).is_none());
    next.map(|(index, _)| index)
}

fn candidates_for(
    agents: &[RunAgent],
    giver: Option<&RunAgent>,
    current: &RunAgent,
) -> Vec<RunAgent> {
    let giver_id = giver.map(|agent| agent.id.as_str());
    let others = agents.iter().filter(|agent| {
        let is_giver = Some(agent.id.as_str()) == giver_id;
        let is_current = agent.id == current.id;
        !is_giver && !is_current
    });
    others.cloned().collect()
}

fn drop_agent_of(value: JsValue) -> Option<String> {
    let element = value.dyn_into::<Element>().ok()?;
    element.get_attribute(DROP_AGENT)
}

/// The agent chip under the pointer, if any: `point` is on the page, as
/// motion gives it.
fn drop_target_at(point: Point) -> Option<String> {
    let window = leptos::web_sys::window()?;
    let scroll_x = window.scroll_x().unwrap_or_default();
    let scroll_y = window.scroll_y().unwrap_or_default();
    let client_x = point.x - scroll_x;
    let client_y = point.y - scroll_y;
    let document = window.document()?;
    let stack = document.elements_from_point(client_x as f32, client_y as f32);
    stack.iter().find_map(drop_agent_of)
}

fn delivery_word_of(is_running: bool) -> &'static str {
    if is_running {
        return "Handing off to";
    }
    "Received by"
}

fn delivery_glyph_of(is_running: bool) -> AnyView {
    if is_running {
        return view! { <LoaderIcon class="size-3.5 animate-spin" /> }.into_any();
    }
    view! { <CheckIcon class="text-success-foreground size-3.5" /> }.into_any()
}

/// A piece of context, struck through when it did not reach the next agent.
#[component]
fn ItemChip(item: HandoffItem) -> impl IntoView {
    if item.is_passed {
        return view! {
            <span class="bg-foreground/[0.05] dark:bg-foreground/[0.08] inline-flex h-6 items-center rounded-md px-2 text-xs">
                {item.label}
            </span>
        }
        .into_any();
    }
    view! {
        <span class="bg-destructive/[0.06] inline-flex h-6 items-center gap-1.5 rounded-md px-2 text-xs">
            <span class="text-muted-foreground decoration-muted-foreground/70 line-through">
                {item.label}
            </span>
            <span class="text-destructive-ink">"Not passed"</span>
        </span>
    }
    .into_any()
}

fn lost_count_of(items: &[HandoffItem]) -> usize {
    let lost = items.iter().filter(|item| !item.is_passed);
    lost.count()
}

fn context_label_of(items: &[HandoffItem]) -> String {
    let lost_count = lost_count_of(items);
    let passed_count = items.len() - lost_count;
    let passed = count_of(passed_count, "item", None);
    format!("Context: {passed} passed")
}

/// A hand-off on its way or delivered: the note passed along and the
/// context, with what did not make it.
#[component]
fn HandoffBlock(handoff: Signal<HandoffEntry>, receiver: Signal<RunAgent>) -> impl IntoView {
    let is_running =
        Signal::derive(move || handoff.with(|entry| entry.call.status == CallStatus::Running));
    let status_key =
        Signal::derive(move || handoff.with(|entry| entry.call.status.name().to_string()));
    let delivery_word = Signal::derive(move || delivery_word_of(is_running.get()).to_string());
    let receiver_name = Signal::derive(move || receiver.with(|agent| agent.name.clone()));
    let lost_count = Signal::derive(move || handoff.with(|entry| lost_count_of(&entry.items)));
    let has_lost = move || lost_count.get() > 0;
    let label = move || handoff.with(|entry| entry.call.label.clone());
    let context_label = move || handoff.with(|entry| context_label_of(&entry.items));
    let lost_text = move || count_of(lost_count.get(), "item", None);
    let items = move || {
        let all = handoff.with(|entry| entry.items.clone());
        all.into_iter()
            .map(|item| {
                view! {
                    <li>
                        <ItemChip item=item />
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <div class="bg-foreground/[0.025] dark:bg-foreground/[0.04] mt-2 flex flex-col gap-2 rounded-lg p-3">
            <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                <Swap swap_key=status_key class="size-3.5">
                    {move || delivery_glyph_of(is_running.get())}
                </Swap>
                <span class="inline-flex items-baseline gap-1">
                    <WordRoll text=delivery_word labels=labels_of(&DELIVERY_WORDS) />
                    <WordRoll text=receiver_name />
                </span>
            </p>
            <p class="text-[13px] leading-5 text-pretty">"\u{201c}" {label} "\u{201d}"</p>
            <ul aria-label=context_label class="flex flex-wrap gap-1.5">
                {items}
            </ul>
            <Show when=has_lost>
                <p class="text-muted-foreground text-xs leading-5">
                    {lost_text} " did not make it to " {move || receiver_name.get()} "."
                </p>
            </Show>
        </div>
    }
}

fn is_grip_target(target: Option<EventTarget>) -> bool {
    let Some(target) = target else {
        return false;
    };
    let Ok(element) = target.dyn_into::<Element>() else {
        return false;
    };
    let grip = element.closest(DRAG_GRIP);
    matches!(grip, Ok(Some(_)))
}

fn drag_scale_of(is_dragging: bool, should_reduce_motion: bool) -> Option<&'static str> {
    let is_lifted = is_dragging && !should_reduce_motion;
    is_lifted.then_some(DRAG_SCALE)
}

fn dragging_class_of(is_dragging: bool) -> &'static str {
    if is_dragging {
        return "surface-raised";
    }
    ""
}

fn over_class_of(is_over: bool) -> &'static str {
    if is_over {
        return "ring-primary/40 scale-105 ring-2";
    }
    ""
}

fn options_of(station: &RelayStation, candidates: &[RunAgent]) -> Vec<RunAgent> {
    let mut options = vec![station.agent.clone()];
    options.extend_from_slice(candidates);
    options
}

/// The station that has not received the work yet: drag it onto another
/// agent or pick one from Reassign.
#[component]
fn NextStation(
    station: Signal<RelayStation>,
    giver: Signal<Option<RunAgent>>,
    candidates: Signal<Vec<RunAgent>>,
    is_reassign_pressed: Signal<bool>,
    on_reassign: Option<Callback<(String, String)>>,
    on_interaction_change: Option<Callback<bool>>,
) -> impl IntoView {
    let is_dragging = RwSignal::new(false);
    let has_dragged = RwSignal::new(false);
    let over_id = RwSignal::new(None::<String>);
    let should_reduce_motion = use_prefers_reduced_motion();
    let options = Signal::derive(move || {
        let current = station.get();
        candidates.with(|others| options_of(&current, others))
    });
    let tell_interaction = move |is_interacting: bool| {
        if let Some(on_interaction_change) = on_interaction_change {
            on_interaction_change.run(is_interacting);
        }
    };
    let reassign_to = move |agent_id: String| {
        let station_id = station.with_untracked(|current| current.id.clone());
        if let Some(on_reassign) = on_reassign {
            on_reassign.run((station_id, agent_id));
        }
    };
    let start_drag = Callback::new(move |_: PanInfo| {
        is_dragging.set(true);
        has_dragged.set(true);
        tell_interaction(true);
    });
    let track_drag = Callback::new(move |info: PanInfo| {
        let target = drop_target_at(info.point);
        over_id.set(target);
    });
    let end_drag = Callback::new(move |info: PanInfo| {
        let target = drop_target_at(info.point);
        is_dragging.set(false);
        over_id.set(None);
        tell_interaction(false);
        if let Some(target) = target {
            reassign_to(target);
        }
    });
    let drag = use_drag(DragOptions {
        elastic: DragElastic::Uniform(0.18),
        has_momentum: false,
        snaps_to_origin: true,
        listens: false,
        on_start: Some(start_drag),
        on_drag: Some(track_drag),
        on_end: Some(end_drag),
        ..DragOptions::new(Some(DragDirection::Both))
    });
    let pick_up = move |event: ev::PointerEvent| {
        let is_mouse = event.pointer_type() == "mouse";
        let is_on_grip = is_grip_target(event.target());
        let can_pick_up = is_mouse || is_on_grip;
        if can_pick_up {
            drag.start(&event);
        }
    };
    let change_agent = Callback::new(move |value: String| {
        let picked =
            options.with_untracked(|all| all.iter().find(|option| option.id == value).cloned());
        let Some(agent) = picked else {
            return;
        };
        let current_id = station.with_untracked(|current| current.agent.id.clone());
        let is_new_agent = agent.id != current_id;
        if is_new_agent {
            reassign_to(agent.id);
        }
    });
    let change_open = Callback::new(move |is_open: bool| tell_interaction(is_open));
    let card_class = move || cn(&[DRAG_CARD, dragging_class_of(is_dragging.get())]);
    let scale = move || drag_scale_of(is_dragging.get(), should_reduce_motion.get());
    let scale_settle = move || has_dragged.get().then_some(DRAG_SCALE_SETTLE);
    let trigger_class = Signal::derive(move || {
        let button = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
        let pressed = pressed_quiet_of(is_reassign_pressed.get());
        cn(&[&button, "text-muted-foreground -me-1", pressed])
    });
    let agent_name = Signal::derive(move || station.with(|current| current.agent.name.clone()));
    let picked_id = Signal::derive(move || station.with(|current| current.agent.id.clone()));
    let option_items = move || {
        options
            .get()
            .into_iter()
            .map(|option| {
                view! {
                    <DropdownMenuRadioItem value=option.id.clone()>
                        <AgentTile name=option.name.clone() series=option.series size=AgentTileSize::Sm />
                        {option.name}
                    </DropdownMenuRadioItem>
                }
            })
            .collect_view()
    };
    let drop_chips = move || {
        candidates
            .get()
            .into_iter()
            .map(|candidate| {
                let id = candidate.id.clone();
                let chip_class = move || {
                    let is_over = over_id.with(|over| over.as_deref() == Some(id.as_str()));
                    cn(&[
                        "rounded-md transition-[scale,box-shadow] duration-150 ease-(--ease-out-strong)",
                        over_class_of(is_over),
                    ])
                };
                let color = series_color_of(candidate.series).to_string();
                view! {
                    <span data-drop-agent=candidate.id.clone() class=chip_class>
                        <Chip color=color class="h-6">
                            {candidate.name}
                        </Chip>
                    </span>
                }
            })
            .collect_view()
    };
    let hint = move || {
        let giver_name = giver.with(|agent| agent.as_ref().map(|agent| agent.name.clone()))?;
        let name = agent_name.get();
        let note = view! {
            <p class="sr-only">
                {giver_name} " hands the work to " {name} " next. Use Reassign to choose another agent."
            </p>
        };
        Some(note)
    };
    view! {
        <div class="flex flex-col gap-2">
            <div
                node_ref=drag.node()
                on:pointerdown=pick_up
                style:transform=scale
                style:transition=scale_settle
                class=card_class
            >
                <span
                    data-drag-grip="true"
                    aria-hidden="true"
                    class="text-muted-foreground flex size-7 shrink-0 touch-none items-center justify-center"
                >
                    <GripVerticalIcon class="size-4" />
                </span>
                <span class="min-w-0 flex-1 text-[13px] font-medium">
                    <WordRoll text=agent_name />
                </span>
                <DropdownMenu on_open_change=change_open>
                    <DropdownMenuTrigger
                        class=trigger_class
                        on:pointerdown=|event: ev::PointerEvent| event.stop_propagation()
                    >
                        <ShuffleIcon />
                        "Reassign"
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align=Align::End>
                        <DropdownMenuGroup>
                            <DropdownMenuGroupLabel>"Who takes it next"</DropdownMenuGroupLabel>
                            <DropdownMenuRadioGroup value=picked_id on_value_change=change_agent>
                                {option_items}
                            </DropdownMenuRadioGroup>
                        </DropdownMenuGroup>
                    </DropdownMenuContent>
                </DropdownMenu>
            </div>
            <div aria-hidden="true" class="flex flex-wrap items-center gap-1.5">
                <span class="text-muted-foreground text-xs">"Or drop it on"</span>
                {drop_chips}
            </div>
            {hint}
        </div>
    }
}

/// The last station holds the work until the run ends: its time stops
/// there, not at the clock of the page.
fn timing_of(
    is_received: bool,
    incoming: Option<&HandoffEntry>,
    outgoing: Option<&HandoffEntry>,
    started_at: Option<f64>,
    ended_at: Option<f64>,
) -> Option<Timespan> {
    if !is_received {
        return None;
    }
    let received_at = incoming.and_then(|handoff| handoff.call.ended_at);
    let handed_at = outgoing.and_then(|handoff| handoff.call.started_at);
    let timing = Timespan {
        started_at: received_at.or(started_at),
        ended_at: handed_at.or(ended_at),
    };
    Some(timing)
}

fn rail_tone_of(state: StationState) -> &'static str {
    if state == StationState::Upcoming {
        return "opacity-55";
    }
    "opacity-100"
}

fn received_ids_of(
    stations: &[RelayStation],
    handoffs: &[HandoffEntry],
    has_started: bool,
) -> Vec<String> {
    let received = stations
        .iter()
        .enumerate()
        .filter(|(index, station)| has_received(handoffs, station, *index, has_started));
    let ids = received.map(|(_, station)| station.id.clone());
    ids.collect()
}

/// A tile lands only when the task reaches it under the eyes of the person,
/// not when the relay is first shown.
fn landing_of(is_received: bool, was_received_at_first: bool) -> &'static str {
    let is_landing = is_received && !was_received_at_first;
    if is_landing {
        return TILE_LANDING;
    }
    ""
}

fn upcoming_class_of(state: StationState) -> &'static str {
    if state == StationState::Upcoming {
        return "text-muted-foreground";
    }
    ""
}

/// A hand-off the block shows: the entry and the agent who receives it.
#[derive(Clone, Debug, PartialEq)]
struct ShownHandoff {
    handoff: HandoffEntry,
    receiver: RunAgent,
}

/// Everything a station's row draws, worked out from the relay.
#[derive(Clone, Debug, Default, PartialEq)]
struct StationLook {
    station: RelayStation,
    state: StationState,
    is_received: bool,
    is_last: bool,
    is_next: bool,
    giver: Option<RunAgent>,
    shown_handoff: Option<ShownHandoff>,
    is_outgoing_live: bool,
    timing: Option<Timespan>,
    candidates: Vec<RunAgent>,
}

/// What the relay hands every row.
#[derive(Clone, Debug, PartialEq)]
struct RelayView {
    stations: Vec<RelayStation>,
    handoffs: Vec<HandoffEntry>,
    agents: Vec<RunAgent>,
    started_at: Option<f64>,
    ended_at: Option<f64>,
}

fn shown_handoff_of(
    outgoing: Option<&HandoffEntry>,
    receiver: Option<&RunAgent>,
) -> Option<ShownHandoff> {
    let handoff = outgoing?.clone();
    let receiver = receiver?.clone();
    Some(ShownHandoff { handoff, receiver })
}

fn station_look_of(relay: &RelayView, station_id: &str) -> Option<StationLook> {
    let stations = &relay.stations;
    let handoffs = &relay.handoffs;
    let index = stations
        .iter()
        .position(|station| station.id == station_id)?;
    let station = &stations[index];
    let has_started = relay.started_at.is_some();
    let incoming = incoming_of(handoffs, &station.id);
    let outgoing = outgoing_of(handoffs, stations, index);
    let is_received = has_received(handoffs, station, index, has_started);
    let next_index = next_station_index_of(stations, handoffs);
    let receiver = stations.get(index + 1).map(|next| &next.agent);
    let previous_index = index.checked_sub(1);
    let previous = previous_index.and_then(|before| stations.get(before));
    let giver = previous.map(|before| &before.agent);
    let is_outgoing_live =
        outgoing.is_some_and(|handoff| handoff.call.status == CallStatus::Running);
    let look = StationLook {
        station: station.clone(),
        state: state_of(is_received, outgoing),
        is_received,
        is_last: index + 1 == stations.len(),
        is_next: next_index == Some(index),
        giver: giver.cloned(),
        shown_handoff: shown_handoff_of(outgoing, receiver),
        is_outgoing_live,
        timing: timing_of(
            is_received,
            incoming,
            outgoing,
            relay.started_at,
            relay.ended_at,
        ),
        candidates: candidates_for(&relay.agents, giver, &station.agent),
    };
    Some(look)
}

/// A row keeps its last look while the relay drops its station.
fn kept_look_of(found: Option<StationLook>, previous: Option<&StationLook>) -> StationLook {
    if let Some(found) = found {
        return found;
    }
    previous.cloned().unwrap_or_default()
}

/// The value of an option as a list of none or one, for a presence list.
fn listed<T: Clone>(value: &Option<T>) -> Vec<T> {
    let found = value.iter().cloned();
    found.collect()
}

fn travelling_key_of(look: &StationLook) -> Option<String> {
    if !look.is_outgoing_live {
        return None;
    }
    let shown = look.shown_handoff.as_ref();
    shown.map(|shown| shown.handoff.call.id.clone())
}

/// A relay of agents handing the work on, with what each hand-off passed
/// and lost. A person can drag the next station onto another agent, or
/// reassign it from its menu.
#[component]
pub fn Agent04() -> impl IntoView {
    let message = RwSignal::new(String::new());
    let session = use_session::<Div, _, _>(session_config());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let restart = session.restart;
    let title = move || state.with(|current| current.run.title.clone());
    let stations = Signal::derive(move || state.with(|current| current.stations.clone()));
    let handoffs = Signal::derive(move || state.with(|current| entries_of(&current.run.calls)));
    let started_at = Signal::derive(move || state.with(|current| current.run.started_at));
    let ended_at = Signal::derive(move || state.with(|current| current.run.ended_at));
    let is_live =
        Signal::derive(move || state.with(|current| current.run.status == RunStatus::Running));
    let can_replay = Signal::derive(move || {
        let is_ended = state.with(|current| current.run.ended_at.is_some());
        let is_person_left = !is_autoplaying.get();
        is_ended && is_person_left
    });
    let spoken = Signal::derive(move || {
        let run_message = state.with(announcement_of);
        spoken_unless(is_autoplaying.get(), &run_message).to_string()
    });
    let reassign = Callback::new(move |(station_id, agent_id): (String, String)| {
        let Some(agent) = crew_member_of(&agent_id) else {
            return;
        };
        act.run(RelayAction::Reassign {
            station_id,
            agent_id,
        });
        message.set(format!("The next station goes to {}", agent.name));
    });
    let change_interaction =
        Callback::new(move |is_interacting: bool| act.run(RelayAction::Interact(is_interacting)));
    let replay = Callback::new(move |()| {
        message.set(String::new());
        restart.run(());
    });
    let is_reassign_pressed = Signal::derive(move || pressed.get() == Some("reassign"));
    use_kept_height(session.node_ref);
    view! {
        <div node_ref=session.node_ref class="flex min-h-[47rem] w-full max-w-[30rem] flex-col gap-2">
            <section
                aria-label="Hand-offs"
                class="bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
            >
                <header>
                    <h3 class="text-sm font-medium">{title}</h3>
                    <p class="text-muted-foreground text-xs">"Who handed what to whom"</p>
                </header>
                <ClockGate is_active=session.is_in_view>
                    <AgentHandoff
                        stations=stations
                        handoffs=handoffs
                        agents=crew()
                        started_at=started_at
                        ended_at=ended_at
                        is_live=is_live
                        on_reassign=reassign
                        on_interaction_change=change_interaction
                        is_reassign_pressed=is_reassign_pressed
                    />
                </ClockGate>
            </section>
            <div class="flex h-7 items-center justify-end">
                <ReplayButton is_shown=can_replay on_replay=replay />
            </div>
            <LiveRegion message=spoken />
            <LiveRegion message=message />
        </div>
    }
}

/// A relay of agents: each station with its agent, the hand-offs between
/// them with what was passed and lost, and the next station a person can
/// still give to another agent.
#[component]
fn AgentHandoff(
    #[prop(into)] stations: Signal<Vec<RelayStation>>,
    #[prop(into)] handoffs: Signal<Vec<HandoffEntry>>,
    /// Agents who can take the next station.
    #[prop(into)]
    agents: Signal<Vec<RunAgent>>,
    #[prop(into, optional)] started_at: Signal<Option<f64>>,
    /// When the run ended, so the station that kept the work stops counting
    /// there.
    #[prop(into, optional)]
    ended_at: Signal<Option<f64>>,
    #[prop(into, optional)] is_live: Signal<bool>,
    #[prop(into, optional)] on_reassign: Option<Callback<(String, String)>>,
    /// True while a person drags the next station or has its menu open.
    #[prop(into, optional)]
    on_interaction_change: Option<Callback<bool>>,
    /// Shows Reassign held down, for a demonstration that presses it.
    #[prop(into, optional)]
    is_reassign_pressed: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let relay = Memo::new(move |_| RelayView {
        stations: stations.get(),
        handoffs: handoffs.get(),
        agents: agents.get(),
        started_at: started_at.get(),
        ended_at: ended_at.get(),
    });
    let first_received_ids = relay.with_untracked(|first| {
        let has_started = first.started_at.is_some();
        received_ids_of(&first.stations, &first.handoffs, has_started)
    });
    let first_received_ids = StoredValue::new(first_received_ids);
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&["flex flex-col", &caller_classes])
    };
    view! {
        <ol aria-label="Relay of agents" class=classes>
            <For each=move || stations.get() key=|station| station.id.clone() let:station>
                <StationRow
                    station_id=station.id
                    relay=relay
                    first_received_ids=first_received_ids
                    row_motion=row_motion
                    is_live=is_live
                    is_reassign_pressed=is_reassign_pressed
                    on_reassign=on_reassign
                    on_interaction_change=on_interaction_change
                />
            </For>
        </ol>
    }
}

/// One station of the relay: its tile on the rail, its agent and state, and
/// the hand-off it sends on.
#[component]
fn StationRow(
    station_id: String,
    relay: Memo<RelayView>,
    first_received_ids: StoredValue<Vec<String>>,
    row_motion: Signal<PresenceMotion>,
    is_live: Signal<bool>,
    is_reassign_pressed: Signal<bool>,
    on_reassign: Option<Callback<(String, String)>>,
    on_interaction_change: Option<Callback<bool>>,
) -> impl IntoView {
    let was_received_at_first = first_received_ids.with_value(|ids| ids.contains(&station_id));
    let look = Memo::new(move |previous: Option<&StationLook>| {
        let found = relay.with(|current| station_look_of(current, &station_id));
        kept_look_of(found, previous)
    });
    let state = Memo::new(move |_| look.with(|current| current.state));
    let is_received = Memo::new(move |_| look.with(|current| current.is_received));
    let is_next = Memo::new(move |_| look.with(|current| current.is_next));
    let is_last = move || look.with(|current| current.is_last);
    let agent = Memo::new(move |_| look.with(|current| current.station.agent.clone()));
    let station = Signal::derive(move || look.with(|current| current.station.clone()));
    let giver = Signal::derive(move || look.with(|current| current.giver.clone()));
    let candidates = Signal::derive(move || look.with(|current| current.candidates.clone()));
    let timing = Memo::new(move |_| look.with(|current| current.timing));
    let has_timing = move || timing.get().is_some();
    let shown_timing = Signal::derive(move || timing.get().unwrap_or_default());
    let is_ticking = Signal::derive(move || {
        let is_holding = state.get() == StationState::Holding;
        is_holding && is_live.get()
    });
    let travelling_key = Memo::new(move |_| look.with(travelling_key_of));
    let agent_name = Signal::derive(move || agent.with(|current| current.name.clone()));
    let state_word = Signal::derive(move || state.get().word().to_string());
    let reassigned =
        Signal::derive(move || look.with(|current| listed(&current.station.reassigned_from)));
    let reassigned_rows = use_presence_list(
        reassigned,
        |agent: &RunAgent| agent.id.clone(),
        PresenceMode::Sync,
    );
    let shown_handoff = Signal::derive(move || look.with(|current| current.shown_handoff.clone()));
    let shown_list = Signal::derive(move || shown_handoff.with(listed));
    let handoff_rows = use_presence_list(
        shown_list,
        |shown: &ShownHandoff| shown.handoff.call.id.clone(),
        PresenceMode::Sync,
    );
    let travelling = move || {
        travelling_key.get()?;
        let color = agent.with_untracked(|current| series_color_of(current.series));
        let task = view! { <TravellingTask color=color /> };
        Some(task)
    };
    let tile = move || {
        let is_received = is_received.get();
        let tile_class = move || {
            let tone = rail_tone_of(state.get());
            let landing = landing_of(is_received, was_received_at_first);
            cn(&[
                "relative z-10 pt-0.5 transition-[opacity,scale] duration-300 ease-(--ease-out-strong)",
                tone,
                landing,
            ])
        };
        let picture = move || {
            let current = agent.get();
            view! { <AgentTile name=current.name series=current.series /> }
        };
        view! { <span class=tile_class>{picture}</span> }
    };
    let name_class = move || cn(&["text-[13px] font-medium", upcoming_class_of(state.get())]);
    let summary = move || {
        view! {
            <div class="flex min-h-7 items-baseline justify-between gap-3">
                <p class=name_class>
                    <WordRoll text=agent_name />
                </p>
                <p class="text-muted-foreground flex items-baseline gap-1.5 text-xs">
                    <WordRoll text=state_word labels=labels_of(&STATE_WORDS) />
                    <Show when=has_timing>
                        <LiveDuration
                            item=shown_timing
                            is_running=is_ticking
                            class="inline-block min-w-8 text-end"
                        />
                    </Show>
                </p>
            </div>
        }
    };
    view! {
        <li class="relative flex gap-3 pb-5 last:pb-0">
            <Show when=move || !is_last()>
                <span aria-hidden="true" class="bg-border absolute start-[11.5px] top-7 bottom-1 w-px">
                    {travelling}
                </span>
            </Show>
            {tile}
            <div class="min-w-0 flex-1">
                <Show when=move || is_next.get() fallback=summary>
                    <NextStation
                        station=station
                        giver=giver
                        candidates=candidates
                        is_reassign_pressed=is_reassign_pressed
                        on_reassign=on_reassign
                        on_interaction_change=on_interaction_change
                    />
                </Show>
                <For each=move || reassigned_rows.rows() key=|row| row.key.clone() let:row>
                    <ReassignedNote agent=row.item presence=row.presence motion=row_motion />
                </For>
                <For each=move || handoff_rows.rows() key=|row| row.key.clone() let:row>
                    <HandoffRow
                        fallback=row.item
                        current=shown_handoff
                        presence=row.presence
                        motion=row_motion
                    />
                </For>
            </div>
        </li>
    }
}

/// The note that the person moved the station, entering, at rest or
/// leaving.
#[component]
fn ReassignedNote(
    agent: RunAgent,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <p
            class="text-muted-foreground overflow-hidden text-xs"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <span class="block pt-1">"Reassigned by you, was " {agent.name}</span>
        </p>
    }
}

fn current_shown_of(current: Option<ShownHandoff>, fallback: &ShownHandoff) -> ShownHandoff {
    let matching = current.filter(|shown| shown.handoff.call.id == fallback.handoff.call.id);
    matching.unwrap_or_else(|| fallback.clone())
}

/// A hand-off's block, entering, at rest or leaving. It follows its
/// hand-off while it is shown, and keeps its last look once it leaves.
#[component]
fn HandoffRow(
    fallback: ShownHandoff,
    current: Signal<Option<ShownHandoff>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let shown = Memo::new(move |_| {
        let latest = current.get();
        current_shown_of(latest, &fallback)
    });
    let handoff = Signal::derive(move || shown.with(|current| current.handoff.clone()));
    let receiver = Signal::derive(move || shown.with(|current| current.receiver.clone()));
    view! {
        <div class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <HandoffBlock handoff=handoff receiver=receiver />
        </div>
    }
}

/// A hand-off the script plays.
struct HandoffPlan {
    id: &'static str,
    to_station_id: &'static str,
    note: &'static str,
    items: &'static [HandoffItem],
}

const fn passed(id: &'static str, label: &'static str) -> HandoffItem {
    HandoffItem {
        id,
        label,
        is_passed: true,
    }
}

const fn lost(id: &'static str, label: &'static str) -> HandoffItem {
    HandoffItem {
        id,
        label,
        is_passed: false,
    }
}

const TO_PRICES: HandoffPlan = HandoffPlan {
    id: "to-prices",
    to_station_id: "prices",
    note: "Find the Brightmoor list price for each of our 42 items",
    items: &[
        passed("invoices", "Q3 invoices"),
        passed("items", "42 item codes"),
        passed("budget", "Budget: $40"),
    ],
};

const TO_COMPARE: HandoffPlan = HandoffPlan {
    id: "to-compare",
    to_station_id: "compare",
    note: "Here are the 14 vendors with prices",
    items: &[
        passed("price-lists", "14 price lists"),
        passed("contacts", "Vendor contacts"),
        lost("page", "Brightmoor pricing page"),
    ],
};

const TO_DRAFT: HandoffPlan = HandoffPlan {
    id: "to-draft",
    to_station_id: "draft",
    note: "Six lines are above list price, $1,840.20 in total",
    items: &[
        passed("table", "Comparison table"),
        passed("script", "compare_prices.py output"),
        lost("raw", "117 raw invoice lines"),
    ],
};

const HANDOFFS: [HandoffPlan; 3] = [TO_PRICES, TO_COMPARE, TO_DRAFT];

fn station_of(id: &str, agent: RunAgent) -> RelayStation {
    RelayStation {
        id: id.to_string(),
        agent,
        reassigned_from: None,
    }
}

fn stations() -> Vec<RelayStation> {
    vec![
        station_of("start", planner()),
        station_of("prices", researcher()),
        station_of("compare", coder()),
        station_of("draft", writer()),
    ]
}

fn handoff_started(plan: &HandoffPlan) -> RunEvent {
    let destination = JsonValue::String(plan.to_station_id.to_string());
    let call = ToolCall {
        id: plan.id.to_string(),
        tool: "handoff".to_string(),
        label: plan.note.to_string(),
        status: CallStatus::Running,
        input: Some(vec![("to".to_string(), destination)]),
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn handoff_done(plan: &HandoffPlan) -> RunEvent {
    let patch = ToolCallPatch {
        status: Some(CallStatus::Done),
        ..ToolCallPatch::default()
    };
    RunEvent::CallUpdated {
        id: plan.id.to_string(),
        patch,
    }
}

/// What the relay shows, as the script and the person move it.
#[derive(Clone, Debug, PartialEq)]
struct RelayState {
    run: RunSnapshot,
    stations: Vec<RelayStation>,
    /// True while a person drags the next station or has its menu open: the
    /// relay waits for them.
    is_interacting: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum RelayAction {
    Events(RunBatch),
    Reassign {
        station_id: String,
        agent_id: String,
    },
    Interact(bool),
}

type RelayStep = SessionStep<RelayState, RelayAction>;

fn initial() -> RelayState {
    let run = RunSnapshot {
        id: "relay".to_string(),
        title: RUN_TITLE.to_string(),
        agents: crew(),
        ..RunSnapshot::default()
    };
    RelayState {
        run,
        stations: stations(),
        is_interacting: false,
    }
}

/// A station given back to its first agent forgets that it was ever moved.
fn reassigned_station(station: &RelayStation, agent: RunAgent) -> RelayStation {
    let original = station.reassigned_from.clone();
    let original = original.unwrap_or_else(|| station.agent.clone());
    let is_back = original.id == agent.id;
    if is_back {
        return station_of(&station.id, agent);
    }
    RelayStation {
        id: station.id.clone(),
        agent,
        reassigned_from: Some(original),
    }
}

fn crew_member_of(agent_id: &str) -> Option<RunAgent> {
    let everyone = crew();
    everyone
        .into_iter()
        .find(|candidate| candidate.id == agent_id)
}

fn with_reassign(state: &RelayState, station_id: &str, agent_id: &str) -> RelayState {
    let Some(agent) = crew_member_of(agent_id) else {
        return state.clone();
    };
    let stations = state.stations.iter().map(|station| {
        if station.id != station_id {
            return station.clone();
        }
        reassigned_station(station, agent.clone())
    });
    RelayState {
        stations: stations.collect(),
        ..state.clone()
    }
}

fn apply_at(state: &RelayState, action: &RelayAction, now: f64) -> RelayState {
    match action {
        RelayAction::Reassign {
            station_id,
            agent_id,
        } => with_reassign(state, station_id, agent_id),
        RelayAction::Interact(is_interacting) => RelayState {
            is_interacting: *is_interacting,
            ..state.clone()
        },
        RelayAction::Events(events) => {
            let run = apply_batch_at(&state.run, events, now);
            RelayState {
                run,
                ..state.clone()
            }
        }
    }
}

/// Times are stamped when an action lands, as a backend would stream it.
fn reducer(state: &RelayState, action: &RelayAction) -> RelayState {
    apply_at(state, action, now_ms())
}

fn landing(after: f64, events: Vec<RunEvent>) -> RelayStep {
    let action = RelayAction::Events(batch_of(events));
    SessionStep::new(after, action)
}

fn script() -> Vec<RelayStep> {
    let reassign = RelayAction::Reassign {
        station_id: "draft".to_string(),
        agent_id: "reviewer".to_string(),
    };
    vec![
        landing(500.0, vec![RunEvent::RunStarted { title: None }]),
        landing(1800.0, vec![handoff_started(&TO_PRICES)]),
        landing(1300.0, vec![handoff_done(&TO_PRICES)]),
        landing(3200.0, vec![handoff_started(&TO_COMPARE)]),
        landing(1300.0, vec![handoff_done(&TO_COMPARE)]),
        SessionStep::new(1500.0, reassign)
            .by(StepBy::Demo)
            .press("reassign"),
        landing(2100.0, vec![handoff_started(&TO_DRAFT)]),
        landing(1300.0, vec![handoff_done(&TO_DRAFT)]),
        landing(3200.0, vec![RunEvent::RunFinished(RunOutcome::Done)]),
    ]
}

fn session_config() -> SessionConfig<RelayState, RelayAction> {
    let first = initial();
    let steps = script();
    let resting = resting_of(first.clone(), &steps, apply_at);
    let config = SessionConfig::new(reducer, first, resting, steps, LOOP_AFTER_MS);
    config.hold_while(|state| state.is_interacting)
}

fn entry_of(call: &ToolCall) -> Option<HandoffEntry> {
    let plan = HANDOFFS.iter().find(|candidate| candidate.id == call.id)?;
    let entry = HandoffEntry {
        call: call.clone(),
        to_station_id: plan.to_station_id.to_string(),
        items: plan.items.to_vec(),
    };
    Some(entry)
}

fn entries_of(calls: &[ToolCall]) -> Vec<HandoffEntry> {
    let entries = calls.iter().filter_map(entry_of);
    entries.collect()
}

fn lost_note_of(lost_count: usize) -> String {
    if lost_count == 0 {
        return String::new();
    }
    let count = count_of(lost_count, "item", None);
    format!(" {count} not passed.")
}

fn announcement_of(state: &RelayState) -> String {
    let stations = &state.stations;
    let handoffs = entries_of(&state.run.calls);
    if state.run.status == RunStatus::Done {
        let last = stations.last();
        let name = last.map_or("The last agent", |station| station.agent.name.as_str());
        return format!("{name} finished the work");
    }
    let Some(latest) = handoffs.last() else {
        let first = stations.first();
        let name = first.map_or("", |station| station.agent.name.as_str());
        return format!("{name} starts the work");
    };
    let receiver = stations
        .iter()
        .find(|station| station.id == latest.to_station_id);
    let name = receiver.map_or("", |station| station.agent.name.as_str());
    let lost_count = lost_count_of(&latest.items);
    let lost_note = lost_note_of(lost_count);
    if latest.call.status == CallStatus::Running {
        return format!("Handing off to {name}: {}", latest.call.label);
    }
    format!("{name} received the work.{lost_note}")
}
