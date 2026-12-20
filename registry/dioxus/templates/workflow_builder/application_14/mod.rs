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

use dioxus::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;

use self::canvas_panel::CanvasPanel;
use self::capitalized::capitalized;
use self::flow::{face_key_of, placement_of, structure_key_of};
use self::inspector::Inspector;
use self::layout::layout_of;
use self::palette::Palette;
use self::run::is_busy;
use self::script::{LOOP_AFTER_MS, holds_for_run, resting, script};
use self::session::{BuilderAction, BuilderState, has_unsaved_changes, initial, reducer};
use self::top_bar::TopBar;
use self::use_builder_handlers::{palette_target_of, use_builder_handlers};
use self::use_kept::use_kept;
use self::use_run_clock::use_run_clock;
use self::use_viewport::use_viewport;

/// The width of the `@3xl` container variant: under it the inspector lives in a sheet.
const INSPECTOR_SHEET_BELOW_REM: f64 = 48.0;

/// The width of the `@5xl` container variant: under it the palette lives in a sheet and the mini map is gone.
const PALETTE_SHEET_BELOW_REM: f64 = 64.0;

fn session_config() -> SessionConfig<BuilderState, BuilderAction> {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    config.hold_while(holds_for_run)
}

/// Dioxus writes `inert="false"` for `false`, which the browser reads as inert too, so a page that
/// is not inert has no attribute at all.
fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

