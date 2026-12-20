use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlInputElement;
use ndekoui_leptos::use_id;

use super::canvas_frame::{GRID_CELL, arrow_offset_of};
use super::edges::EdgeLayer;
use super::flow::{Placed, output_labels_of, walk_of};
use super::flow_step::{FlowStep, StepActions, insert_button_of, insert_key_of};
use super::layout::{Box, FlowLayout, InsertPoint, box_of};
use super::model::Workflow;
use super::run::{Run, live_id_of};
use super::samples::sample_of;
use super::use_focus_later::focus_node;
use super::use_viewport::Viewport;
use super::viewport::{MAX_ZOOM, MIN_ZOOM};

/// The dots are drawn once on a layer large enough for the smallest zoom, then only moved.
fn grid_style() -> String {
    let spare = GRID_CELL * MAX_ZOOM * 2.0;
    let size = format!("calc((100% + {spare}px) / {MIN_ZOOM})");
    format!("width:{size};height:{size};background-size:{GRID_CELL}px {GRID_CELL}px")
}

/// The frame clips its plane without being a scroll container. A step that takes the focus outside
/// a frame that hides its overflow would scroll it, and the plane would no longer sit where the view
/// says. The plane stays hidden until the frame has been measured, so it never shows at the wrong place.
const FRAME: &str = "focus-visible:ring-ring/25 relative min-h-0 min-w-0 flex-1 cursor-grab touch-none self-stretch overflow-clip outline-none select-none focus-visible:ring-[3px] focus-visible:ring-inset active:cursor-grabbing [&:not([data-ready])_[data-plane]]:invisible";

#[derive(Clone, Copy)]
enum HistoryKey {
    Undo,
    Redo,
}

fn history_key_of(event: &ev::KeyboardEvent) -> Option<HistoryKey> {
    let has_modifier = event.ctrl_key() || event.meta_key();
    if !has_modifier {
        return None;
    }
    let key = event.key().to_lowercase();
    if key == "y" {
        return Some(HistoryKey::Redo);
    }
    if key != "z" {
        return None;
    }
    if event.shift_key() {
        return Some(HistoryKey::Redo);
    }
    Some(HistoryKey::Undo)
}

/// A step that waits shows its card beside it: the two have to be in view together.
fn box_with_card(step_box: Box, viewport: Viewport) -> Box {
    let Some(frame) = viewport.frame_ref.get_untracked() else {
        return step_box;
    };
    let found = frame.query_selector("[data-approval-card]");
    let Ok(Some(card)) = found else {
        return step_box;
    };
    let view = viewport.store.get();
    let bounds = frame.get_bounding_client_rect();
    let card_box = card.get_bounding_client_rect();
    let right = (card_box.right() - bounds.left() - view.x) / view.zoom;
    let bottom = (card_box.bottom() - bounds.top() - view.y) / view.zoom;
    let width = step_box.width.max(right - step_box.x);
    let height = step_box.height.max(bottom - step_box.y);
    Box {
        width,
        height,
        ..step_box
    }
}

/// The points where a step can be added that the keyboard reaches after one step, or on their own.
fn inserts_after(layout: &FlowLayout, after_id: Option<&str>) -> Vec<InsertPoint> {
    let found = layout
        .inserts
        .iter()
        .filter(|insert| insert.after_id.as_deref() == after_id);
    found.cloned().collect()
}

/// A step of the list with its place on the plane and the points that hang from it.
#[derive(Clone, PartialEq)]
struct Row {
    placed: Placed,
    step_box: Box,
    inserts: Vec<InsertPoint>,
}

fn rows_of(workflow: &Workflow, layout: &FlowLayout) -> Vec<Row> {
    let mut rows = Vec::new();
    for placed in walk_of(workflow) {
        let id = placed.step.id().to_string();
        let Some(step_box) = box_of(layout, &id) else {
            continue;
        };
        let step_box = step_box.clone();
        let inserts = inserts_after(layout, Some(&id));
        rows.push(Row {
            placed,
            step_box,
            inserts,
        });
    }
    rows
}

fn row_key_of(row: &Row) -> String {
    row.placed.step.id().to_string()
}

