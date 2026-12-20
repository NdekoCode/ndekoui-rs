use leptos::html::Div;
use leptos::prelude::*;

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

/// A step picked in the palette goes after the selected one, or at the end of the flow when none is.
pub fn palette_target_of(selected_id: Option<String>) -> InsertAt {
    let Some(step_id) = selected_id else {
        return InsertAt::End;
    };
    InsertAt::After { step_id }
}

/// What a person does on the builder. The handlers read the state at the moment they run, so the
/// canvas, the top bar and the tool bar stay still while a step is typed into.
#[derive(Clone, Copy)]
pub struct BuilderHandlers {
    pub echo: Signal<Option<HistoryEcho>>,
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

pub fn use_builder_handlers(
    root_ref: NodeRef<Div>,
    state: Signal<BuilderState>,
    act: Callback<BuilderAction>,
    has_inspector_sheet: Signal<bool>,
    has_palette_sheet: Signal<bool>,
) -> BuilderHandlers {
    let timeouts = use_timeouts();
    let (echo, echo_key) = use_press::<HistoryEcho>();
    let minted_count = StoredValue::new(0_u32);

    let mint_id = Callback::new(move |_: ()| {
        minted_count.update_value(|count| *count += 1);
        let count = minted_count.get_value();
        format!("step-{count}")
    });

    // The notice an action shows is the next one: its token is read before the action lands.
    let next_notice_token = move || state.with_untracked(|state| state.notice_count) + 1;

    let forget_notice_later = move |token: u32| {
        timeouts.schedule(
            move || act.run(BuilderAction::NoticeCleared { token }),
            NOTICE_MS,
        );
    };

    // In the sheet of a narrow page a pick closes the sheet, and the focus goes to the step that arrived.
    let pick_entry = Callback::new(move |entry: PaletteEntry| {
        let id = mint_id.run(());
        let selected_id = state.with_untracked(|state| state.selected_id.clone());
        let at = palette_target_of(selected_id);
        act.run(BuilderAction::StepAdded {
            entry_id: entry.id().to_string(),
            at,
            id: id.clone(),
            name: None,
        });
        if !has_palette_sheet.get_untracked() {
            return;
        }
        act.run(BuilderAction::PaletteSheet { is_open: false });
        focus_node(root_ref, &id);
    });

    // Enter or Space on a step moves the focus to the heading of its setup. A tap only selects.
    let select = Callback::new(move |(id, is_from_keyboard): (String, bool)| {
        act.run(BuilderAction::Selected { id: Some(id) });
        if !is_from_keyboard {
            return;
        }
        if has_inspector_sheet.get_untracked() {
            act.run(BuilderAction::InspectorSheet { is_open: true });
        }
        focus_later(root_ref, INSPECTOR_HEADING.to_string());
    });

    // Escape in the setup gives the focus back to the step it belongs to.
    let leave_inspector = Callback::new(move |_: ()| {
        let selected_id = state.with_untracked(|state| state.selected_id.clone());
        if has_inspector_sheet.get_untracked() {
            act.run(BuilderAction::InspectorSheet { is_open: false });
        }
        let Some(selected_id) = selected_id else {
            focus_later(root_ref, CANVAS_FRAME.to_string());
            return;
        };
        focus_node(root_ref, &selected_id);
    });

    let open_inspector = Callback::new(move |_: ()| {
        act.run(BuilderAction::InspectorSheet { is_open: true });
        focus_later(root_ref, INSPECTOR_HEADING.to_string());
    });

    let open_palette = Callback::new(move |_: ()| {
        act.run(BuilderAction::PaletteSheet { is_open: true });
        focus_later(root_ref, "[data-sheet-close=\"palette\"]".to_string());
    });

    let close_palette = Callback::new(move |_: ()| {
        act.run(BuilderAction::PaletteSheet { is_open: false });
        focus_later(root_ref, "[data-sheet-open=\"palette\"]".to_string());
    });

    // The step leaves with its button, so the focus goes to the step read just before it.
    let remove = Callback::new(move |id: String| {
        let previous = state.with_untracked(|state| previous_of(&state.workflow, &id));
        let token = next_notice_token();
        act.run(BuilderAction::StepRemoved { id });
        forget_notice_later(token);
        let Some(previous) = previous else {
            focus_later(root_ref, CANVAS_FRAME.to_string());
            return;
        };
        focus_node(root_ref, previous.id());
    });

    let duplicate = Callback::new(move |id: String| {
        let copy_id = mint_id.run(());
        act.run(BuilderAction::StepDuplicated {
            id,
            copy_id: copy_id.clone(),
        });
        focus_node(root_ref, &copy_id);
    });

    let insert = Callback::new(move |(at, entry): (InsertAt, PaletteEntry)| {
        let id = mint_id.run(());
        act.run(BuilderAction::StepAdded {
            entry_id: entry.id().to_string(),
            at,
            id: id.clone(),
            name: None,
        });
        focus_node(root_ref, &id);
    });

    let rename_step = Callback::new(move |(id, name): (String, String)| {
        act.run(BuilderAction::StepRenamed { id, name });
    });

    let rename_workflow = Callback::new(move |name: String| {
        act.run(BuilderAction::WorkflowRenamed { name });
    });

    let undo = Callback::new(move |_: ()| act.run(BuilderAction::Undone));

    let redo = Callback::new(move |_: ()| act.run(BuilderAction::Redone));

    // The line that offered Undo leaves once it is pressed, so the focus goes to the step it brought back.
    let undo_from_notice = Callback::new(move |_: ()| {
        let restored_id = state.with_untracked(|state| {
            let notice = state.notice.as_ref();
            notice.and_then(|notice| notice.restores_id.clone())
        });
        undo.run(());
        let Some(restored_id) = restored_id else {
            focus_later(root_ref, CANVAS_FRAME.to_string());
            return;
        };
        focus_node(root_ref, &restored_id);
    });

    let undo_from_keys = Callback::new(move |_: ()| {
        undo.run(());
        echo_key.run(HistoryEcho::Undo);
    });

    let redo_from_keys = Callback::new(move |_: ()| {
        redo.run(());
        echo_key.run(HistoryEcho::Redo);
    });

    // A backend would answer the save itself: here it comes back after a moment.
    let save = Callback::new(move |_: ()| {
        act.run(BuilderAction::SaveStarted);
        timeouts.schedule(move || act.run(BuilderAction::Saved), SAVE_MS as u64);
    });

    let publish = Callback::new(move |is_live: bool| {
        let token = next_notice_token();
        act.run(BuilderAction::Published { is_live });
        forget_notice_later(token);
    });

    let start_run = Callback::new(move |sample_id: SampleId| {
        act.run(BuilderAction::RunStarted { sample_id });
    });

    // Test run in the top bar sends the email of the last run again.
    let run_again = Callback::new(move |_: ()| {
        let sample_id = state.with_untracked(|state| state.run.sample_id);
        start_run.run(sample_id);
    });

    let clear_run = Callback::new(move |_: ()| act.run(BuilderAction::RunCleared));

    // The two buttons leave with the card, so the focus goes to the step, which now says what was decided.
    let decide = Callback::new(move |decision: Decision| {
        let step_id = state.with_untracked(|state| waiting_id_of(&state.run));
        act.run(BuilderAction::Decided { decision });
        let Some(step_id) = step_id else {
            return;
        };
        focus_node(root_ref, &step_id);
    });

    BuilderHandlers {
        echo,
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
