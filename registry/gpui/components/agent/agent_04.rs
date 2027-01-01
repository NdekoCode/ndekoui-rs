use gpui::{Role, point, px};
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, GripVerticalIcon, LoaderIcon, ShuffleIcon};
use ndekoui_gpui::json::JsonValue;
use ndekoui_gpui::menu::MenuTrigger;
use ndekoui_gpui::motion::{
    DragDirection, DragElastic, DragOptions, PanInfo, Point, PresenceMode, PresenceMotion,
    PresenceRow, use_drag, use_presence_list, use_row_presence,
};
use ndekoui_gpui::page;
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::time::now_ms;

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
    DropdownMenuRadioGroup, DropdownMenuRadioItem,
};
use crate::components::ui::live_duration::{ClockGate, LiveDuration};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use super::parts::agent_tile::{AgentTile, AgentTileSize};
use super::parts::crew::{RUN_TITLE, coder, crew, planner, researcher, writer};

fn task_travel_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .transition(Moves::MOVE, 1100, Curve::InOutStrong)
        .starting(|look| look.translate_y(relative(-1.0)))
}

fn tile_landing_look() -> Look {
    Look::new().starting(|look| look.scale(1.1).opacity(0.55))
}

const DRAG_SCALE: f32 = 1.03;

fn drag_card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .z(20)
        .flex()
        .cursor_grab()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .py_1p5()
        .pl_1()
        .pr_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .active(|look| look.cursor_grabbing())
}

const LOOP_AFTER_MS: f64 = 3000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandoffItem {
    pub id: &'static str,
    pub label: &'static str,
    pub is_passed: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RelayStation {
    pub id: String,
    pub agent: RunAgent,
    pub reassigned_from: Option<RunAgent>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HandoffEntry {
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

fn tail_style_of(color: Hsla) -> Look {
    let start = (color.opacity(0.0), 0.0);
    let end = (color, 1.0);
    Look::new().gradient(180.0, &[start, end])
}

struct TravellingTask {
    key: Key,
    color: Hsla,
}

component!(TravellingTask);

impl TravellingTask {
    #[track_caller]
    pub fn new(color: Hsla) -> Self {
        Self {
            key: Key::here(),
            color,
        }
    }
}

impl RenderOnce for TravellingTask {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { color, .. } = self;

        let tail_style = tail_style_of(color);
        let box_style = Look::new().bg(color);
        div()
            .look(
                Look::new()
                    .absolute()
                    .left_neg_1p5()
                    .right_neg_1p5()
                    .top_0()
                    .bottom_0()
                    .overflow_hidden(),
            )
            .child(
                div()
                    .look(task_travel_look())
                    .child(
                        div().look(cn([
                            Look::new()
                                .absolute()
                                .bottom(px(9.0))
                                .left_1_2()
                                .h_8()
                                .w_px()
                                .translate_x(relative(-0.5)),
                            tail_style,
                        ])),
                    )
                    .child(
                        div().look(cn([
                            Look::new()
                                .absolute()
                                .bottom_0()
                                .left_1_2()
                                .size(px(9.0))
                                .translate_x(relative(-0.5))
                                .rounded(px(3.0)),
                            box_style,
                        ])),
                    ),
            )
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

async fn drop_target_at(point: Point) -> Option<String> {
    let script = drop_target_at_script();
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

fn delivery_glyph_of(is_running: bool) -> AnyElement {
    if is_running {
        return LoaderIcon::new()
            .look(Look::new().size_3p5().animate(Animation::Spin))
            .into_any_element();
    }
    CheckIcon::new()
        .look(
            Look::new()
                .text_color(theme().success_foreground)
                .size_3p5(),
        )
        .into_any_element()
}

struct ItemChip {
    key: Key,
    item: HandoffItem,
}

component!(ItemChip);

impl ItemChip {
    #[track_caller]
    pub fn new(item: HandoffItem) -> Self {
        Self {
            key: Key::here(),
            item,
        }
    }
}

impl RenderOnce for ItemChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { item, .. } = self;

        if item.is_passed {
            return div()
                .look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.05))
                        .flex()
                        .h_6()
                        .items_center()
                        .rounded(theme().radius_md)
                        .px_2()
                        .text_xs()
                        .line_height(rems(1.0))
                        .dark(|look| look.bg(theme().foreground.opacity(0.08))),
                )
                .child(item.label)
                .into_any_element();
        }
        div()
            .look(
                Look::new()
                    .bg(theme().destructive.opacity(0.06))
                    .flex()
                    .h_6()
                    .items_center()
                    .gap_1p5()
                    .rounded(theme().radius_md)
                    .px_2()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_decoration_color(theme().muted_foreground.opacity(0.7))
                            .line_through(),
                    )
                    .child(item.label),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().destructive_ink))
                    .child("Not passed"),
            )
            .into_any_element()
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