fn row_in(rows: &[Row], id: &str) -> Option<Row> {
    let found = rows.iter().find(|row| row.placed.step.id() == id);
    found.cloned()
}

fn is_id(current: &Option<String>, id: &str) -> bool {
    current.as_deref() == Some(id)
}

/// The plane of the flow in its frame. The frame is a group named after the workflow and the steps
/// are a list of buttons in the order of the flow, so the plan reads without the picture. It draws
/// again when what it shows changes, never while the settings of a step are typed.
#[component]
pub fn Canvas(
    #[prop(into)] workflow: Signal<Workflow>,
    #[prop(into)] layout: Signal<FlowLayout>,
    viewport: Viewport,
    #[prop(into)] run: Signal<Run>,
    #[prop(into)] selected_id: Signal<Option<String>>,
    #[prop(into)] arrived_id: Signal<Option<String>>,
    #[prop(into)] has_edits: Signal<bool>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    actions: StepActions,
    on_rename: Callback<(String, String)>,
    on_undo: Callback<()>,
    on_redo: Callback<()>,
) -> impl IntoView {
    let hint_id = use_id();
    let frame_ref = viewport.frame_ref;
    let renaming_id = RwSignal::new(None::<String>);
    let rows = Memo::new(move |_| {
        workflow.with(|workflow| layout.with(|layout| rows_of(workflow, layout)))
    });
    let labels = Memo::new(move |_| workflow.with(output_labels_of));
    let total = Memo::new(move |_| workflow.with(|workflow| walk_of(workflow).len()));
    let sample_id = Memo::new(move |_| run.with(|run| run.sample_id));
    let sample = Signal::derive(move || sample_of(sample_id.get()));
    let token = Memo::new(move |_| run.with(|run| run.token));
    let live_id = Memo::new(move |_| run.with(live_id_of));
    let plane_style = move || {
        layout.with(|layout| format!("width:{}px;height:{}px", layout.width, layout.height))
    };
    let frame_label =
        move || workflow.with(|workflow| format!("{}, workflow canvas", workflow.name));

    // A session that starts again goes back to the opening view. A new run is followed again.
    Effect::new(move |previous: Option<u32>| {
        let current = token.get();
        let Some(before) = previous else {
            return current;
        };
        if before == current {
            return current;
        }
        if current == 0 {
            viewport.go_home();
            return current;
        }
        viewport.start_following();
        current
    });

    Effect::new(move |_| {
        let Some(live) = live_id.get() else {
            return;
        };
        let found = layout.with_untracked(|layout| box_of(layout, &live).cloned());
        let Some(step_box) = found else {
            return;
        };
        let both = box_with_card(step_box, viewport);
        viewport.follow(&both);
    });

    Effect::new(move |_| {
        let Some(arrived) = arrived_id.get() else {
            return;
        };
        let found = layout.with_untracked(|layout| box_of(layout, &arrived).cloned());
        let Some(step_box) = found else {
            return;
        };
        viewport.reveal(&step_box);
    });

    let reveal_step = Callback::new(move |id: String| {
        let found = layout.with_untracked(|layout| box_of(layout, &id).cloned());
        let Some(step_box) = found else {
            return;
        };
        viewport.reveal(&step_box);
    });

    let start_rename = Callback::new(move |id: String| renaming_id.set(Some(id)));

    let settle_rename = Callback::new(
        move |(id, name, is_from_key): (String, Option<String>, bool)| {
            renaming_id.set(None);
            if let Some(name) = name {
                on_rename.run((id.clone(), name));
            }
            if is_from_key {
                focus_node(frame_ref, &id);
            }
        },
    );

    let play_history_key = move |key: HistoryKey| match key {
        HistoryKey::Undo => on_undo.run(()),
        HistoryKey::Redo => on_redo.run(()),
    };

    let handle_keys = move |event: ev::KeyboardEvent| {
        let target = event.target();
        let is_typing = target
            .as_ref()
            .is_some_and(|target| target.is_instance_of::<HtmlInputElement>());
        let history_key = history_key_of(&event);
        if let Some(history_key) = history_key.filter(|_| !is_typing) {
            event.prevent_default();
            play_history_key(history_key);
            return;
        }
        let is_on_canvas = target == event.current_target();
        if !is_on_canvas {
            return;
        }
        let key = event.key();
        if let Some(offset) = arrow_offset_of(&key) {
            event.prevent_default();
            viewport.pan_by(offset.x, offset.y);
            return;
        }
        let is_remove_key = key == "Delete" || key == "Backspace";
        if !is_remove_key {
            return;
        }
        let Some(selected) = selected_id.get_untracked() else {
            return;
        };
        event.prevent_default();
        actions.on_remove.run(selected);
    };

    let flow_step = move |first: Row| {
        let id = StoredValue::new(row_key_of(&first));
        let kept = StoredValue::new(first);
        let row = Memo::new(move |_| {
            let found = id.with_value(|id| rows.with(|rows| row_in(rows, id)));
            found.unwrap_or_else(|| kept.get_value())
        });
        let placed = Signal::derive(move || row.with(|row| row.placed.clone()));
        let step_box = Signal::derive(move || row.with(|row| row.step_box.clone()));
        let inserts = Signal::derive(move || row.with(|row| row.inserts.clone()));
        let step_run =
            Memo::new(move |_| id.with_value(|id| run.with(|run| run.steps.get(id).cloned())));
        let is_selected = Signal::derive(move || {
            id.with_value(|id| selected_id.with(|current| is_id(current, id)))
        });
        let is_arrived = Signal::derive(move || {
            id.with_value(|id| arrived_id.with(|current| is_id(current, id)))
        });
        let is_renaming = Signal::derive(move || {
            id.with_value(|id| renaming_id.with(|current| is_id(current, id)))
        });
        view! {
            <FlowStep
                placed=placed
                total=total
                step_box=step_box
                inserts=inserts
                workflow=workflow
                step_run=step_run
                sample=sample
                is_selected=is_selected
                is_arrived=is_arrived
                is_renaming=is_renaming
                pressed=pressed
                actions=actions
                on_reveal=reveal_step
                on_start_rename=start_rename
                on_settle_rename=settle_rename
            />
        }
    };
    let loose_inserts = move || layout.with(|layout| inserts_after(layout, None));
    let loose_insert =
        move |insert: InsertPoint| insert_button_of(insert, workflow, actions.on_insert);

    let described_by = hint_id.clone();
    view! {
        <div
            node_ref=frame_ref
            role="group"
            tabindex="0"
            data-canvas-frame="true"
            aria-label=frame_label
            aria-describedby=described_by
            on:keydown=handle_keys
            on:pointerdown=move |event: ev::PointerEvent| viewport.start_pan(&event)
            on:pointermove=move |event: ev::PointerEvent| viewport.pan(&event)
            on:pointerup=move |event: ev::PointerEvent| viewport.end_pan(&event)
            on:pointercancel=move |_: ev::PointerEvent| viewport.cancel_pan()
            class=FRAME
        >
            <div
                node_ref=viewport.grid_ref
                aria-hidden="true"
                style=grid_style()
                class="pointer-events-none absolute top-0 left-0 origin-top-left bg-[radial-gradient(circle_at_1px_1px,color-mix(in_oklab,var(--foreground)_16%,transparent)_1px,transparent_1.5px)]"
            />
            <div
                node_ref=viewport.plane_ref
                data-plane="true"
                style=plane_style
                class="absolute top-0 left-0 origin-top-left"
            >
                <EdgeLayer
                    layout=layout
                    run=run
                    labels=labels
                    arrived_id=arrived_id
                    has_edits=has_edits
                />
                <ol aria-label="Steps, in the order of the flow">
                    <For each=move || rows.get() key=row_key_of children=flow_step />
                </ol>
                <For each=loose_inserts key=insert_key_of children=loose_insert />
            </div>
            <Show when=move || total.get() == 0>
                <p class="text-muted-foreground pointer-events-none absolute inset-x-6 top-1/2 text-center text-[13px]">
                    "This workflow has no step. Add one from the palette, or with the plus above"
                </p>
            </Show>
            <p id=hint_id class="sr-only">
                "The arrow keys move the canvas. Tab walks the steps in the order of the flow, Enter opens the setup of a step, Delete removes it"
            </p>
        </div>
    }
}
