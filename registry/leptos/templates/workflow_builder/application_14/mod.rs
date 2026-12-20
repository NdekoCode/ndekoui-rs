pub mod approval_card;
pub mod canvas;
pub mod canvas_frame;
pub mod canvas_panel;
pub mod capitalized;
pub mod catalog;
pub mod data;
pub mod edges;
pub mod edits;
pub mod field_kit;
pub mod flow;
pub mod flow_step;
pub mod insert_button;
pub mod inspector;
pub mod inspector_fields;
pub mod inspector_outputs;
pub mod inspector_run;
pub mod inspector_variables;
pub mod keys;
pub mod layout;
pub mod mini_map;
pub mod model;
pub mod name_field;
pub mod node_card;
pub mod node_tile;
pub mod palette;
pub mod run;
pub mod run_beats;
pub mod sample_card;
pub mod samples;
pub mod script;
pub mod session;
pub mod session_edits;
pub mod session_history;
pub mod session_setup;
pub mod state_mark;
pub mod tool_bar;
pub mod tools;
pub mod top_bar;
pub mod use_builder_handlers;
pub mod use_focus_later;
pub mod use_kept;
pub mod use_run_clock;
pub mod use_viewport;
pub mod viewport;

use leptos::html::Div;
use leptos::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

use self::canvas_panel::CanvasPanel;
use self::capitalized::capitalized;
use self::flow::{face_key_of, placement_of, structure_key_of};
use self::flow_step::StepActions;
use self::inspector::Inspector;
use self::layout::layout_of;
use self::model::Workflow;
use self::palette::Palette;
use self::run::is_busy;
use self::script::{LOOP_AFTER_MS, holds_for_run, resting, script};
use self::session::{BuilderAction, has_unsaved_changes, initial, reducer};
use self::top_bar::TopBar;
use self::use_builder_handlers::{palette_target_of, use_builder_handlers};
use self::use_kept::use_kept;
use self::use_run_clock::use_run_clock;
use self::use_viewport::use_viewport;

/// The width of the `@3xl` container variant: under it the inspector lives in a sheet.
const INSPECTOR_SHEET_BELOW_REM: f64 = 48.0;

/// The width of the `@5xl` container variant: under it the palette lives in a sheet and the mini map is gone.
const PALETTE_SHEET_BELOW_REM: f64 = 64.0;

