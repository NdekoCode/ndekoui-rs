use dioxus::prelude::*;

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

/// How long the line "Step removed, Undo" stays in the tool bar.
const NOTICE_MS: u64 = 6000;

type BuilderSession = Session<BuilderState, BuilderAction>;

/// A step picked in the palette goes after the selected one, or at the end of the flow when none is.
pub fn palette_target_of(selected_id: Option<String>) -> InsertAt {
    let Some(step_id) = selected_id else {
        return InsertAt::End;
    };
    InsertAt::After { step_id }
}

/// What a person does on the builder. Each handler keeps its identity and reads the state at the
/// moment it runs, so the canvas, the top bar and the tool bar stay still while a step is typed into.
pub struct BuilderHandlers {
    /// The key that played Undo or Redo last, shown on its button for a moment.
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

/// `has_inspector_sheet` and `has_palette_sheet` say the inspector and the palette live in sheets
/// on this page: a pick or a key then opens or closes the sheet too.
pub fn use_builder_handlers(
    session: BuilderSession,
    has_inspector_sheet: bool,
    has_palette_sheet: bool,
) -> BuilderHandlers {
    let timeouts = use_timeouts();
    let (echo, echo_key) = use_press::<HistoryEcho>();
    let minted_count = use_hook(|| CopyValue::new(0_u32));

    let mint_id = use_callback(move |_: ()| {
        let mut minted_count = minted_count;
        let next = minted_count.cloned() + 1;
        minted_count.set(next);
        format!("step-{next}")
    });

    // In the sheet of a narrow page a pick closes the sheet, and the focus goes to the step that arrived.
    let pick_entry = use_callback(move |entry: PaletteEntry| {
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
            focus_node(session.mark(), &id);
        }
    });

    // Enter or Space on a step moves the focus to the heading of its setup. A tap only selects.
    let select = use_callback(move |(id, is_from_keyboard): (String, bool)| {
        session.act(BuilderAction::Selected { id: Some(id) });
        if !is_from_keyboard {
            return;
        }
        if has_inspector_sheet {
            session.act(BuilderAction::InspectorSheet { is_open: true });
        }
        focus_later(session.mark(), INSPECTOR_HEADING);
    });

    // Escape in the setup gives the focus back to the step it belongs to.
    let leave_inspector = use_callback(move |_: ()| {
        let selected_id = session.state().selected_id;
        if has_inspector_sheet {
            session.act(BuilderAction::InspectorSheet { is_open: false });
        }
        let Some(selected_id) = selected_id else {
            focus_later(session.mark(), CANVAS_FRAME);
            return;
        };
        focus_node(session.mark(), &selected_id);
    });

    let open_inspector = use_callback(move |_: ()| {
        session.act(BuilderAction::InspectorSheet { is_open: true });
        focus_later(session.mark(), INSPECTOR_HEADING);
    });

    let open_palette = use_callback(move |_: ()| {
        session.act(BuilderAction::PaletteSheet { is_open: true });
        focus_later(session.mark(), "[data-sheet-close=\"palette\"]");
    });

    let close_palette = use_callback(move |_: ()| {
        session.act(BuilderAction::PaletteSheet { is_open: false });
        focus_later(session.mark(), "[data-sheet-open=\"palette\"]");
    });

    let forget_notice_later = use_callback(move |_: ()| {
        let token = session.state().notice_count + 1;
        let forget = move || session.act(BuilderAction::NoticeCleared { token });
        timeouts.schedule(forget, NOTICE_MS);
    });

    // The step leaves with its button, so the focus goes to the step read just before it.
    let remove = use_callback(move |id: String| {
        let state = session.state();
        let previous = previous_of(&state.workflow, &id);
        session.act(BuilderAction::StepRemoved { id });
        forget_notice_later.call(());
        let Some(previous) = previous else {
            focus_later(session.mark(), CANVAS_FRAME);
            return;
        };
        focus_node(session.mark(), previous.id());
    });

    let duplicate = use_callback(move |id: String| {
        let copy_id = mint_id.call(());
        session.act(BuilderAction::StepDuplicated {
            id,
            copy_id: copy_id.clone(),
        });
        focus_node(session.mark(), &copy_id);
    });

    let insert = use_callback(move |(at, entry): (InsertAt, PaletteEntry)| {
        let id = mint_id.call(());
        session.act(BuilderAction::StepAdded {
            entry_id: entry.id().to_string(),
            at,
            id: id.clone(),
            name: None,
        });
        focus_node(session.mark(), &id);
    });

    let rename_step = use_callback(move |(id, name): (String, String)| {
        session.act(BuilderAction::StepRenamed { id, name });
    });

    let rename_workflow = use_callback(move |name: String| {
        session.act(BuilderAction::WorkflowRenamed { name });
    });

    let undo = use_callback(move |_: ()| session.act(BuilderAction::Undone));

    let redo = use_callback(move |_: ()| session.act(BuilderAction::Redone));

    // The line that offered Undo leaves once it is pressed, so the focus goes to the step it brought back.
    let undo_from_notice = use_callback(move |_: ()| {
        let notice = session.state().notice;
        let restored_id = notice.and_then(|notice| notice.restores_id);
        undo.call(());
        let Some(restored_id) = restored_id else {
            focus_later(session.mark(), CANVAS_FRAME);
            return;
        };
        focus_node(session.mark(), &restored_id);
    });

    let undo_from_keys = use_callback(move |_: ()| {
        undo.call(());
        echo_key.call(HistoryEcho::Undo);
    });

    let redo_from_keys = use_callback(move |_: ()| {
        redo.call(());
        echo_key.call(HistoryEcho::Redo);
    });

    // A backend would answer the save itself: here it comes back after a moment.
    let save = use_callback(move |_: ()| {
        session.act(BuilderAction::SaveStarted);
        let saved = move || session.act(BuilderAction::Saved);
        timeouts.schedule(saved, SAVE_MS as u64);
    });

    let publish = use_callback(move |is_live: bool| {
        session.act(BuilderAction::Published { is_live });
        forget_notice_later.call(());
    });

    let start_run = use_callback(move |sample_id: SampleId| {
        session.act(BuilderAction::RunStarted { sample_id });
    });

    // Test run in the top bar sends the email of the last run again.
    let run_again = use_callback(move |_: ()| {
        let sample_id = session.state().run.sample_id;
        start_run.call(sample_id);
    });

    let clear_run = use_callback(move |_: ()| session.act(BuilderAction::RunCleared));

    // The two buttons leave with the card, so the focus goes to the step, which now says what was decided.
    let decide = use_callback(move |decision: Decision| {
        let step_id = waiting_id_of(&session.state().run);
        session.act(BuilderAction::Decided { decision });
        let Some(step_id) = step_id else {
            return;
        };
        focus_node(session.mark(), &step_id);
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