struct HandoffBlock {
    key: Key,
    handoff: HandoffEntry,
    receiver: RunAgent,
}

component!(HandoffBlock);

impl HandoffBlock {
    #[track_caller]
    pub fn new(handoff: HandoffEntry, receiver: RunAgent) -> Self {
        Self {
            key: Key::here(),
            handoff,
            receiver,
        }
    }
}

impl RenderOnce for HandoffBlock {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            handoff, receiver, ..
        } = self;

        let is_running = handoff.call.status == CallStatus::Running;
        let status_key = handoff.call.status.name();
        let delivery_word = delivery_word_of(is_running);
        let lost_count = lost_count_of(&handoff.items);
        let has_lost = lost_count > 0;
        let context_label = context_label_of(&handoff.items);
        let lost_text = count_of(lost_count, "item", None);
        let label = handoff.call.label.clone();
        let receiver_name = receiver.name.clone();
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.025))
                    .mt_2()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .rounded(theme().radius_lg)
                    .p_3()
                    .dark(|look| look.bg(theme().foreground.opacity(0.04))),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        Swap::new()
                            .look(Look::new().size_3p5())
                            .swap_key(status_key)
                            .content(move || delivery_glyph_of(is_running)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_baseline().gap_1())
                            .child(
                                WordRoll::new()
                                    .text(delivery_word)
                                    .labels(labels_of(&DELIVERY_WORDS)),
                            )
                            .child(WordRoll::new().text(receiver_name.clone())),
                    ),
            )
            .child(
                div()
                    .look(Look::new().text_size(px(13.0)).line_height(rems(1.25)))
                    .child(format!("“{label}”")),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_1p5())
                    .role(Role::List)
                    .aria_label(context_label)
                    .children(
                        handoff
                            .items
                            .into_iter()
                            .map(|item| div().id(item.id).child(ItemChip::new(item))),
                    ),
            )
            .when(has_lost, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.25)),
                        )
                        .child(format!("{lost_text} did not make it to {receiver_name}.")),
                )
            })
    }
}

fn drag_scale_of(is_dragging: bool, should_reduce_motion: bool) -> f32 {
    let is_lifted = is_dragging && !should_reduce_motion;
    if is_lifted {
        return DRAG_SCALE;
    }
    1.0
}

fn card_style_of(scale: f32, has_dragged: bool) -> Look {
    let scaled = Look::new().scale(scale);
    if !has_dragged {
        return scaled;
    }
    scaled.transition(Moves::MOVE, 300, Curve::OutStrong)
}

fn dragging_look_of(is_dragging: bool) -> Look {
    if is_dragging {
        return Look::new().surface_raised();
    }
    Look::new()
}

fn over_look_of(is_over: bool) -> Look {
    if is_over {
        return Look::new()
            .ring(px(2.0), theme().primary.opacity(0.4))
            .scale(1.05);
    }
    Look::new()
}

fn options_of(station: &RelayStation, candidates: &[RunAgent]) -> Vec<RunAgent> {
    let mut options = vec![station.agent.clone()];
    options.extend_from_slice(candidates);
    options
}

#[derive(Clone)]
struct DropChip {
    agent: RunAgent,
    look: Look,
}

