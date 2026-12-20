use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{PlusIcon, SlidersIcon};
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::canvas::Canvas;
use super::flow_step::StepActions;
use super::layout::FlowLayout;
use super::mini_map::MiniMap;
use super::model::Workflow;
use super::run::{has_run, is_busy};
use super::sample_card::SampleCard;
use super::samples::{SampleId, other_sample_of, sample_of};
use super::session::BuilderState;
use super::tool_bar::{HistoryEcho, ToolBar};
use super::use_viewport::Viewport;

const MAIN: &str = "bg-background @3xl/app:hairline-ring @3xl/app:ring-border @container/canvas relative flex min-w-0 flex-1 overflow-hidden @3xl/app:rounded-xl @3xl/app:shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// The canvas and what floats over it: the two buttons that open the sheets on a narrow page, the
/// sample email of a run at the top, the tool bar and the mini map at the bottom. What floats lets
/// a drag through to the canvas everywhere but on itself.
#[component]
pub fn CanvasPanel(
    #[prop(into)] state: Signal<BuilderState>,
    /// The flow as the canvas shows it: the same value while only the settings of a step change.
    #[prop(into)]
    shown_flow: Signal<Workflow>,
    #[prop(into)] layout: Signal<FlowLayout>,
    viewport: Viewport,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    #[prop(into)] echo: Signal<Option<HistoryEcho>>,
    /// False on a page too narrow for it: the mini map only shows from 1024px of the template.
    #[prop(into)]
    has_mini_map: Signal<bool>,
    actions: StepActions,
    on_rename: Callback<(String, String)>,
    on_undo: Callback<()>,
    on_redo: Callback<()>,
    on_undo_notice: Callback<()>,
    on_undo_key: Callback<()>,
    on_redo_key: Callback<()>,
    on_run: Callback<SampleId>,
    on_clear_run: Callback<()>,
    on_open_palette: Callback<()>,
    on_open_inspector: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let card_presence = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let run = Memo::new(move |_| state.with(|state| state.run.clone()));
    let selected_id = Memo::new(move |_| state.with(|state| state.selected_id.clone()));
    let arrived_id = Memo::new(move |_| state.with(|state| state.arrived_id.clone()));
    let has_edits = Memo::new(move |_| {
        let edit_count = state.with(|state| state.past.len() + state.future.len());
        edit_count > 0
    });
    let can_undo = Memo::new(move |_| state.with(|state| !state.past.is_empty()));
    let can_redo = Memo::new(move |_| state.with(|state| !state.future.is_empty()));
    let notice = Memo::new(move |_| state.with(|state| state.notice.clone()));
    let last_run = Memo::new(move |_| state.with(|state| state.last_run));
    let has_run_started = Memo::new(move |_| run.with(has_run));
    let is_running = Memo::new(move |_| run.with(is_busy));
    let sample_id = Memo::new(move |_| run.with(|run| run.sample_id));
    let sample = Signal::derive(move || sample_of(sample_id.get()).clone());
    let other = Signal::derive(move || other_sample_of(sample_id.get()).clone());
    let presence = use_presence(has_run_started, card_presence);
    view! {
        <main class=MAIN>
            <Canvas
                workflow=shown_flow
                layout=layout
                viewport=viewport
                run=run
                selected_id=selected_id
                arrived_id=arrived_id
                has_edits=has_edits
                pressed=pressed
                actions=actions
                on_rename=on_rename
                on_undo=on_undo_key
                on_redo=on_redo_key
            />
            <div class="pointer-events-none absolute inset-x-3 top-3 flex flex-col items-start gap-2">
                <div
                    data-canvas-overlay="top"
                    class="flex w-full items-center justify-between gap-2 @5xl/app:hidden"
                >
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        attr:data-sheet-open="palette"
                        attr:aria-haspopup="dialog"
                        on_click=move |_: ev::MouseEvent| on_open_palette.run(())
                        class="pointer-events-auto"
                    >
                        <PlusIcon />
                        "Add step"
                    </Button>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        attr:aria-haspopup="dialog"
                        on_click=move |_: ev::MouseEvent| on_open_inspector.run(())
                        class="pointer-events-auto @3xl/app:hidden"
                    >
                        <SlidersIcon />
                        "Step setup"
                    </Button>
                </div>
                <Show when=move || presence.is_mounted()>
                    <div
                        class="w-full max-w-[19rem]"
                        style=move || presence.style()
                        node_ref=presence.node()
                    >
                        <SampleCard
                            sample=sample
                            other=other
                            is_running=is_running
                            pressed=pressed
                            on_run=on_run
                            on_clear=on_clear_run
                        />
                    </div>
                </Show>
            </div>
            <div class="pointer-events-none absolute inset-x-3 bottom-3 flex items-end justify-between gap-3">
                <ToolBar
                    viewport=viewport
                    can_undo=can_undo
                    can_redo=can_redo
                    echo=echo
                    notice=notice
                    last_run=last_run
                    has_run_started=has_run_started
                    on_undo=on_undo
                    on_redo=on_redo
                    on_undo_notice=on_undo_notice
                />
                <Show when=move || has_mini_map.get()>
                    <MiniMap
                        layout=layout
                        viewport=viewport
                        run=run
                        selected_id=selected_id
                        class="hidden shrink-0 @5xl/app:block"
                    />
                </Show>
            </div>
        </main>
    }
}
