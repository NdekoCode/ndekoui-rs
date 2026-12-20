use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, GripVerticalIcon, LoaderIcon, ShuffleIcon};
use ndekoui_dioxus::json::JsonValue;
use ndekoui_dioxus::menu::MenuTrigger;
use ndekoui_dioxus::motion::{
    DragDirection, DragElastic, DragOptions, PanInfo, Point, PresenceMode, PresenceMotion,
    PresenceRow, use_drag, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::position::Align;
use ndekoui_dioxus::time::now_ms;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::motion_word_roll::WordRoll;
use crate::components::use_kept_height::use_kept_height;
use crate::components::use_session::{SessionConfig, SessionStep, StepBy, use_session};
use crate::components::agent_run::{
    CallStatus, RunAgent, RunEvent, RunOutcome, RunSnapshot, RunStatus, Timespan, ToolCall,
    ToolCallPatch, series_color_of,
};
use crate::components::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::motion_presets::row_presence_of;
use crate::components::run_session::{RunBatch, apply_batch_at, batch_of, resting_of};
use crate::components::words::count_of;
use crate::components::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::chat_motion::Swap;
use crate::components::chip::Chip;
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel,
    DropdownMenuRadioGroup, DropdownMenuRadioItem,
};
use crate::components::live_duration::{ClockGate, LiveDuration};
use crate::components::live_region::LiveRegion;
use crate::components::replay_button::ReplayButton;

use self::parts::agent_tile::{AgentTile, AgentTileSize};
use self::parts::crew::{RUN_TITLE, coder, crew, planner, researcher, writer};

/// The task goes down the rail from one tile to the next: a box as tall as
/// the rail slides in from above with the task at its foot. One transition
/// on `translate`, played once when the hand-off starts.
const TASK_TRAVEL: &str = "absolute inset-0 transition-[translate] duration-[1100ms] ease-(--ease-in-out-strong) starting:-translate-y-full";

/// The tile that receives the task settles from a little larger, once.
const TILE_LANDING: &str = "starting:scale-110 starting:opacity-55";

/// Finds the agent chip under a point of the page, as motion gives it.
const DROP_TARGET_AT: &str = r#"const [x, y] = await dioxus.recv();
const stack = document.elementsFromPoint(x - window.scrollX, y - window.scrollY);
const target = stack.find((element) => element.hasAttribute("data-drop-agent"));
return target ? target.getAttribute("data-drop-agent") : null;"#;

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
fn TravellingTask(color: &'static str) -> Element {
    let tail_style = tail_style_of(color);
    let box_style = box_style_of(color);
    rsx! {
        span { class: "absolute -inset-x-1.5 inset-y-0 overflow-hidden",
            span { class: TASK_TRAVEL,
                span {
                    class: "absolute bottom-[9px] left-1/2 h-8 w-px -translate-x-1/2",
                    style: tail_style,
                }
                span {
                    class: "absolute bottom-0 left-1/2 size-[9px] -translate-x-1/2 rounded-[3px]",
                    style: box_style,
                }
            }
        }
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

/// The agent chip under the pointer, if any: `point` is on the page, as
/// motion gives it.
async fn drop_target_at(point: Point) -> Option<String> {
    let script = document::eval(DROP_TARGET_AT);
    let message = (point.x, point.y);
    script.send(message).ok()?;
    let found = script.join::<Option<String>>().await;
    found.ok()?
}

fn delivery_word_of(is_running: bool) -> &'static str {
    if is_running {
        return "Handing off to";
    }
    "Received by"
}

fn delivery_glyph_of(is_running: bool) -> Element {
    if is_running {
        return rsx! {
            LoaderIcon { class: "size-3.5 animate-spin" }
        };
    }
    rsx! {
        CheckIcon { class: "text-success-foreground size-3.5" }
    }
}

/// A piece of context, struck through when it did not reach the next agent.
#[component]
fn ItemChip(item: HandoffItem) -> Element {
    if item.is_passed {
        return rsx! {
            span { class: "bg-foreground/[0.05] dark:bg-foreground/[0.08] inline-flex h-6 items-center rounded-md px-2 text-xs",
                "{item.label}"
            }
        };
    }
    rsx! {
        span { class: "bg-destructive/[0.06] inline-flex h-6 items-center gap-1.5 rounded-md px-2 text-xs",
            span { class: "text-muted-foreground decoration-muted-foreground/70 line-through",
                "{item.label}"
            }
            span { class: "text-destructive-ink", "Not passed" }
        }
    }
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
fn HandoffBlock(handoff: HandoffEntry, receiver: RunAgent) -> Element {
    let is_running = handoff.call.status == CallStatus::Running;
    let status_key = handoff.call.status.name();
    let delivery_word = delivery_word_of(is_running);
    let lost_count = lost_count_of(&handoff.items);
    let has_lost = lost_count > 0;
    let context_label = context_label_of(&handoff.items);
    let lost_text = count_of(lost_count, "item", None);
    let label = handoff.call.label.clone();
    let receiver_name = receiver.name.clone();
    rsx! {
        div { class: "bg-foreground/[0.025] dark:bg-foreground/[0.04] mt-2 flex flex-col gap-2 rounded-lg p-3",
            p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                Swap { swap_key: status_key, class: "size-3.5", {delivery_glyph_of(is_running)} }
                span { class: "inline-flex items-baseline gap-1",
                    WordRoll {
                        text: delivery_word,
                        labels: labels_of(&DELIVERY_WORDS),
                    }
                    WordRoll { text: receiver_name.clone() }
                }
            }
            p { class: "text-[13px] leading-5 text-pretty", "“{label}”" }
            ul {
                "aria-label": "{context_label}",
                class: "flex flex-wrap gap-1.5",
                for item in handoff.items {
                    li { key: "{item.id}",
                        ItemChip { item }
                    }
                }
            }
            if has_lost {
                p { class: "text-muted-foreground text-xs leading-5",
                    "{lost_text} did not make it to {receiver_name}."
                }
            }
        }
    }
}

fn drag_scale_of(is_dragging: bool, should_reduce_motion: bool) -> Option<&'static str> {
    let is_lifted = is_dragging && !should_reduce_motion;
    is_lifted.then_some(DRAG_SCALE)
}