fn drop_chips_of(candidates: &[RunAgent], over_id: Option<&str>) -> Vec<DropChip> {
    let chips = candidates.iter().map(|agent| {
        let is_over = over_id == Some(agent.id.as_str());
        let over_look = over_look_of(is_over);
        let look = cn([
            Look::new().rounded(theme().radius_md).transition(
                Moves::MOVE | Moves::SHADOW,
                150,
                Curve::OutStrong,
            ),
            over_look,
        ]);
        DropChip {
            agent: agent.clone(),
            look,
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

struct NextStation {
    key: Key,
    station: RelayStation,
    giver: Option<RunAgent>,
    candidates: Vec<RunAgent>,
    is_reassign_pressed: bool,
    on_reassign: Option<EventHandler<(String, String)>>,
    on_interaction_change: Option<EventHandler<bool>>,
}

component!(NextStation);

impl NextStation {
    #[track_caller]
    pub fn new(station: RelayStation, candidates: Vec<RunAgent>) -> Self {
        Self {
            key: Key::here(),
            station,
            giver: None,
            candidates,
            is_reassign_pressed: false,
            on_reassign: None,
            on_interaction_change: None,
        }
    }

    pub fn giver(mut self, giver: RunAgent) -> Self {
        self.giver = Some(giver);
        self
    }

    pub fn is_reassign_pressed(mut self, is_reassign_pressed: bool) -> Self {
        self.is_reassign_pressed = is_reassign_pressed;
        self
    }

    pub fn on_reassign(mut self, on_reassign: impl Fn((String, String)) + 'static) -> Self {
        self.on_reassign = Some(Callback::new(on_reassign));
        self
    }

    pub fn on_interaction_change(mut self, on_interaction_change: impl Fn(bool) + 'static) -> Self {
        self.on_interaction_change = Some(Callback::new(on_interaction_change));
        self
    }
}

impl RenderOnce for NextStation {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            station,
            giver,
            candidates,
            is_reassign_pressed,
            on_reassign,
            on_interaction_change,
            ..
        } = self;

        let is_dragging = use_signal(window, cx, || false);
        let has_dragged = use_signal(window, cx, || false);
        let over_id = use_signal(window, cx, || None::<String>);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let tell_interaction = move |is_interacting: bool| {
            if let Some(on_interaction_change) = on_interaction_change.clone() {
                on_interaction_change.call(is_interacting);
            }
        };
        let dropped_station_id = station.id.clone();
        let start_drag = use_callback(window, cx, {
            let has_dragged = has_dragged.clone();
            let is_dragging = is_dragging.clone();
            let tell_interaction = tell_interaction.clone();
            move |_: PanInfo| {
                is_dragging.set(true);
                has_dragged.set(true);
                tell_interaction(true);
            }
        });
        let track_drag = use_callback(window, cx, {
            let is_dragging = is_dragging.clone();
            let over_id = over_id.clone();
            move |info: PanInfo| {
                spawn({
                    let is_dragging = is_dragging.clone();
                    let over_id = over_id.clone();
                    async move {
                        let target = drop_target_at(info.point).await;
                        let is_still_dragging = *is_dragging.peek();
                        if is_still_dragging {
                            over_id.set(target);
                        }
                    }
                });
            }
        });
        let end_drag = use_callback(window, cx, {
            let is_dragging = is_dragging.clone();
            let on_reassign = on_reassign.clone();
            let over_id = over_id.clone();
            let tell_interaction = tell_interaction.clone();
            move |info: PanInfo| {
                is_dragging.set(false);
                over_id.set(None);
                tell_interaction(false);
                let station_id = dropped_station_id.clone();
                spawn({
                    let on_reassign = on_reassign.clone();
                    async move {
                        let target = drop_target_at(info.point).await;
                        let Some(target) = target else {
                            return;
                        };
                        if let Some(on_reassign) = on_reassign {
                            on_reassign.call((station_id, target));
                        }
                    }
                });
            }
        });
        let drag = use_drag(
            window,
            cx,
            DragOptions {
                elastic: DragElastic::Uniform(0.18),
                has_momentum: false,
                snaps_to_origin: true,
                listens: false,
                on_start: Some(start_drag),
                on_drag: Some(track_drag),
                on_end: Some(end_drag),
                ..DragOptions::new(Some(DragDirection::Both))
            },
        );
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
            if let Some(on_reassign) = on_reassign.clone() {
                on_reassign.call((picked_station_id.clone(), agent.id.clone()));
            }
        };
        let dragging = is_dragging();
        let card_look = cn([drag_card_look(), dragging_look_of(dragging)]);
        let scale = drag_scale_of(dragging, should_reduce_motion());
        let card_style = card_style_of(scale, has_dragged());
        let button = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
        let pressed = pressed_quiet_of(is_reassign_pressed);
        let trigger_look = cn([
            button,
            Look::new().text_color(theme().muted_foreground).mr_neg_1(),
            pressed,
        ]);
        let menu_options = options_of(&station, &candidates);
        let over = over_id();
        let drop_chips = drop_chips_of(&candidates, over.as_deref());
        let hint = hint_of(giver.as_ref(), &station);
        let agent_name = station.agent.name.clone();
        let picked_id = station.agent.id.clone();
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(cn([card_look, card_style]))
                    .on_mouse_down(MouseButton::Left, move |event, _, _| drag.start(event))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .size_7()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center(),
                            )
                            .data("aria-hidden", true)
                            .child(GripVerticalIcon::new().look(Look::new().size_4())),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(WordRoll::new().text(agent_name)),
                    )
                    .child(
                        DropdownMenu::new()
                            .on_open_change(move |is_open: bool| tell_interaction(is_open))
                            .child(
                                MenuTrigger::new()
                                    .look(trigger_look)
                                    .on_pointer_down(|_| stop_propagation())
                                    .child(ShuffleIcon::new())
                                    .child("Reassign"),
                            )
                            .child(
                                DropdownMenuContent::new().align(Align::End).child(
                                    DropdownMenuGroup::new()
                                        .child(
                                            DropdownMenuGroupLabel::new()
                                                .child("Who takes it next"),
                                        )
                                        .child(
                                            DropdownMenuRadioGroup::new()
                                                .value(picked_id)
                                                .on_value_change(change_agent)
                                                .children(menu_options.into_iter().map(|option| {
                                                    DropdownMenuRadioItem::new()
                                                        .key(option.id.clone())
                                                        .value(option.id.clone())
                                                        .child(
                                                            AgentTile::new(option.series)
                                                                .name(option.name.clone())
                                                                .size(AgentTileSize::Sm),
                                                        )
                                                        .child(option.name.clone())
                                                })),
                                        ),
                                ),
                            ),
                    )
                    .carried(drag),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_1p5())
                    .data("aria-hidden", true)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Or drop it on"),
                    )
                    .children(drop_chips.into_iter().map(|chip| {
                        let agent_id = &chip.agent.id;
                        let drop_mark = format!("drop-agent={agent_id}");
                        html::tag()
                            .id(agent_id.clone())
                            .data(drop_mark, true)
                            .look(chip.look.clone())
                            .child(
                                Chip::new()
                                    .look(Look::new().h_6())
                                    .color(series_color_of(chip.agent.series))
                                    .child(chip.agent.name.clone()),
                            )
                    })),
            )
            .when_some(hint, |parent, hint| {
                parent.child(div().look(Look::new().sr_only()).child(hint))
            })
    }
}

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

