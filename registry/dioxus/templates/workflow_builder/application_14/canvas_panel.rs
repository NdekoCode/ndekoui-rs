use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PlusIcon, SlidersIcon};
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::canvas::Canvas;
use super::catalog::PaletteEntry;
use super::layout::FlowLayout;
use super::mini_map::MiniMap;
use super::model::{InsertAt, Workflow};
use super::run::{Decision, has_run, is_busy};
use super::sample_card::SampleCard;
use super::samples::{SampleId, other_sample_of, sample_of};
use super::session::BuilderState;
use super::tool_bar::{HistoryEcho, ToolBar};
use super::use_viewport::Viewport;

/// The sample email of a run, at the top of the canvas. It rises in when a run starts and leaves
/// when the run is cleared.
#[component]
fn SampleSlot(
    sample_id: SampleId,
    is_shown: bool,
    is_running: bool,
    #[props(!optional)] pressed: Option<&'static str>,
    on_run: EventHandler<SampleId>,
    on_clear: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = rise_presence_of(should_reduce_motion());
    let presence = use_presence(is_shown, motion);
    let sample = sample_of(sample_id);
    let other = other_sample_of(sample_id);
    rsx! {
        if presence.is_mounted() {
            div {
                style: presence.style(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                class: "w-full max-w-[19rem]",
                SampleCard {
                    sample: sample.clone(),
                    other: other.clone(),
                    is_running,
                    pressed,
                    on_run,
                    on_clear,
                }
            }
        }
    }
}

/// The canvas and what floats over it: the two buttons that open the sheets on a narrow page, the
/// sample email of a run at the top, the tool bar and the mini map at the bottom. What floats lets
/// a drag through to the canvas everywhere but on itself. `shown_flow` is the flow as the canvas
/// shows it: the same value while only the settings of a step change. `has_mini_map` is false on a
/// page too narrow for it: the mini map only shows from 1024px of the template.
#[component]
pub fn CanvasPanel(
    state: BuilderState,
    shown_flow: Workflow,
    layout: FlowLayout,
    viewport: Viewport,
    #[props(!optional)] pressed: Option<&'static str>,
    #[props(!optional)] echo: Option<HistoryEcho>,
    has_mini_map: bool,
    #[props(!optional)] mark: Option<String>,
    on_select: EventHandler<(String, bool)>,
    on_remove: EventHandler<String>,
    on_duplicate: EventHandler<String>,
    on_insert: EventHandler<(InsertAt, PaletteEntry)>,
    on_decide: EventHandler<Decision>,
    on_rename: EventHandler<(String, String)>,
    on_undo: EventHandler<()>,
    on_redo: EventHandler<()>,
    on_undo_notice: EventHandler<()>,
    on_undo_key: EventHandler<()>,
    on_redo_key: EventHandler<()>,
    on_run: EventHandler<SampleId>,
    on_clear_run: EventHandler<()>,
    on_open_palette: EventHandler<()>,
    on_open_inspector: EventHandler<()>,
) -> Element {
    let run = state.run;
    let selected_id = state.selected_id;
    let is_running = is_busy(&run);
    let has_run_started = has_run(&run);
    let can_undo = !state.past.is_empty();
    let can_redo = !state.future.is_empty();
    let edit_count = state.past.len() + state.future.len();
    let has_edits = edit_count > 0;
    rsx! {
        main { class: "bg-background @3xl/app:hairline-ring @3xl/app:ring-border @container/canvas relative flex min-w-0 flex-1 overflow-hidden @3xl/app:rounded-xl @3xl/app:shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            Canvas {
                workflow: shown_flow,
                layout: layout.clone(),
                viewport,
                run: run.clone(),
                selected_id: selected_id.clone(),
                arrived_id: state.arrived_id,
                has_edits,
                pressed,
                mark,
                on_select,
                on_remove,
                on_duplicate,
                on_rename,
                on_insert,
                on_decide,
                on_undo: on_undo_key,
                on_redo: on_redo_key,
            }
            div { class: "pointer-events-none absolute inset-x-3 top-3 flex flex-col items-start gap-2",
                div {
                    "data-canvas-overlay": "top",
                    class: "flex w-full items-center justify-between gap-2 @5xl/app:hidden",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        "data-sheet-open": "palette",
                        aria_haspopup: "dialog",
                        onclick: move |_| on_open_palette.call(()),
                        class: "pointer-events-auto",
                        PlusIcon {}
                        "Add step"
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        aria_haspopup: "dialog",
                        onclick: move |_| on_open_inspector.call(()),
                        class: "pointer-events-auto @3xl/app:hidden",
                        SlidersIcon {}
                        "Step setup"
                    }
                }
                SampleSlot {
                    sample_id: run.sample_id,
                    is_shown: has_run_started,
                    is_running,
                    pressed,
                    on_run,
                    on_clear: on_clear_run,
                }
            }
            div { class: "pointer-events-none absolute inset-x-3 bottom-3 flex items-end justify-between gap-3",
                ToolBar {
                    viewport,
                    can_undo,
                    can_redo,
                    echo,
                    notice: state.notice,
                    last_run: state.last_run,
                    has_run_started,
                    on_undo,
                    on_redo,
                    on_undo_notice,
                }
                if has_mini_map {
                    MiniMap {
                        layout,
                        viewport,
                        run,
                        selected_id,
                        class: "hidden shrink-0 @5xl/app:block",
                    }
                }
            }
        }
    }
}
