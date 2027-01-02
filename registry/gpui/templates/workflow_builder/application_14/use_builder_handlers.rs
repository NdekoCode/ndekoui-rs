use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_session::Session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::use_press;

use super::catalog::PaletteEntry;
use super::flow::previous_of;
use super::model::InsertAt;
use super::run::{Decision, waiting_id_of};
use super::samples::SampleId;
use super::script::SAVE_MS;
use super::session::{BuilderAction, BuilderState};
use super::tool_bar::HistoryEcho;
use super::use_focus_later::{CANVAS_FRAME, INSPECTOR_HEADING, focus_later, focus_node};

const NOTICE_MS: u64 = 6000;

type BuilderSession = Session<BuilderState, BuilderAction>;

pub fn palette_target_of(selected_id: Option<String>) -> InsertAt {
    let Some(step_id) = selected_id else {
        return InsertAt::End;
    };
    InsertAt::After { step_id }
}

pub struct BuilderHandlers {
    pub echo: Option<HistoryEcho>,
    pub mint_id: Callback<(), String>,
    pub pick_entry: Callback<PaletteEntry>,
    pub select: Callback<(String, bool)>,
    pub leave_inspector: Callback<()>,
    pub open_inspector: Callback<()>,
    pub open_palette: Callback<()>,
    pub close_palette: Callback<()>,
    pub remove: Callback<String>,
    pub duplicate: Callback<String>,
    pub insert: Callback<(InsertAt, PaletteEntry)>,
    pub rename_step: Callback<(String, String)>,
    pub rename_workflow: Callback<String>,
    pub undo: Callback<()>,
    pub redo: Callback<()>,
    pub undo_from_notice: Callback<()>,
    pub undo_from_keys: Callback<()>,
    pub redo_from_keys: Callback<()>,
    pub save: Callback<()>,
    pub publish: Callback<bool>,
    pub start_run: Callback<SampleId>,
    pub run_again: Callback<()>,
    pub clear_run: Callback<()>,
    pub decide: Callback<Decision>,
}