fn rail_tone_of(state: StationState) -> Look {
    if state == StationState::Upcoming {
        return Look::new().opacity(0.55);
    }
    Look::new().opacity(1.0)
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

fn landing_of(is_received: bool, was_received_at_first: bool) -> Look {
    let is_landing = is_received && !was_received_at_first;
    if is_landing {
        return tile_landing_look();
    }
    Look::new()
}

fn upcoming_look_of(state: StationState) -> Look {
    if state == StationState::Upcoming {
        return Look::new().text_color(theme().muted_foreground);
    }
    Look::new()
}

#[derive(Clone, Debug, PartialEq)]
struct ShownHandoff {
    handoff: HandoffEntry,
    receiver: RunAgent,
}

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

pub struct Agent04 {
    key: Key,
}

component!(Agent04);
ndekoui_gpui::default_new!(Agent04);

#[allow(dead_code)]
impl Agent04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Agent04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let message = use_signal(window, cx, String::new);
        let session = use_session(window, cx, session_config());
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let handoffs = entries_of(&state.run.calls);
        let is_ended = state.run.ended_at.is_some();
        let can_replay = is_ended && !is_autoplaying;
        let is_live = state.run.status == RunStatus::Running;
        let run_message = announcement_of(&state);
        let spoken = spoken_unless(is_autoplaying, &run_message).to_string();
        let is_reassign_pressed = session.pressed() == Some("reassign");
        let kept = use_kept_height(window, cx);
        let title = state.run.title.clone();
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .flex()
                    .min_h(rems(47.0))
                    .w_full()
                    .max_w(rems(30.0))
                    .flex_col()
                    .gap_2(),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .flex_col()
                            .gap_4()
                            .rounded(theme().radius_xl)
                            .p_4()
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))]),
                    )
                    .role(Role::Region)
                    .aria_label("Hand-offs")
                    .child(
                        div()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Who handed what to whom"),
                            ),
                    )
                    .child(
                        ClockGate::new().is_active(session.is_in_view()).child(
                            AgentHandoff::new(state.stations, handoffs, crew())
                                .when_some(state.run.started_at, |parent, started_at| {
                                    parent.started_at(started_at)
                                })
                                .when_some(state.run.ended_at, |parent, ended_at| {
                                    parent.ended_at(ended_at)
                                })
                                .is_live(is_live)
                                .on_reassign({
                                    let message = message.clone();
                                    let session = session.clone();
                                    move |(station_id, agent_id): (String, String)| {
                                        let Some(agent) = crew_member_of(&agent_id) else {
                                            return;
                                        };
                                        session.act(RelayAction::Reassign {
                                            station_id,
                                            agent_id,
                                        });
                                        message.set(format!(
                                            "The next station goes to {}",
                                            agent.name
                                        ));
                                    }
                                })
                                .on_interaction_change({
                                    let session = session.clone();
                                    move |is_interacting: bool| {
                                        session.act(RelayAction::Interact(is_interacting))
                                    }
                                })
                                .is_reassign_pressed(is_reassign_pressed),
                        ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center().justify_end())
                    .child(ReplayButton::new().is_shown(can_replay).on_replay({
                        let message = message.clone();
                        let session = session.clone();
                        move |_| {
                            message.set(String::new());
                            session.restart();
                        }
                    })),
            )
            .child(LiveRegion::new().message(spoken))
            .child(LiveRegion::new().message(message()))
            .child(session.probe())
            .child(kept.probe())
    }
}

