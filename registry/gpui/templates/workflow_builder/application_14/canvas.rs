use std::collections::BTreeMap;

use gpui::{KeyDownEvent, Role, ScrollEvent as WheelEvent};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::prelude::*;

use super::canvas_frame::{arrow_offset_of, dot_grid, plane_place_of};
use super::catalog::PaletteEntry;
use super::edges::EdgeLayer;
use super::flow::{output_labels_of, placement_of, walk_of};
use super::flow_step::{FlowStep, is_waiting_of};
use super::insert_button::InsertButton;
use super::layout;
use super::layout::{FlowLayout, InsertPoint, box_of};
use super::model::{InsertAt, Workflow};
use super::run::{Decision, Run, live_id_of};
use super::use_focus_later::focus_node;
use super::use_viewport::Viewport;

fn frame_look() -> Look {
    Look::new()
        .relative()
        .min_h_0()
        .min_w_0()
        .flex_1()
        .cursor_grab()
        .self_stretch()
        .overflow_hidden()
        .select_none()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
        .active(|look| look.cursor_grabbing())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HistoryKey {
    Undo,
    Redo,
}

fn history_key_of(event: &KeyDownEvent, is_typing: bool) -> Option<HistoryKey> {
    if is_typing {
        return None;
    }
    let modifiers = event.keystroke.modifiers;
    let has_modifier = modifiers.control || modifiers.platform;
    if !has_modifier {
        return None;
    }
    let key_name = html::key_of(&event).to_string();
    let key = key_name.to_lowercase();
    if key == "y" {
        return Some(HistoryKey::Redo);
    }
    if key != "z" {
        return None;
    }
    if modifiers.shift {
        return Some(HistoryKey::Redo);
    }
    Some(HistoryKey::Undo)
}

fn is_remove_key(key: &WebKey) -> bool {
    let is_delete = *key == WebKey::Delete;
    let is_backspace = *key == WebKey::Backspace;
    is_delete || is_backspace
}

fn inserts_by_step_of(layout: &FlowLayout) -> BTreeMap<Option<String>, Vec<InsertPoint>> {
    let mut by_step: BTreeMap<Option<String>, Vec<InsertPoint>> = BTreeMap::new();
    for insert in &layout.inserts {
        let held = by_step.entry(insert.after_id.clone()).or_default();
        held.push(insert.clone());
    }
    by_step
}

/// The plane of the canvas. It stays hidden until the view is placed.
fn plane_look(viewport: Viewport, layout: &FlowLayout) -> Look {
    let plane = Look::new()
        .absolute()
        .top_0()
        .left_0()
        .origin(0.0, 0.0)
        .w(px(layout.width as f32))
        .h(px(layout.height as f32));
    let place = plane_place_of(viewport.store.get());
    if viewport.is_ready() {
        return cn([plane, place]);
    }
    cn([plane, place, Look::new().invisible()])
}

fn area_of(layout: CopyValue<FlowLayout>, id: &str) -> Option<layout::Box> {
    layout.with(|layout| box_of(layout, id).cloned())
}

pub struct Canvas {
    key: Key,
    workflow: Workflow,
    layout: FlowLayout,
    viewport: Viewport,
    run: Run,
    selected_id: Option<String>,
    arrived_id: Option<String>,
    has_edits: bool,
    pressed: Option<&'static str>,
    on_select: EventHandler<(String, bool)>,
    on_remove: EventHandler<String>,
    on_duplicate: EventHandler<String>,
    on_rename: EventHandler<(String, String)>,
    on_insert: EventHandler<(InsertAt, PaletteEntry)>,
    on_decide: EventHandler<Decision>,
    on_undo: EventHandler<()>,
    on_redo: EventHandler<()>,
}

component!(Canvas);

#[allow(dead_code)]
impl Canvas {
    #[track_caller]
    pub fn new(workflow: Workflow, layout: FlowLayout, viewport: Viewport, run: Run) -> Self {
        Self {
            key: Key::here(),
            workflow,
            layout,
            viewport,
            run,
            selected_id: None,
            arrived_id: None,
            has_edits: false,
            pressed: None,
            on_select: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
            on_duplicate: Callback::new(|_| {}),
            on_rename: Callback::new(|_| {}),
            on_insert: Callback::new(|_| {}),
            on_decide: Callback::new(|_| {}),
            on_undo: Callback::new(|_| {}),
            on_redo: Callback::new(|_| {}),
        }
    }

    pub fn selected_id(mut self, selected_id: Option<String>) -> Self {
        self.selected_id = selected_id;
        self
    }

    pub fn arrived_id(mut self, arrived_id: Option<String>) -> Self {
        self.arrived_id = arrived_id;
        self
    }

    pub fn has_edits(mut self, has_edits: bool) -> Self {
        self.has_edits = has_edits;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn((String, bool)) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }

    pub fn on_duplicate(mut self, on_duplicate: impl Fn(String) + 'static) -> Self {
        self.on_duplicate = Callback::new(on_duplicate);
        self
    }

    pub fn on_rename(mut self, on_rename: impl Fn((String, String)) + 'static) -> Self {
        self.on_rename = Callback::new(on_rename);
        self
    }

    pub fn on_insert(mut self, on_insert: impl Fn((InsertAt, PaletteEntry)) + 'static) -> Self {
        self.on_insert = Callback::new(on_insert);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(Decision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }

    pub fn on_undo(mut self, on_undo: impl Fn(()) + 'static) -> Self {
        self.on_undo = Callback::new(on_undo);
        self
    }

    pub fn on_redo(mut self, on_redo: impl Fn(()) + 'static) -> Self {
        self.on_redo = Callback::new(on_redo);
        self
    }
}

impl RenderOnce for Canvas {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            workflow,
            layout,
            viewport,
            run,
            selected_id,
            arrived_id,
            has_edits,
            pressed,
            on_select,
            on_remove,
            on_duplicate,
            on_rename,
            on_insert,
            on_decide,
            on_undo,
            on_redo,
            ..
        } = self;

        let renaming_id = use_signal(window, cx, || None::<String>);
        let is_frame_focused = use_signal(window, cx, || false);
        let latest = use_hook(window, cx, || CopyValue::new(layout.clone()));
        latest.set(layout.clone());
        let last_token = use_hook(window, cx, || CopyValue::new(run.token));
        let placed_steps = walk_of(&workflow);
        let labels = output_labels_of(&workflow);
        let inserts_by_step = inserts_by_step_of(&layout);
        let total = placed_steps.len();
        let live_id = live_id_of(&run);
        let token = run.token;
        let live_run = live_id.as_ref().and_then(|id| run.steps.get(id));
        let has_card = is_waiting_of(live_run);
        use_reactive_effect(window, cx, token, move |token| {
            let before = last_token.get();
            last_token.set(token);
            if before == token {
                return;
            }
            if token == 0 {
                viewport.go_home();
                return;
            }
            viewport.start_following();
        });
        use_reactive_effect(
            window,
            cx,
            (live_id, has_card),
            move |(live_id, has_card)| {
                let area = live_id.and_then(|id| area_of(latest, &id));
                if let Some(area) = area {
                    viewport.follow(area, has_card);
                }
            },
        );
        use_reactive_effect(window, cx, arrived_id.clone(), move |arrived_id| {
            let area = arrived_id.and_then(|id| area_of(latest, &id));
            if let Some(area) = area {
                viewport.reveal(area);
            }
        });

        let reveal_step = move |id: String| {
            if let Some(area) = area_of(latest, &id) {
                viewport.reveal(area);
            }
        };
        let settle_rename = {
            let renaming_id = renaming_id.clone();
            move |(id, name, is_from_key): (String, Option<String>, bool)| {
                renaming_id.set(None);
                if let Some(name) = name {
                    on_rename.call((id.clone(), name));
                }
                if is_from_key {
                    focus_node(&id);
                }
            }
        };
        let start_rename = {
            let renaming_id = renaming_id.clone();
            move |id: String| renaming_id.set(Some(id))
        };
        let removable_id = selected_id.clone();
        let handle_keys = {
            let is_frame_focused = is_frame_focused.clone();
            let on_remove = on_remove.clone();
            let renaming_id = renaming_id.clone();
            let viewport = viewport.clone();
            move |event: KeyDownEvent| {
                let is_typing = renaming_id.peek().is_some();
                let history_key = history_key_of(&event, is_typing);
                if let Some(history_key) = history_key {
                    prevent_default();
                    match history_key {
                        HistoryKey::Undo => on_undo.call(()),
                        HistoryKey::Redo => on_redo.call(()),
                    }
                    return;
                }
                let is_on_canvas = *is_frame_focused.peek();
                if !is_on_canvas {
                    return;
                }
                let key = html::key_of(&event);
                let key_name = key.to_string();
                if let Some(offset) = arrow_offset_of(&key_name) {
                    prevent_default();
                    viewport.pan_by(offset.x, offset.y);
                    return;
                }
                if !is_remove_key(&key) {
                    return;
                }
                let Some(selected) = removable_id.clone() else {
                    return;
                };
                prevent_default();
                on_remove.call(selected);
            }
        };
        let renaming = renaming_id();
        let steps = placed_steps.into_iter().filter_map(|placed| {
            let step_id = placed.step.id().to_string();
            let area = box_of(&layout, &step_id)?.clone();
            let key_of_step = Some(step_id.clone());
            let inserts = inserts_by_step.get(&key_of_step).cloned();
            let step_run = run.steps.get(&step_id).cloned();
            let is_selected = selected_id.as_deref() == Some(step_id.as_str());
            let is_arrived = arrived_id.as_deref() == Some(step_id.as_str());
            let is_renaming = renaming.as_deref() == Some(step_id.as_str());
            let shown = FlowStep::new(
                placed,
                area,
                inserts.unwrap_or_default(),
                workflow.clone(),
                run.sample_id,
                viewport.approval_probe(),
            )
            .key(step_id)
            .total(total)
            .step_run(step_run)
            .is_selected(is_selected)
            .is_arrived(is_arrived)
            .is_renaming(is_renaming)
            .pressed(pressed)
            .on_select({
                let on_select = on_select.clone();
                move |event| on_select.call(event)
            })
            .on_remove({
                let on_remove = on_remove.clone();
                move |event| on_remove.call(event)
            })
            .on_duplicate({
                let on_duplicate = on_duplicate.clone();
                move |event| on_duplicate.call(event)
            })
            .on_insert({
                let on_insert = on_insert.clone();
                move |event| on_insert.call(event)
            })
            .on_decide({
                let on_decide = on_decide.clone();
                move |event| on_decide.call(event)
            })
            .on_reveal(reveal_step)
            .on_start_rename(start_rename)
            .on_settle_rename(settle_rename.clone())
            .into_any_element();
            Some(shown)
        });
        let loose_inserts = inserts_by_step.get(&None).cloned();
        let loose_inserts = loose_inserts.unwrap_or_default();
        let loose_buttons = loose_inserts.into_iter().map(|insert| {
            let placement = placement_of(&workflow, &insert.at);
            let at = insert.at;
            let pick = {
                let on_insert = on_insert.clone();
                move |entry: PaletteEntry| on_insert.call((at.clone(), entry))
            };
            InsertButton::new()
                .key(insert.id.clone())
                .x(insert.x)
                .y(insert.y)
                .placement(placement)
                .on_pick(pick)
                .into_any_element()
        });
        let frame_label = format!("{}, workflow canvas", workflow.name);
        let frame = html::tag()
            .look(frame_look())
            .role(Role::Group)
            .tabindex(0)
            .data("canvas-frame", true)
            .aria_label(frame_label)
            .on_key_down(handle_keys)
            .on_focus({
                let is_frame_focused = is_frame_focused.clone();
                move |_| is_frame_focused.set(true)
            })
            .on_blur(move |_| is_frame_focused.set(false))
            .captures_pointer(true)
            .on_pointer_down(move |event| viewport.start_pan(&event))
            .on_pointer_move(move |event| viewport.pan(&event))
            .on_pointer_up(move |_| viewport.end_pan())
            .on_wheel(move |event: WheelEvent| {
                if viewport.take_wheel(&event) {
                    stop_propagation();
                }
            })
            .child(dot_grid(viewport.store.get()))
            .child(
                div()
                    .look(plane_look(viewport, &layout))
                    .children(
                        EdgeLayer::new(layout.clone(), run.clone())
                            .labels(labels)
                            .arrived_id(arrived_id.clone())
                            .has_edits(has_edits)
                            .roots(window, cx),
                    )
                    .child(
                        div()
                            .id("steps")
                            .role(Role::List)
                            .aria_label("Steps, in the order of the flow")
                            .children(steps),
                    )
                    .children(loose_buttons),
            )
            .when(
                total == 0,
                |parent| {
                    parent
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pointer_events_none()
                                        .absolute()
                                        .left_6()
                                        .right_6()
                                        .top_1_2()
                                        .text_center()
                                        .text_size(px(13.0)),
                                )
                                .child(
                                    "This workflow has no step. Add one from the palette, or with the plus above",
                                ),
                        )
                },
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(
                        "The arrow keys move the canvas. Tab walks the steps in the order of the flow, Enter opens the setup of a step, Delete removes it",
                    ),
            )
            .child(viewport.frame_probe().probe());
        div()
            .flex()
            .min_h_0()
            .min_w_0()
            .flex_1()
            .self_stretch()
            .on_pinch(move |event, _, cx| {
                cx.stop_propagation();
                viewport.take_pinch(event);
            })
            .child(frame)
    }
}
