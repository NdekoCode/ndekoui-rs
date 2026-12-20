use std::collections::BTreeMap;

use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use super::canvas_frame::{arrow_offset_of, grid_style_of, plane_style_of};
use super::catalog::PaletteEntry;
use super::edges::EdgeLayer;
use super::flow::{output_labels_of, placement_of, walk_of};
use super::flow_step::FlowStep;
use super::insert_button::InsertButton;
use super::layout::{FlowLayout, InsertPoint, box_of};
use super::model::{InsertAt, Workflow};
use super::run::{Decision, Run, live_id_of};
use super::use_focus_later::focus_node;
use super::use_viewport::{Viewport, use_shown_view};
use super::viewport::ViewStore;

/// The frame clips its plane without being a scroll container. A step that takes the focus outside
/// a frame that hides its overflow would scroll it, and the plane would no longer sit where the view
/// says. The plane stays hidden until the frame has been measured, so it never shows at the wrong place.
const FRAME: &str = "focus-visible:ring-ring/25 relative min-h-0 min-w-0 flex-1 cursor-grab touch-none self-stretch overflow-clip outline-none select-none focus-visible:ring-[3px] focus-visible:ring-inset active:cursor-grabbing [&:not([data-ready])_[data-plane]]:invisible";

const GRID: &str = "pointer-events-none absolute top-0 left-0 origin-top-left bg-[radial-gradient(circle_at_1px_1px,color-mix(in_oklab,var(--foreground)_16%,transparent)_1px,transparent_1.5px)]";

#[derive(Clone, Copy, PartialEq, Eq)]
enum HistoryKey {
    Undo,
    Redo,
}

/// Ctrl or Cmd with Z undoes, with Shift or with Y it redoes. A field being typed in keeps its own.
fn history_key_of(event: &KeyboardEvent, is_typing: bool) -> Option<HistoryKey> {
    if is_typing {
        return None;
    }
    let modifiers = event.modifiers();
    let has_modifier = modifiers.ctrl() || modifiers.meta();
    if !has_modifier {
        return None;
    }
    let key_name = event.key().to_string();
    let key = key_name.to_lowercase();
    if key == "y" {
        return Some(HistoryKey::Redo);
    }
    if key != "z" {
        return None;
    }
    if modifiers.shift() {
        return Some(HistoryKey::Redo);
    }
    Some(HistoryKey::Undo)
}

fn is_remove_key(key: &Key) -> bool {
    let is_delete = *key == Key::Delete;
    let is_backspace = *key == Key::Backspace;
    is_delete || is_backspace
}

/// The points where a step can be added, by the step the keyboard reaches them after.
fn inserts_by_step_of(layout: &FlowLayout) -> BTreeMap<Option<String>, Vec<InsertPoint>> {
    let mut by_step: BTreeMap<Option<String>, Vec<InsertPoint>> = BTreeMap::new();
    for insert in &layout.inserts {
        let held = by_step.entry(insert.after_id.clone()).or_default();
        held.push(insert.clone());
    }
    by_step
}

/// The dots behind the plane. They follow the view on their own, so a drag draws nothing else again.
#[component]
fn Grid(store: ViewStore, is_drawn: bool) -> Element {
    let shown = use_shown_view(store);
    let view = shown();
    let drawn_view = is_drawn.then_some(view);
    let style = grid_style_of(drawn_view);
    rsx! {
        div { "aria-hidden": "true", style: "{style}", class: GRID }
    }
}

/// The plane of the flow. Only its transform follows the view; what it holds draws again when the
/// flow does.
#[component]
fn Plane(store: ViewStore, width: f64, height: f64, is_drawn: bool, children: Element) -> Element {
    let shown = use_shown_view(store);
    let view = shown();
    let drawn_view = is_drawn.then_some(view);
    let style = plane_style_of(width, height, drawn_view);
    rsx! {
        div {
            "data-plane": "true",
            style: "{style}",
            class: "absolute top-0 left-0 origin-top-left",
            {children}
        }
    }
}