struct AgentHandoff {
    key: Key,
    stations: Vec<RelayStation>,
    handoffs: Vec<HandoffEntry>,
    agents: Vec<RunAgent>,
    started_at: Option<f64>,
    ended_at: Option<f64>,
    is_live: bool,
    on_reassign: Option<EventHandler<(String, String)>>,
    on_interaction_change: Option<EventHandler<bool>>,
    is_reassign_pressed: bool,
    look: Option<Look>,
}

component!(AgentHandoff);

impl AgentHandoff {
    #[track_caller]
    pub fn new(
        stations: Vec<RelayStation>,
        handoffs: Vec<HandoffEntry>,
        agents: Vec<RunAgent>,
    ) -> Self {
        Self {
            key: Key::here(),
            stations,
            handoffs,
            agents,
            started_at: None,
            ended_at: None,
            is_live: false,
            on_reassign: None,
            on_interaction_change: None,
            is_reassign_pressed: false,
            look: None,
        }
    }

    pub fn started_at(mut self, started_at: f64) -> Self {
        self.started_at = Some(started_at);
        self
    }

    pub fn ended_at(mut self, ended_at: f64) -> Self {
        self.ended_at = Some(ended_at);
        self
    }

    pub fn is_live(mut self, is_live: bool) -> Self {
        self.is_live = is_live;
        self
    }

    pub fn on_reassign(mut self, on_reassign: impl Fn((String, String)) + 'static) -> Self {
        self.on_reassign = Some(Callback::new(on_reassign));
        self
    }

