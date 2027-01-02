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

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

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

const INSPECTOR_SHEET_BELOW_REM: f64 = 48.0;

const PALETTE_SHEET_BELOW_REM: f64 = 64.0;

fn session_config() -> SessionConfig<BuilderState, BuilderAction> {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    config.hold_while(holds_for_run)
}

pub struct Application14 {
    key: Key,
}

component!(Application14);
ndekoui_gpui::default_new!(Application14);

#[allow(dead_code)]
impl Application14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Application14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let config = use_hook(window, cx, session_config);
        let session = use_session(window, cx, config);
        let inspector_box = use_is_narrow(window, cx, INSPECTOR_SHEET_BELOW_REM);
        let palette_box = use_is_narrow(window, cx, PALETTE_SHEET_BELOW_REM);
        let has_inspector_sheet = inspector_box.is_narrow();
        let has_palette_sheet = palette_box.is_narrow();
        let state = session.state();
        let pressed = session.pressed();
        let is_in_view = session.is_in_view();
        let is_autoplaying = session.is_autoplaying();
        let workflow = state.workflow.clone();
        let face_key = face_key_of(&workflow);
        let shown_flow = use_kept(window, cx, face_key, || workflow.clone());
        let structure_key = structure_key_of(&workflow);
        let layout = use_kept(window, cx, structure_key, || layout_of(&workflow));
        let handlers =
            use_builder_handlers(window, cx, session, has_inspector_sheet, has_palette_sheet);
        let act = use_callback(window, cx, {
            let session = session.clone();
            move |action: BuilderAction| session.act(action)
        });
        let deselect = use_callback(window, cx, {
            let session = session.clone();
            move |_: ()| session.act(BuilderAction::Selected { id: None })
        });
        let take_over = use_callback(window, cx, {
            let session = session.clone();
            move |_: ()| session.take_over()
        });
        let viewport = use_viewport(window, cx, &layout, deselect, take_over);
        let advance_run = use_callback(window, cx, {
            let session = session.clone();
            move |(token, beat): (u32, u32)| {
                session.act(BuilderAction::RunAdvanced { token, beat });
            }
        });
        use_run_clock(window, cx, &state.run, &workflow, is_in_view, advance_run);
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
        ClockGate::new().is_active(is_in_view).child(
            html::tag()
                .look(
                    Look::new()
                        .bg(theme().sidebar)
                        .text_color(theme().foreground)
                        .container_named("app")
                        .min_h(vh(100.0))
                        .w_full(),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .relative()
                                .flex()
                                .h(vh(100.0))
                                .min_h(rems(40.0))
                                .flex_col()
                                .overflow_hidden(),
                        )
                        .child(
                            html::tag()
                                .look(Look::new().flex().min_h_0().flex_1().flex_col())
                                .inert(is_behind_sheet)
                                .child(
                                    TopBar::new(shown_flow.clone(), state.save)
                                        .has_unsaved_changes(has_changes)
                                        .is_live(state.is_live)
                                        .is_running(is_running)
                                        .pressed(pressed)
                                        .can_replay(can_replay)
                                        .on_replay({
                                            let session = session.clone();
                                            move |_: ()| session.restart()
                                        })
                                        .on_rename({
                                            let callback = handlers.rename_workflow.clone();
                                            move |event| callback.call(event)
                                        })
                                        .on_save({
                                            let callback = handlers.save.clone();
                                            move |event| callback.call(event)
                                        })
                                        .on_publish({
                                            let callback = handlers.publish.clone();
                                            move |event| callback.call(event)
                                        })
                                        .on_run({
                                            let callback = handlers.run_again.clone();
                                            move |event| callback.call(event)
                                        }),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .min_h_0()
                                                .flex_1()
                                                .gap_2()
                                                .at_container_named("app", px(768.0), |look| {
                                                    look.px_2().pb_2()
                                                }),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .hidden()
                                                        .w_56()
                                                        .flex_shrink_0()
                                                        .px_1()
                                                        .pt_1()
                                                        .at_container_named(
                                                            "app",
                                                            px(1024.0),
                                                            |look| look.flex(),
                                                        ),
                                                )
                                                .role(Role::Complementary)
                                                .aria_label("Steps to add")
                                                .when(!has_palette_sheet, |parent| {
                                                    parent.child(
                                                        Palette::new()
                                                            .placement(placement.clone())
                                                            .pressed(pressed)
                                                            .on_pick({
                                                                let callback =
                                                                    handlers.pick_entry.clone();
                                                                move |event| callback.call(event)
                                                            }),
                                                    )
                                                }),
                                        )
                                        .child(
                                            CanvasPanel::new(
                                                state.clone(),
                                                shown_flow,
                                                layout,
                                                viewport,
                                            )
                                            .pressed(pressed)
                                            .echo(handlers.echo)
                                            .has_mini_map(!has_palette_sheet)
                                            .on_select({
                                                let callback = handlers.select.clone();
                                                move |event| callback.call(event)
                                            })
                                            .on_remove({
                                                let callback = handlers.remove.clone();
                                                move |event| callback.call(event)
                                            })
                                            .on_duplicate({
                                                let callback = handlers.duplicate.clone();
                                                move |event| callback.call(event)
                                            })
                                            .on_insert({
                                                let callback = handlers.insert.clone();
                                                move |event| callback.call(event)
                                            })
                                            .on_decide({
                                                let callback = handlers.decide.clone();
                                                move |event| callback.call(event)
                                            })
                                            .on_rename({
                                                let callback = handlers.rename_step.clone();
                                                move |event| callback.call(event)
                                            })
                                            .on_undo({
                                                let callback = handlers.undo.clone();
                                                move |event| callback.call(event)
                                            })
                                            .on_redo({
                                                let callback = handlers.redo.clone();
                                                move |event| callback.call(event)
                                            })
                                            .on_undo_notice({
                                                let callback = handlers.undo_from_notice.clone();
                                                move |event| callback.call(event)
                                            })
                                            .on_undo_key({
                                                let callback = handlers.undo_from_keys.clone();
                                                move |event| callback.call(event)
                                            })
                                            .on_redo_key({
                                                let callback = handlers.redo_from_keys.clone();
                                                move |event| callback.call(event)
                                            })
                                            .on_run({
                                                let callback = handlers.start_run.clone();
                                                move |event| callback.call(event)
                                            })
                                            .on_clear_run({
                                                let callback = handlers.clear_run.clone();
                                                move |event| callback.call(event)
                                            })
                                            .on_open_palette({
                                                let callback = handlers.open_palette.clone();
                                                move |event| callback.call(event)
                                            })
                                            .on_open_inspector({
                                                let callback = handlers.open_inspector.clone();
                                                move |event| callback.call(event)
                                            }),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .hidden()
                                                        .w_72()
                                                        .flex_shrink_0()
                                                        .at_container_named(
                                                            "app",
                                                            px(768.0),
                                                            |look| look.flex(),
                                                        )
                                                        .at_container_named(
                                                            "app",
                                                            px(1152.0),
                                                            |look| look.w_80(),
                                                        ),
                                                )
                                                .role(Role::Complementary)
                                                .aria_label("Setup of the selected step")
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .bg(theme().card)
                                                                .ring(
                                                                    theme().hairline,
                                                                    theme().border,
                                                                )
                                                                .flex()
                                                                .min_h_0()
                                                                .min_w_0()
                                                                .flex_1()
                                                                .rounded(theme().radius_xl)
                                                                .p_3()
                                                                .shadow_css(&[BoxShadow::new(
                                                                    px(0.0),
                                                                    px(1.0),
                                                                    black().opacity(0.04),
                                                                )
                                                                .blur_radius(px(2.0))])
                                                                .dark(|look| {
                                                                    look.bg(theme()
                                                                        .foreground
                                                                        .opacity(0.03))
                                                                }),
                                                        )
                                                        .when(!has_inspector_sheet, |parent| {
                                                            parent.child(
                                                                Inspector::new(
                                                                    workflow.clone(),
                                                                    state.saved_workflow.clone(),
                                                                    state.tab,
                                                                    state.run.clone(),
                                                                    {
                                                                        let callback = handlers
                                                                            .mint_id
                                                                            .clone();
                                                                        move |event| {
                                                                            callback.call(event)
                                                                        }
                                                                    },
                                                                )
                                                                .look(Look::new().w_full())
                                                                .selected_id(
                                                                    state.selected_id.clone(),
                                                                )
                                                                .is_active(is_in_view)
                                                                .on_act({
                                                                    let act = act.clone();
                                                                    move |event| act.call(event)
                                                                })
                                                                .on_leave({
                                                                    let callback = handlers
                                                                        .leave_inspector
                                                                        .clone();
                                                                    move |event| {
                                                                        callback.call(event)
                                                                    }
                                                                }),
                                                            )
                                                        }),
                                                ),
                                        ),
                                ),
                        )
                        .child(
                            InlineSheet::new()
                                .look(
                                    Look::new().at_container_named("app", px(1024.0), |look| {
                                        look.hidden()
                                    }),
                                )
                                .name("palette")
                                .label("Add a step")
                                .close_label("Close the palette")
                                .side(InlineSheetSide::Start)
                                .is_open(is_palette_shown)
                                .panel_look(Look::new().bg(theme().sidebar).gap_1().p_3())
                                .on_close({
                                    let callback = handlers.close_palette.clone();
                                    move |event| callback.call(event)
                                })
                                .when(has_palette_sheet, |parent| {
                                    parent.child(
                                        Palette::new()
                                            .look(Look::new().flex_1())
                                            .placement(placement.clone())
                                            .pressed(pressed)
                                            .on_pick({
                                                let callback = handlers.pick_entry.clone();
                                                move |event| callback.call(event)
                                            }),
                                    )
                                }),
                        )
                        .child(
                            InlineSheet::new()
                                .look(
                                    Look::new()
                                        .at_container_named("app", px(768.0), |look| look.hidden()),
                                )
                                .name("inspector")
                                .label("Step setup")
                                .close_label("Close the step setup")
                                .side(InlineSheetSide::Bottom)
                                .is_open(is_inspector_shown)
                                .panel_look(Look::new().bg(theme().sidebar).h_4_5().gap_1().p_3())
                                .on_close({
                                    let callback = handlers.leave_inspector.clone();
                                    move |event| callback.call(event)
                                })
                                .when(has_inspector_sheet, |parent| {
                                    parent.child(
                                        Inspector::new(
                                            workflow.clone(),
                                            state.saved_workflow.clone(),
                                            state.tab,
                                            state.run.clone(),
                                            {
                                                let callback = handlers.mint_id.clone();
                                                move |event| callback.call(event)
                                            },
                                        )
                                        .look(Look::new().flex_1())
                                        .selected_id(state.selected_id.clone())
                                        .is_active(is_in_view)
                                        .on_act(move |event| act.call(event))
                                        .on_leave({
                                            let callback = handlers.leave_inspector.clone();
                                            move |event| callback.call(event)
                                        }),
                                    )
                                }),
                        )
                        .child(LiveRegion::new().message(message))
                        .child(palette_box.probe()),
                )
                .child(session.probe())
                .child(inspector_box.probe()),
        )
    }
}