/// The lift of the card while dragged, and how it settles once it was:
/// one `style` string, since style attributes of their own would each be
/// written, empty, before the first drag. The string changes only as a drag
/// starts and ends, and the drag writes its `translate` again each frame.
fn card_style_of(scale: Option<&str>, settle: Option<&str>) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(scale) = scale {
        parts.push(format!("transform:{scale}"));
    }
    if let Some(settle) = settle {
        parts.push(format!("transition:{settle}"));
    }
    if parts.is_empty() {
        return None;
    }
    let style = parts.join(";");
    Some(style)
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

/// An agent the next station can be dropped on.
#[derive(Clone, Debug, PartialEq)]
struct DropChip {
    agent: RunAgent,
    class: String,
}

fn drop_chips_of(candidates: &[RunAgent], over_id: Option<&str>) -> Vec<DropChip> {
    let chips = candidates.iter().map(|agent| {
        let is_over = over_id == Some(agent.id.as_str());
        let over_class = over_class_of(is_over);
        let class = cn(&[
            "rounded-md transition-[scale,box-shadow] duration-150 ease-(--ease-out-strong)",
            over_class,
        ]);
        DropChip {
            agent: agent.clone(),
            class,
        }
    });
    chips.collect()
}

fn hint_of(giver: Option<&RunAgent>, station: &RelayStation) -> Option<String> {
    let giver = giver?;
    let hint = format!(
        "{} hands the work to {} next. Use Reassign to choose another agent.",
        giver.name, station.agent.name
    );
    Some(hint)
}