/// A workflow builder: a palette of steps, a canvas that pans and zooms with the flow drawn as a
/// list, and the setup of the selected step beside it, or in sheets on a narrow page. A test run
/// plays the flow on a sample email, waits on a person where a step asks first, and streams the
/// reply. Nothing calls a network.
#[component]
pub fn Application14() -> Element {
    let config = use_hook(session_config);
    let session = use_session(config);
    // One element carries one measure, and the inner shell is as wide as the block.
    let inspector_box = use_is_narrow(INSPECTOR_SHEET_BELOW_REM);
    let palette_box = use_is_narrow(PALETTE_SHEET_BELOW_REM);
    let has_inspector_sheet = inspector_box.is_narrow();
    let has_palette_sheet = palette_box.is_narrow();
    let state = session.state();
    let pressed = session.pressed();
    let is_in_view = session.is_in_view();
    let is_autoplaying = session.is_autoplaying();
    let workflow = state.workflow.clone();
    let face_key = face_key_of(&workflow);
    let shown_flow = use_kept(face_key, || workflow.clone());
    let structure_key = structure_key_of(&workflow);
    let layout = use_kept(structure_key, || layout_of(&workflow));
    let handlers = use_builder_handlers(session, has_inspector_sheet, has_palette_sheet);
    let act = use_callback(move |action: BuilderAction| session.act(action));
    let deselect = use_callback(move |_: ()| session.act(BuilderAction::Selected { id: None }));
    let take_over = use_callback(move |_: ()| session.take_over());
    let viewport = use_viewport(&layout, deselect, take_over);
    let advance_run = use_callback(move |(token, beat): (u32, u32)| {
        session.act(BuilderAction::RunAdvanced { token, beat });
    });
    use_run_clock(&state.run, &workflow, is_in_view, advance_run);
    let is_palette_shown = has_palette_sheet && state.is_palette_open;
    let is_inspector_shown = has_inspector_sheet && state.is_inspector_open;
    let is_behind_sheet = is_palette_shown || is_inspector_shown;
    let is_finished = session.is_finished();
    let can_replay = is_finished && !is_autoplaying;
    let said = spoken_unless(is_autoplaying, &state.spoken);
    let message = said.to_string();
    let palette_target = palette_target_of(state.selected_id.clone());
    let palette_place = placement_of(&workflow, &palette_target);
    let placement = capitalized(&palette_place);
    let has_changes = has_unsaved_changes(&state);
    let is_running = is_busy(&state.run);
    let mount = move |event: MountedEvent| {
        session.on_mounted(event.clone());
        inspector_box.on_mounted(event);
    };
    rsx! {
        ClockGate { is_active: is_in_view,
            div {
                "data-ndekoui-autoplay": session.mark(),
                "data-ndekoui-narrow": inspector_box.mark(),
                onmounted: mount,
                class: "bg-sidebar text-foreground @container/app min-h-dvh w-full",
                div {
                    "data-ndekoui-narrow": palette_box.mark(),
                    onmounted: move |event| palette_box.on_mounted(event),
                    class: "relative flex h-dvh min-h-[40rem] flex-col overflow-hidden",
                    div {
                        inert: inert_of(is_behind_sheet),
                        class: "flex min-h-0 flex-1 flex-col",
                        TopBar {
                            workflow: shown_flow.clone(),
                            save: state.save,
                            has_unsaved_changes: has_changes,
                            is_live: state.is_live,
                            is_running,
                            pressed,
                            can_replay,
                            on_replay: move |_: ()| session.restart(),
                            on_rename: handlers.rename_workflow,
                            on_save: handlers.save,
                            on_publish: handlers.publish,
                            on_run: handlers.run_again,
                        }
                        div { class: "flex min-h-0 flex-1 gap-2 @3xl/app:px-2 @3xl/app:pb-2",
                            aside {
                                "aria-label": "Steps to add",
                                class: "hidden w-56 shrink-0 px-1 pt-1 @5xl/app:flex",
                                if !has_palette_sheet {
                                    Palette {
                                        placement: placement.clone(),
                                        pressed,
                                        on_pick: handlers.pick_entry,
                                    }
                                }
                            }
                            CanvasPanel {
                                state: state.clone(),
                                shown_flow,
                                layout,
                                viewport,
                                pressed,
                                echo: handlers.echo,
                                has_mini_map: !has_palette_sheet,
                                mark: session.mark(),
                                on_select: handlers.select,
                                on_remove: handlers.remove,
                                on_duplicate: handlers.duplicate,
                                on_insert: handlers.insert,
                                on_decide: handlers.decide,
                                on_rename: handlers.rename_step,
                                on_undo: handlers.undo,
                                on_redo: handlers.redo,
                                on_undo_notice: handlers.undo_from_notice,
                                on_undo_key: handlers.undo_from_keys,
                                on_redo_key: handlers.redo_from_keys,
                                on_run: handlers.start_run,
                                on_clear_run: handlers.clear_run,
                                on_open_palette: handlers.open_palette,
                                on_open_inspector: handlers.open_inspector,
                            }
                            aside {
                                "aria-label": "Setup of the selected step",
                                class: "hidden w-72 shrink-0 @3xl/app:flex @6xl/app:w-80",
                                div { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex min-h-0 min-w-0 flex-1 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                                    if !has_inspector_sheet {
                                        Inspector {
                                            workflow: workflow.clone(),
                                            saved_workflow: state.saved_workflow.clone(),
                                            selected_id: state.selected_id.clone(),
                                            tab: state.tab,
                                            run: state.run.clone(),
                                            is_active: is_in_view,
                                            on_act: act,
                                            on_mint_id: handlers.mint_id,
                                            on_leave: handlers.leave_inspector,
                                            class: "w-full",
                                        }
                                    }
                                }
                            }
                        }
                    }
                    InlineSheet {
                        name: "palette",
                        label: "Add a step",
                        close_label: "Close the palette",
                        side: InlineSheetSide::Start,
                        is_open: is_palette_shown,
                        class: "@5xl/app:hidden",
                        panel_class: "bg-sidebar gap-1 p-3",
                        on_close: handlers.close_palette,
                        if has_palette_sheet {
                            Palette {
                                placement: placement.clone(),
                                pressed,
                                on_pick: handlers.pick_entry,
                                class: "flex-1",
                            }
                        }
                    }
                    InlineSheet {
                        name: "inspector",
                        label: "Step setup",
                        close_label: "Close the step setup",
                        side: InlineSheetSide::Bottom,
                        is_open: is_inspector_shown,
                        class: "@3xl/app:hidden",
                        panel_class: "bg-sidebar h-[80%] gap-1 p-3",
                        on_close: handlers.leave_inspector,
                        if has_inspector_sheet {
                            Inspector {
                                workflow: workflow.clone(),
                                saved_workflow: state.saved_workflow.clone(),
                                selected_id: state.selected_id.clone(),
                                tab: state.tab,
                                run: state.run.clone(),
                                is_active: is_in_view,
                                on_act: act,
                                on_mint_id: handlers.mint_id,
                                on_leave: handlers.leave_inspector,
                                class: "flex-1",
                            }
                        }
                    }
                    LiveRegion { message }
                }
            }
        }
    }
}