    pub fn on_interaction_change(mut self, on_interaction_change: impl Fn(bool) + 'static) -> Self {
        self.on_interaction_change = Some(Callback::new(on_interaction_change));
        self
    }

    pub fn is_reassign_pressed(mut self, is_reassign_pressed: bool) -> Self {
        self.is_reassign_pressed = is_reassign_pressed;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for AgentHandoff {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            stations,
            handoffs,
            agents,
            started_at,
            ended_at,
            is_live,
            on_reassign,
            on_interaction_change,
            is_reassign_pressed,
            look,
            ..
        } = self;

        let has_started = started_at.is_some();
        let first_received_ids = use_hook(window, cx, || {
            received_ids_of(&stations, &handoffs, has_started)
        });
        let relay = RelayView {
            stations,
            handoffs,
            agents,
            started_at,
            ended_at,
        };
        let stations = looks_of(&relay);
        let caller_look = look.unwrap_or_default();
        let list_look = cn([Look::new().flex().flex_col(), caller_look]);
        div()
            .look(list_look)
            .role(Role::List)
            .aria_label("Relay of agents")
            .children(stations.into_iter().map(|station_look| {
                let station_id = station_look.station.id.clone();
                StationRow::new(station_look, first_received_ids.clone())
                    .key(station_id)
                    .is_live(is_live)
                    .is_reassign_pressed(is_reassign_pressed)
                    .when_some(on_reassign.clone(), |parent, on_reassign| {
                        parent.on_reassign(move |event| on_reassign.call(event))
                    })
                    .when_some(
                        on_interaction_change.clone(),
                        |parent, on_interaction_change| {
                            parent.on_interaction_change(move |event| {
                                on_interaction_change.call(event)
                            })
                        },
                    )
            }))
    }
}

struct StationRow {
    key: Key,
    look: StationLook,
    first_received_ids: Vec<String>,
    is_live: bool,
    is_reassign_pressed: bool,
    on_reassign: Option<EventHandler<(String, String)>>,
    on_interaction_change: Option<EventHandler<bool>>,
}

component!(StationRow);

impl StationRow {
    #[track_caller]
    pub fn new(look: StationLook, first_received_ids: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            look,
            first_received_ids,
            is_live: false,
            is_reassign_pressed: false,
            on_reassign: None,
            on_interaction_change: None,
        }
    }

    pub fn is_live(mut self, is_live: bool) -> Self {
        self.is_live = is_live;
        self
    }

    pub fn is_reassign_pressed(mut self, is_reassign_pressed: bool) -> Self {
        self.is_reassign_pressed = is_reassign_pressed;
        self
    }

    pub fn on_reassign(mut self, on_reassign: impl Fn((String, String)) + 'static) -> Self {
        self.on_reassign = Some(Callback::new(on_reassign));
        self
    }

    pub fn on_interaction_change(mut self, on_interaction_change: impl Fn(bool) + 'static) -> Self {
        self.on_interaction_change = Some(Callback::new(on_interaction_change));
        self
    }
}