/// The station that has not received the work yet: drag it onto another
/// agent or pick one from Reassign.
#[component]
fn NextStation(
    station: RelayStation,
    giver: Option<RunAgent>,
    candidates: Vec<RunAgent>,
    is_reassign_pressed: bool,
    on_reassign: Option<EventHandler<(String, String)>>,
    on_interaction_change: Option<EventHandler<bool>>,
) -> Element {
    let mut is_dragging = use_signal(|| false);
    let mut has_dragged = use_signal(|| false);
    let mut over_id = use_signal(|| None::<String>);
    let should_reduce_motion = use_prefers_reduced_motion();
    let tell_interaction = move |is_interacting: bool| {
        if let Some(on_interaction_change) = on_interaction_change {
            on_interaction_change.call(is_interacting);
        }
    };
    let dropped_station_id = station.id.clone();
    let start_drag = use_callback(move |_: PanInfo| {
        is_dragging.set(true);
        has_dragged.set(true);
        tell_interaction(true);
    });
    // The page answers after a frame: a late answer after the drop is
    // left alone.
    let track_drag = use_callback(move |info: PanInfo| {
        spawn(async move {
            let target = drop_target_at(info.point).await;
            let is_still_dragging = *is_dragging.peek();
            if is_still_dragging {
                over_id.set(target);
            }
        });
    });
    let end_drag = use_callback(move |info: PanInfo| {
        is_dragging.set(false);
        over_id.set(None);
        tell_interaction(false);
        let station_id = dropped_station_id.clone();
        spawn(async move {
            let target = drop_target_at(info.point).await;
            let Some(target) = target else {
                return;
            };
            if let Some(on_reassign) = on_reassign {
                on_reassign.call((station_id, target));
            }
        });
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
    let options = options_of(&station, &candidates);
    let current_agent_id = station.agent.id.clone();
    let picked_station_id = station.id.clone();
    let change_agent = move |value: String| {
        let picked = options.iter().find(|option| option.id == value);
        let Some(agent) = picked else {
            return;
        };
        let is_new_agent = agent.id != current_agent_id;
        if !is_new_agent {
            return;
        }
        if let Some(on_reassign) = on_reassign {
            on_reassign.call((picked_station_id.clone(), agent.id.clone()));
        }
    };
    let dragging = is_dragging();
    let card_class = cn(&[DRAG_CARD, dragging_class_of(dragging)]);
    let scale = drag_scale_of(dragging, should_reduce_motion());
    let scale_settle = has_dragged().then_some(DRAG_SCALE_SETTLE);
    let card_style = card_style_of(scale, scale_settle);
    let button = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    let pressed = pressed_quiet_of(is_reassign_pressed);
    let trigger_class = cn(&[&button, "text-muted-foreground -me-1", pressed]);
    let menu_options = options_of(&station, &candidates);
    let over = over_id();
    let drop_chips = drop_chips_of(&candidates, over.as_deref());
    let hint = hint_of(giver.as_ref(), &station);
    let agent_name = station.agent.name.clone();
    let picked_id = station.agent.id.clone();
    rsx! {
        div { class: "flex flex-col gap-2",
            div {
                class: card_class,
                style: card_style,
                "data-ndekoui-drag": drag.mark(),
                onmounted: move |event| drag.on_mounted(event),
                onpointerdown: move |event: PointerEvent| {
                    let data = event.data();
                    let is_mouse = data.pointer_type() == "mouse";
                    if is_mouse {
                        drag.start(&data);
                    }
                },
                span {
                    "data-drag-grip": "true",
                    "aria-hidden": "true",
                    class: "text-muted-foreground flex size-7 shrink-0 touch-none items-center justify-center",
                    onpointerdown: move |event: PointerEvent| {
                        event.stop_propagation();
                        let data = event.data();
                        drag.start(&data);
                    },
                    GripVerticalIcon { class: "size-4" }
                }
                span { class: "min-w-0 flex-1 text-[13px] font-medium",
                    WordRoll { text: agent_name }
                }
                DropdownMenu { on_open_change: move |is_open: bool| tell_interaction(is_open),
                    MenuTrigger {
                        class: trigger_class,
                        "data-slot": "dropdown-menu-trigger",
                        onpointerdown: move |event: PointerEvent| event.stop_propagation(),
                        ShuffleIcon {}
                        "Reassign"
                    }
                    DropdownMenuContent { align: Align::End,
                        DropdownMenuGroup {
                            DropdownMenuGroupLabel { "Who takes it next" }
                            DropdownMenuRadioGroup {
                                value: picked_id,
                                on_value_change: change_agent,
                                for option in menu_options {
                                    DropdownMenuRadioItem {
                                        key: "{option.id}",
                                        value: option.id.clone(),
                                        AgentTile {
                                            name: option.name.clone(),
                                            series: option.series,
                                            size: AgentTileSize::Sm,
                                        }
                                        "{option.name}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div {
                "aria-hidden": "true",
                class: "flex flex-wrap items-center gap-1.5",
                span { class: "text-muted-foreground text-xs", "Or drop it on" }
                for chip in drop_chips {
                    span {
                        key: "{chip.agent.id}",
                        "data-drop-agent": "{chip.agent.id}",
                        class: chip.class,
                        Chip {
                            color: series_color_of(chip.agent.series),
                            class: "h-6",
                            "{chip.agent.name}"
                        }
                    }
                }
            }
            if let Some(hint) = hint {
                p { class: "sr-only", "{hint}" }
            }
        }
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

fn looks_of(relay: &RelayView) -> Vec<StationLook> {
    let looks = relay
        .stations
        .iter()
        .filter_map(|station| station_look_of(relay, &station.id));
    looks.collect()
}

fn received_key_of(is_received: bool) -> &'static str {
    if is_received {
        return "received";
    }
    "upcoming"
}

/// A relay of agents handing the work on, with what each hand-off passed
/// and lost. A person can drag the next station onto another agent, or
/// reassign it from its menu.
#[component]
pub fn Agent04() -> Element {
    let mut message = use_signal(String::new);
    let session = use_session(session_config());
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let handoffs = entries_of(&state.run.calls);
    let is_ended = state.run.ended_at.is_some();
    let can_replay = is_ended && !is_autoplaying;
    let is_live = state.run.status == RunStatus::Running;
    let run_message = announcement_of(&state);
    let spoken = spoken_unless(is_autoplaying, &run_message).to_string();
    let is_reassign_pressed = session.pressed() == Some("reassign");
    let kept = use_kept_height();
    let title = state.run.title.clone();
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "flex min-h-[47rem] w-full max-w-[30rem] flex-col gap-2",
            section {
                "aria-label": "Hand-offs",
                class: "bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                header {
                    h3 { class: "text-sm font-medium", "{title}" }
                    p { class: "text-muted-foreground text-xs", "Who handed what to whom" }
                }
                ClockGate { is_active: session.is_in_view(),
                    AgentHandoff {
                        stations: state.stations,
                        handoffs,
                        agents: crew(),
                        started_at: state.run.started_at,
                        ended_at: state.run.ended_at,
                        is_live,
                        on_reassign: move |(station_id, agent_id): (String, String)| {
                            let Some(agent) = crew_member_of(&agent_id) else {
                                return;
                            };
                            session
                                .act(RelayAction::Reassign {
                                    station_id,
                                    agent_id,
                                });
                            message.set(format!("The next station goes to {}", agent.name));
                        },
                        on_interaction_change: move |is_interacting: bool| { session.act(RelayAction::Interact(is_interacting)) },
                        is_reassign_pressed,
                    }
                }
            }
            div { class: "flex h-7 items-center justify-end",
                ReplayButton {
                    is_shown: can_replay,
                    on_replay: move |_| {
                        message.set(String::new());
                        session.restart();
                    },
                }
            }
            LiveRegion { message: spoken }
            LiveRegion { message: message() }
        }
    }
}

/// A relay of agents: each station with its agent, the hand-offs between
/// them with what was passed and lost, and the next station a person can
/// still give to another agent.
#[component]
fn AgentHandoff(
    stations: Vec<RelayStation>,
    handoffs: Vec<HandoffEntry>,
    /// Agents who can take the next station.
    agents: Vec<RunAgent>,
    started_at: Option<f64>,
    /// When the run ended, so the station that kept the work stops counting
    /// there.
    ended_at: Option<f64>,
    #[props(default)] is_live: bool,
    on_reassign: Option<EventHandler<(String, String)>>,
    /// True while a person drags the next station or has its menu open.
    on_interaction_change: Option<EventHandler<bool>>,
    /// Shows Reassign held down, for a demonstration that presses it.
    #[props(default)]
    is_reassign_pressed: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let has_started = started_at.is_some();
    let first_received_ids = use_hook(|| received_ids_of(&stations, &handoffs, has_started));
    let relay = RelayView {
        stations,
        handoffs,
        agents,
        started_at,
        ended_at,
    };
    let looks = looks_of(&relay);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["flex flex-col", &caller_classes]);
    rsx! {
        ol { "aria-label": "Relay of agents", class: classes,
            for look in looks {
                StationRow {
                    key: "{look.station.id}",
                    look,
                    first_received_ids: first_received_ids.clone(),
                    is_live,
                    is_reassign_pressed,
                    on_reassign,
                    on_interaction_change,
                }
            }
        }
    }
}

/// One station of the relay: its tile on the rail, its agent and state, and
/// the hand-off it sends on.
#[component]
fn StationRow(
    look: StationLook,
    first_received_ids: Vec<String>,
    is_live: bool,
    is_reassign_pressed: bool,
    on_reassign: Option<EventHandler<(String, String)>>,
    on_interaction_change: Option<EventHandler<bool>>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let reassigned = listed(&look.station.reassigned_from);
    let reassigned_list = use_presence_list(
        &reassigned,
        |agent: &RunAgent| agent.id.clone(),
        PresenceMode::Sync,
    );
    let shown = listed(&look.shown_handoff);
    let handoff_list = use_presence_list(
        &shown,
        |shown: &ShownHandoff| shown.handoff.call.id.clone(),
        PresenceMode::Sync,
    );
    let was_received_at_first = first_received_ids.contains(&look.station.id);
    let has_rail = !look.is_last;
    let travelling_key = travelling_key_of(&look);
    let agent = look.station.agent.clone();
    let color = series_color_of(agent.series);
    let received_key = received_key_of(look.is_received);
    let landing = landing_of(look.is_received, was_received_at_first);
    let tile_class = cn(&[
        "relative z-10 pt-0.5 transition-[opacity,scale] duration-300 ease-(--ease-out-strong)",
        rail_tone_of(look.state),
        landing,
    ]);
    let is_holding = look.state == StationState::Holding;
    let is_ticking = is_holding && is_live;
    let name_class = cn(&["text-[13px] font-medium", upcoming_class_of(look.state)]);
    let state_word = look.state.word();
    rsx! {
        li { class: "relative flex gap-3 pb-5 last:pb-0",
            if has_rail {
                span {
                    "aria-hidden": "true",
                    class: "bg-border absolute start-[11.5px] top-7 bottom-1 w-px",
                    for key in travelling_key {
                        TravellingTask { key: "{key}", color }
                    }
                }
            }
            for key in [received_key] {
                span { key: "{key}", class: tile_class.clone(),
                    AgentTile { name: agent.name.clone(), series: agent.series }
                }
            }
            div { class: "min-w-0 flex-1",
                if look.is_next {
                    NextStation {
                        station: look.station.clone(),
                        giver: look.giver.clone(),
                        candidates: look.candidates.clone(),
                        is_reassign_pressed,
                        on_reassign,
                        on_interaction_change,
                    }
                } else {
                    div { class: "flex min-h-7 items-baseline justify-between gap-3",
                        p { class: name_class,
                            WordRoll { text: agent.name.clone() }
                        }
                        p { class: "text-muted-foreground flex items-baseline gap-1.5 text-xs",
                            WordRoll {
                                text: state_word,
                                labels: labels_of(&STATE_WORDS),
                            }
                            if let Some(timing) = look.timing {
                                LiveDuration {
                                    item: timing,
                                    is_running: is_ticking,
                                    class: "inline-block min-w-8 text-end",
                                }
                            }
                        }
                    }
                }
                for row in reassigned_list.rows() {
                    ReassignedNote {
                        key: "{row.key}",
                        agent: row.item,
                        presence: row.presence,
                        motion: row_motion,
                    }
                }
                for row in handoff_list.rows() {
                    HandoffRow {
                        key: "{row.key}",
                        shown: row.item,
                        presence: row.presence,
                        motion: row_motion,
                    }
                }
            }
        }
    }
}

/// The note that the person moved the station, entering, at rest or
/// leaving.
#[component]
fn ReassignedNote(agent: RunAgent, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        p {
            class: "text-muted-foreground overflow-hidden text-xs",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            span { class: "block pt-1", "Reassigned by you, was {agent.name}" }
        }
    }
}

/// A hand-off's block, entering, at rest or leaving.
#[component]
fn HandoffRow(shown: ShownHandoff, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        div {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            HandoffBlock { handoff: shown.handoff, receiver: shown.receiver }
        }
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

/// The parts this component shares with others of its category.
pub mod parts;