/// A workflow builder: a palette of steps, a canvas that pans and zooms, the setup of the selected
/// step, and test runs that play beat by beat on a sample email. Nothing calls a network.
#[component]
pub fn Application14() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS)
        .hold_while(holds_for_run);
    let session = use_session::<Div, _, _>(config);
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_in_view = session.is_in_view;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let has_inspector_sheet = use_is_narrow(node_ref, INSPECTOR_SHEET_BELOW_REM);
    let has_palette_sheet = use_is_narrow(node_ref, PALETTE_SHEET_BELOW_REM);
    let workflow = Memo::new(move |_| state.with(|state| state.workflow.clone()));
    let saved_workflow = Memo::new(move |_| state.with(|state| state.saved_workflow.clone()));
    let run = Memo::new(move |_| state.with(|state| state.run.clone()));
    let selected_id = Memo::new(move |_| state.with(|state| state.selected_id.clone()));
    let tab = Memo::new(move |_| state.with(|state| state.tab));
    let save_state = Memo::new(move |_| state.with(|state| state.save));
    let is_live = Memo::new(move |_| state.with(|state| state.is_live));
    let has_unsaved = Memo::new(move |_| state.with(has_unsaved_changes));
    let is_running = Memo::new(move |_| run.with(is_busy));
    let face_key = Memo::new(move |_| workflow.with(face_key_of));
    let structure_key = Memo::new(move |_| workflow.with(structure_key_of));
    let shown_flow = use_kept::<Workflow>(workflow.into(), face_key);
    let structure = use_kept::<Workflow>(workflow.into(), structure_key);
    let layout = Memo::new(move |_| structure.with(layout_of));
    let handlers =
        use_builder_handlers(node_ref, state, act, has_inspector_sheet, has_palette_sheet);
    let deselect = Callback::new(move |_: ()| act.run(BuilderAction::Selected { id: None }));
    let viewport = use_viewport(layout.into(), deselect, session.take_over);
    let advance_run = Callback::new(move |(token, beat): (u32, u32)| {
        act.run(BuilderAction::RunAdvanced { token, beat });
    });
    use_run_clock(run.into(), workflow.into(), is_in_view, advance_run);

    let is_palette_shown = Signal::derive(move || {
        let is_open = state.with(|state| state.is_palette_open);
        has_palette_sheet.get() && is_open
    });
    let is_inspector_shown = Signal::derive(move || {
        let is_open = state.with(|state| state.is_inspector_open);
        has_inspector_sheet.get() && is_open
    });
    let is_behind_sheet = move || is_palette_shown.get() || is_inspector_shown.get();
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let message = Signal::derive(move || {
        let spoken = state.with(|state| state.spoken.clone());
        let said = spoken_unless(is_autoplaying.get(), &spoken);
        said.to_string()
    });
    let placement = Signal::derive(move || {
        let target = palette_target_of(selected_id.get());
        let place = workflow.with(|workflow| placement_of(workflow, &target));
        capitalized(&place)
    });
    let has_mini_map = Signal::derive(move || !has_palette_sheet.get());
    let actions = StepActions {
        on_select: handlers.select,
        on_remove: handlers.remove,
        on_duplicate: handlers.duplicate,
        on_insert: handlers.insert,
        on_decide: handlers.decide,
    };

    let inspector_of = move |class: &'static str| {
        view! {
            <Inspector
                workflow=workflow
                saved_workflow=saved_workflow
                selected_id=selected_id
                tab=tab
                run=run
                is_active=is_in_view
                on_act=act
                on_mint_id=handlers.mint_id
                on_leave=handlers.leave_inspector
                class=class
            />
        }
        .into_any()
    };
    let palette_of = move |class: &'static str| {
        view! { <Palette placement=placement pressed=pressed on_pick=handlers.pick_entry class=class /> }
            .into_any()
    };
    let wide_palette = move || {
        let is_wide = !has_palette_sheet.get();
        is_wide.then(|| palette_of(""))
    };
    let sheet_palette = move || {
        let is_narrow = has_palette_sheet.get();
        is_narrow.then(|| palette_of("flex-1"))
    };
    let wide_inspector = move || {
        let is_wide = !has_inspector_sheet.get();
        is_wide.then(|| inspector_of("w-full"))
    };
    let sheet_inspector = move || {
        let is_narrow = has_inspector_sheet.get();
        is_narrow.then(|| inspector_of("flex-1"))
    };
    let canvas_panel = view! {
        <CanvasPanel
            state=state
            shown_flow=shown_flow
            layout=layout
            viewport=viewport
            pressed=pressed
            echo=handlers.echo
            has_mini_map=has_mini_map
            actions=actions
            on_rename=handlers.rename_step
            on_undo=handlers.undo
            on_redo=handlers.redo
            on_undo_notice=handlers.undo_from_notice
            on_undo_key=handlers.undo_from_keys
            on_redo_key=handlers.redo_from_keys
            on_run=handlers.start_run
            on_clear_run=handlers.clear_run
            on_open_palette=handlers.open_palette
            on_open_inspector=handlers.open_inspector
        />
    }
    .into_any();
    let top_bar = view! {
        <TopBar
            workflow=shown_flow
            save=save_state
            has_unsaved_changes=has_unsaved
            is_live=is_live
            is_running=is_running
            pressed=pressed
            can_replay=can_replay
            on_replay=session.restart
            on_rename=handlers.rename_workflow
            on_save=handlers.save
            on_publish=handlers.publish
            on_run=handlers.run_again
        />
    }
    .into_any();

    view! {
        <ClockGate is_active=is_in_view>
            <div node_ref=node_ref class="bg-sidebar text-foreground @container/app min-h-dvh w-full">
                <div class="relative flex h-dvh min-h-[40rem] flex-col overflow-hidden">
                    <div inert=is_behind_sheet class="flex min-h-0 flex-1 flex-col">
                        {top_bar}
                        <div class="flex min-h-0 flex-1 gap-2 @3xl/app:px-2 @3xl/app:pb-2">
                            <aside
                                aria-label="Steps to add"
                                class="hidden w-56 shrink-0 px-1 pt-1 @5xl/app:flex"
                            >
                                {wide_palette}
                            </aside>
                            {canvas_panel}
                            <aside
                                aria-label="Setup of the selected step"
                                class="hidden w-72 shrink-0 @3xl/app:flex @6xl/app:w-80"
                            >
                                <div class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex min-h-0 min-w-0 flex-1 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                                    {wide_inspector}
                                </div>
                            </aside>
                        </div>
                    </div>
                    <InlineSheet
                        name="palette"
                        label="Add a step"
                        close_label="Close the palette"
                        side=InlineSheetSide::Start
                        is_open=is_palette_shown
                        class="@5xl/app:hidden"
                        panel_class="bg-sidebar gap-1 p-3"
                        on_close=handlers.close_palette
                    >
                        {sheet_palette}
                    </InlineSheet>
                    <InlineSheet
                        name="inspector"
                        label="Step setup"
                        close_label="Close the step setup"
                        side=InlineSheetSide::Bottom
                        is_open=is_inspector_shown
                        class="@3xl/app:hidden"
                        panel_class="bg-sidebar h-[80%] gap-1 p-3"
                        on_close=handlers.leave_inspector
                    >
                        {sheet_inspector}
                    </InlineSheet>
                    <LiveRegion message=message />
                </div>
            </div>
        </ClockGate>
    }
}