#[track_caller]
pub fn use_builder_handlers(
    window: &mut Window,
    cx: &mut App,
    session: BuilderSession,
    has_inspector_sheet: bool,
    has_palette_sheet: bool,
) -> BuilderHandlers {
    let timeouts = use_timeouts(window, cx);
    let (echo, echo_key) = use_press::<HistoryEcho>(window, cx);
    let minted_count = use_hook(window, cx, || CopyValue::new(0_u32));

    let mint_id = use_callback(window, cx, move |_: ()| {
        let minted_count = minted_count;
        let next = minted_count.cloned() + 1;
        minted_count.set(next);
        format!("step-{next}")
    });

    let pick_entry = use_callback(window, cx, {
        let mint_id = mint_id.clone();
        let session = session.clone();
        move |entry: PaletteEntry| {
            let id = mint_id.call(());
            let state = session.state();
            let at = palette_target_of(state.selected_id);
            session.act(BuilderAction::StepAdded {
                entry_id: entry.id().to_string(),
                at,
                id: id.clone(),
                name: None,
            });
            if has_palette_sheet {
                session.act(BuilderAction::PaletteSheet { is_open: false });
                focus_node(&id);
            }
        }
    });

    let select = use_callback(window, cx, {
        let has_inspector_sheet = has_inspector_sheet.clone();
        let session = session.clone();
        move |(id, is_from_keyboard): (String, bool)| {
            session.act(BuilderAction::Selected { id: Some(id) });
            if !is_from_keyboard {
                return;
            }
            if has_inspector_sheet {
                session.act(BuilderAction::InspectorSheet { is_open: true });
            }
            focus_later(INSPECTOR_HEADING);
        }
    });

    let leave_inspector = use_callback(window, cx, {
        let session = session.clone();
        move |_: ()| {
            let selected_id = session.state().selected_id;
            if has_inspector_sheet {
                session.act(BuilderAction::InspectorSheet { is_open: false });
            }
            let Some(selected_id) = selected_id else {
                focus_later(CANVAS_FRAME);
                return;
            };
            focus_node(&selected_id);
        }
    });

    let open_inspector = use_callback(window, cx, {
        let session = session.clone();
        move |_: ()| {
            session.act(BuilderAction::InspectorSheet { is_open: true });
            focus_later(INSPECTOR_HEADING);
        }
    });

    let open_palette = use_callback(window, cx, {
        let session = session.clone();
        move |_: ()| {
            session.act(BuilderAction::PaletteSheet { is_open: true });
        }
    });

    let close_palette = use_callback(window, cx, {
        let session = session.clone();
        move |_: ()| {
            session.act(BuilderAction::PaletteSheet { is_open: false });
            focus_later("[data-sheet-open=\"palette\"]");
        }
    });

    let forget_notice_later = use_callback(window, cx, {
        let session = session.clone();
        let timeouts = timeouts.clone();
        move |_: ()| {
            let token = session.state().notice_count + 1;
            let forget = {
                let session = session.clone();
                move || session.act(BuilderAction::NoticeCleared { token })
            };
            timeouts.schedule(forget, NOTICE_MS);
        }
    });

    let remove = use_callback(window, cx, {
        let forget_notice_later = forget_notice_later.clone();
        let session = session.clone();
        move |id: String| {
            let state = session.state();
            let previous = previous_of(&state.workflow, &id);
            session.act(BuilderAction::StepRemoved { id });
            forget_notice_later.call(());
            let Some(previous) = previous else {
                focus_later(CANVAS_FRAME);
                return;
            };
            focus_node(previous.id());
        }
    });

    let duplicate = use_callback(window, cx, {
        let mint_id = mint_id.clone();
        let session = session.clone();
        move |id: String| {
            let copy_id = mint_id.call(());
            session.act(BuilderAction::StepDuplicated {
                id,
                copy_id: copy_id.clone(),
            });
            focus_node(&copy_id);
        }
    });

    let insert = use_callback(window, cx, {
        let mint_id = mint_id.clone();
        let session = session.clone();
        move |(at, entry): (InsertAt, PaletteEntry)| {
            let id = mint_id.call(());
            session.act(BuilderAction::StepAdded {
                entry_id: entry.id().to_string(),
                at,
                id: id.clone(),
                name: None,
            });
            focus_node(&id);
        }
    });

    let rename_step = use_callback(window, cx, {
        let session = session.clone();
        move |(id, name): (String, String)| {
            session.act(BuilderAction::StepRenamed { id, name });
        }
    });

    let rename_workflow = use_callback(window, cx, {
        let session = session.clone();
        move |name: String| {
            session.act(BuilderAction::WorkflowRenamed { name });
        }
    });

    let undo = use_callback(window, cx, {
        let session = session.clone();
        move |_: ()| session.act(BuilderAction::Undone)
    });

    let redo = use_callback(window, cx, {
        let session = session.clone();
        move |_: ()| session.act(BuilderAction::Redone)
    });

    let undo_from_notice = use_callback(window, cx, {
        let session = session.clone();
        let undo = undo.clone();
        move |_: ()| {
            let notice = session.state().notice;
            let restored_id = notice.and_then(|notice| notice.restores_id);
            undo.call(());
            let Some(restored_id) = restored_id else {
                focus_later(CANVAS_FRAME);
                return;
            };
            focus_node(&restored_id);
        }
    });

    let undo_from_keys = use_callback(window, cx, {
        let echo_key = echo_key.clone();
        let undo = undo.clone();
        move |_: ()| {
            undo.call(());
            echo_key.call(HistoryEcho::Undo);
        }
    });

    let redo_from_keys = use_callback(window, cx, {
        let redo = redo.clone();
        move |_: ()| {
            redo.call(());
            echo_key.call(HistoryEcho::Redo);
        }
    });

    let save = use_callback(window, cx, {
        let session = session.clone();
        move |_: ()| {
            session.act(BuilderAction::SaveStarted);
            let saved = {
                let session = session.clone();
                move || session.act(BuilderAction::Saved)
            };
            timeouts.schedule(saved, SAVE_MS as u64);
        }
    });

    let publish = use_callback(window, cx, {
        let session = session.clone();
        move |is_live: bool| {
            session.act(BuilderAction::Published { is_live });
            forget_notice_later.call(());
        }
    });

    let start_run = use_callback(window, cx, {
        let session = session.clone();
        move |sample_id: SampleId| {
            session.act(BuilderAction::RunStarted { sample_id });
        }
    });

    let run_again = use_callback(window, cx, {
        let session = session.clone();
        let start_run = start_run.clone();
        move |_: ()| {
            let sample_id = session.state().run.sample_id;
            start_run.call(sample_id);
        }
    });

    let clear_run = use_callback(window, cx, {
        let session = session.clone();
        move |_: ()| session.act(BuilderAction::RunCleared)
    });

    let decide = use_callback(window, cx, move |decision: Decision| {
        let step_id = waiting_id_of(&session.state().run);
        session.act(BuilderAction::Decided { decision });
        let Some(step_id) = step_id else {
            return;
        };
        focus_node(&step_id);
    });

    BuilderHandlers {
        echo: echo(),
        mint_id,
        pick_entry,
        select,
        leave_inspector,
        open_inspector,
        open_palette,
        close_palette,
        remove,
        duplicate,
        insert,
        rename_step,
        rename_workflow,
        undo,
        redo,
        undo_from_notice,
        undo_from_keys,
        redo_from_keys,
        save,
        publish,
        start_run,
        run_again,
        clear_run,
        decide,
    }
}