impl RenderOnce for StationRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            look,
            first_received_ids,
            is_live,
            is_reassign_pressed,
            on_reassign,
            on_interaction_change,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_motion = row_presence_of(should_reduce_motion());
        let reassigned = listed(&look.station.reassigned_from);
        let reassigned_list = use_presence_list(
            window,
            cx,
            &reassigned,
            |agent: &RunAgent| agent.id.clone(),
            PresenceMode::Sync,
        );
        let shown = listed(&look.shown_handoff);
        let handoff_list = use_presence_list(
            window,
            cx,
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
        let tile_look = cn([
            Look::new().relative().z(10).pt_0p5().transition(
                Moves::OPACITY | Moves::MOVE,
                300,
                Curve::OutStrong,
            ),
            rail_tone_of(look.state),
            landing,
        ]);
        let is_holding = look.state == StationState::Holding;
        let is_ticking = is_holding && is_live;
        let name_look = cn([
            Look::new()
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM),
            upcoming_look_of(look.state),
        ]);
        let state_word = look.state.word();
        div()
            .look(
                Look::new()
                    .relative()
                    .flex()
                    .gap_3()
                    .pb_5()
                    .last(|look| look.pb_0()),
            )
            .when(has_rail, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().border)
                                .absolute()
                                .left(px(11.5))
                                .top_7()
                                .bottom_1()
                                .w_px(),
                        )
                        .data("aria-hidden", true)
                        .children(
                            travelling_key
                                .into_iter()
                                .map(|key| TravellingTask::new(color).key(key)),
                        ),
                )
            })
            .children([received_key].into_iter().map(|key| {
                div()
                    .id(key)
                    .look(tile_look.clone())
                    .child(AgentTile::new(agent.series).name(agent.name.clone()))
            }))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .map(|parent| {
                        if look.is_next {
                            return parent.child(
                                NextStation::new(look.station.clone(), look.candidates.clone())
                                    .when_some(look.giver.clone(), |parent, giver| {
                                        parent.giver(giver)
                                    })
                                    .is_reassign_pressed(is_reassign_pressed)
                                    .when_some(on_reassign, |parent, on_reassign| {
                                        parent.on_reassign(move |event| on_reassign.call(event))
                                    })
                                    .when_some(
                                        on_interaction_change,
                                        |parent, on_interaction_change| {
                                            parent.on_interaction_change(move |event| {
                                                on_interaction_change.call(event)
                                            })
                                        },
                                    ),
                            );
                        }
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .min_h_7()
                                        .items_baseline()
                                        .justify_between()
                                        .gap_3(),
                                )
                                .child(
                                    div()
                                        .look(name_look)
                                        .child(WordRoll::new().text(agent.name.clone())),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex()
                                                .items_baseline()
                                                .gap_1p5()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(
                                            WordRoll::new()
                                                .text(state_word)
                                                .labels(labels_of(&STATE_WORDS)),
                                        )
                                        .when_some(look.timing, |parent, timing| {
                                            parent.child(
                                                LiveDuration::new()
                                                    .look(Look::new().min_w_8().text_right())
                                                    .item(timing)
                                                    .is_running(is_ticking),
                                            )
                                        }),
                                ),
                        )
                    })
                    .children(reassigned_list.rows().into_iter().map(|row| {
                        ReassignedNote::new(row.item, row.presence, row_motion).key(row.key.clone())
                    }))
                    .children(handoff_list.rows().into_iter().map(|row| {
                        HandoffRow::new(row.item, row.presence, row_motion).key(row.key.clone())
                    })),
            )
    }
}

struct ReassignedNote {
    key: Key,
    agent: RunAgent,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(ReassignedNote);

impl ReassignedNote {
    #[track_caller]
    pub fn new(agent: RunAgent, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            agent,
            presence,
            motion,
        }
    }
}

impl RenderOnce for ReassignedNote {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            agent,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([
                Look::new()
                    .text_color(theme().muted_foreground)
                    .overflow_hidden()
                    .text_xs()
                    .line_height(rems(1.0)),
                presence.look(),
            ]))
            .child(
                div()
                    .look(Look::new().block().pt_1())
                    .child(format!("Reassigned by you, was {}", agent.name)),
            )
            .carried(presence)
    }
}

struct HandoffRow {
    key: Key,
    shown: ShownHandoff,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(HandoffRow);

impl HandoffRow {
    #[track_caller]
    pub fn new(shown: ShownHandoff, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            shown,
            presence,
            motion,
        }
    }
}

impl RenderOnce for HandoffRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            shown,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(HandoffBlock::new(shown.handoff, shown.receiver))
            .carried(presence)
    }
}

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

#[derive(Clone, Debug, PartialEq)]
struct RelayState {
    run: RunSnapshot,
    stations: Vec<RelayStation>,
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

fn drop_target_at_script() -> Script {
    Script::run(|item| async move {
        let Ok((x, y)) = item.recv::<(f64, f64)>().await else {
            return;
        };
        let point = point(px(x as f32), px(y as f32));
        let agents = page::places_of("[data-drop-agent]");
        let hit = agents
            .into_iter()
            .find(|agent| agent.place.contains(&point));
        let _ = item.send(hit.map(|agent| agent.value));
    })
}