/// The plane of the flow in its frame. The frame is a group named after the workflow and the steps
/// are a list of buttons in the order of the flow, so the plan reads without the picture. It draws
/// again when what it shows changes, never while the settings of a step are typed. `mark` is the
/// one the template wears, so a step can take the focus back after a rename.
#[component]
pub fn Canvas(
    workflow: Workflow,
    layout: FlowLayout,
    viewport: Viewport,
    run: Run,
    #[props(!optional)] selected_id: Option<String>,
    #[props(!optional)] arrived_id: Option<String>,
    has_edits: bool,
    #[props(!optional)] pressed: Option<&'static str>,
    #[props(!optional)] mark: Option<String>,
    on_select: EventHandler<(String, bool)>,
    on_remove: EventHandler<String>,
    on_duplicate: EventHandler<String>,
    on_rename: EventHandler<(String, String)>,
    on_insert: EventHandler<(InsertAt, PaletteEntry)>,
    on_decide: EventHandler<Decision>,
    on_undo: EventHandler<()>,
    on_redo: EventHandler<()>,
) -> Element {
    let hint_id = use_id();
    let mut renaming_id = use_signal(|| None::<String>);
    // Only the frame itself pans with the arrow keys: a key on a step or in its menu is the step's.
    let mut is_frame_focused = use_signal(|| false);
    let mut latest = use_hook(|| CopyValue::new(layout.clone()));
    latest.set(layout.clone());
    let mut last_token = use_hook(|| CopyValue::new(run.token));
    let placed_steps = walk_of(&workflow);
    let labels = output_labels_of(&workflow);
    let inserts_by_step = inserts_by_step_of(&layout);
    let total = placed_steps.len();
    let live_id = live_id_of(&run);
    let token = run.token;

    // A session that starts again goes back to the opening view. A new run is followed again.
    let follow_token = use_reactive((&token,), move |(token,)| {
        let before = last_token.cloned();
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
    use_effect(follow_token);

    let follow_live = use_reactive((&live_id,), move |(live_id,)| {
        let Some(live_id) = live_id else {
            return;
        };
        let area = {
            let layout = latest.read();
            box_of(&layout, &live_id).cloned()
        };
        let Some(area) = area else {
            return;
        };
        viewport.follow(area);
    });
    use_effect(follow_live);

    let reveal_arrived = use_reactive((&arrived_id,), move |(arrived_id,)| {
        let Some(arrived_id) = arrived_id else {
            return;
        };
        let area = {
            let layout = latest.read();
            box_of(&layout, &arrived_id).cloned()
        };
        let Some(area) = area else {
            return;
        };
        viewport.reveal(area);
    });
    use_effect(reveal_arrived);

    let reveal_step = move |id: String| {
        let area = {
            let layout = latest.read();
            box_of(&layout, &id).cloned()
        };
        let Some(area) = area else {
            return;
        };
        viewport.reveal(area);
    };
    let settle_mark = mark.clone();
    let settle_rename = move |(id, name, is_from_key): (String, Option<String>, bool)| {
        renaming_id.set(None);
        if let Some(name) = name {
            on_rename.call((id.clone(), name));
        }
        if is_from_key {
            focus_node(settle_mark.clone(), &id);
        }
    };
    let start_rename = move |id: String| renaming_id.set(Some(id));
    let removable_id = selected_id.clone();
    let handle_keys = move |event: KeyboardEvent| {
        // The one field inside the frame is the name of a step being renamed.
        let is_typing = renaming_id.peek().is_some();
        let history_key = history_key_of(&event, is_typing);
        if let Some(history_key) = history_key {
            event.prevent_default();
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
        let key = event.key();
        let key_name = key.to_string();
        if let Some(offset) = arrow_offset_of(&key_name) {
            event.prevent_default();
            viewport.pan_by(offset.x, offset.y);
            return;
        }
        if !is_remove_key(&key) {
            return;
        }
        let Some(selected) = removable_id.clone() else {
            return;
        };
        event.prevent_default();
        on_remove.call(selected);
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
        let shown = rsx! {
            FlowStep {
                key: "{step_id}",
                placed,
                total,
                area,
                inserts: inserts.unwrap_or_default(),
                workflow: workflow.clone(),
                step_run,
                sample_id: run.sample_id,
                is_selected,
                is_arrived,
                is_renaming,
                pressed,
                on_select,
                on_remove,
                on_duplicate,
                on_insert,
                on_decide,
                on_reveal: reveal_step,
                on_start_rename: start_rename,
                on_settle_rename: settle_rename.clone(),
            }
        };
        Some(shown)
    });
    let loose_inserts = inserts_by_step.get(&None).cloned();
    let loose_inserts = loose_inserts.unwrap_or_default();
    let loose_buttons = loose_inserts.into_iter().map(|insert| {
        let placement = placement_of(&workflow, &insert.at);
        let at = insert.at;
        let pick = move |entry: PaletteEntry| on_insert.call((at.clone(), entry));
        rsx! {
            InsertButton {
                key: "{insert.id}",
                x: insert.x,
                y: insert.y,
                placement,
                on_pick: pick,
            }
        }
    });
    let is_drawn = viewport.is_mounted();
    let frame_label = format!("{}, workflow canvas", workflow.name);
    rsx! {
        div {
            role: "group",
            tabindex: "0",
            "data-canvas-frame": "true",
            "data-ndekoui-viewport": viewport.mark(),
            "data-ready": viewport.ready_mark(),
            aria_label: "{frame_label}",
            aria_describedby: "{hint_id}",
            onmounted: move |event| viewport.on_mounted(event),
            onkeydown: handle_keys,
            onfocus: move |_| is_frame_focused.set(true),
            onblur: move |_| is_frame_focused.set(false),
            class: FRAME,
            Grid { store: viewport.store, is_drawn }
            Plane {
                store: viewport.store,
                width: layout.width,
                height: layout.height,
                is_drawn,
                EdgeLayer {
                    layout: layout.clone(),
                    run: run.clone(),
                    labels,
                    arrived_id: arrived_id.clone(),
                    has_edits,
                }
                ol { aria_label: "Steps, in the order of the flow", {steps} }
                {loose_buttons}
            }
            if total == 0 {
                p { class: "text-muted-foreground pointer-events-none absolute inset-x-6 top-1/2 text-center text-[13px]",
                    "This workflow has no step. Add one from the palette, or with the plus above"
                }
            }
            p { id: "{hint_id}", class: "sr-only",
                "The arrow keys move the canvas. Tab walks the steps in the order of the flow, Enter opens the setup of a step, Delete removes it"
            }
        }
    }
}
