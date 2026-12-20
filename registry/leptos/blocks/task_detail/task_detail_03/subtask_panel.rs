use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::PlusIcon;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::kbd::Kbd;

use super::data::Subtask;
use super::motion_parts::height_presence_of;
use super::work_glyphs::{PersonAvatar, StrikeTitle};
use super::work_model::{key_of, person_of};

const ROW: &str =
    "hover:bg-foreground/[0.03] flex h-9 cursor-pointer items-center gap-3 rounded-lg px-2";

const ADD_FORM: &str = "hairline-border border-foreground/20 focus-within:border-foreground/35 flex h-9 items-center gap-3 rounded-lg border-dashed ps-2 pe-1.5 transition-colors";

const TITLE_INPUT: &str = "placeholder:text-muted-foreground/75 h-8 min-w-0 flex-1 bg-transparent text-base outline-none md:text-[13px]";

fn kbd_class_of(can_add: bool) -> String {
    if can_add {
        return cn(&["transition-opacity duration-150"]);
    }
    cn(&["transition-opacity duration-150", "opacity-0"])
}

fn subtask_key_of(subtask: &Subtask) -> String {
    subtask.id.clone()
}

fn subtask_in(subtasks: &[Subtask], id: &str) -> Option<Subtask> {
    let mut candidates = subtasks.iter();
    let found = candidates.find(|subtask| subtask.id == id);
    found.cloned()
}

/// The row's sub-task as the list has it now, or as the row last showed it
/// once it has left the list.
fn kept_subtask_of(found: Option<Subtask>, previous: Option<&Subtask>, first: &Subtask) -> Subtask {
    if let Some(subtask) = found {
        return subtask;
    }
    let kept = previous.unwrap_or(first);
    kept.clone()
}

/// A sub-task: a press anywhere on the row checks it.
#[component]
fn SubtaskRow(
    first: Subtask,
    subtasks: Signal<Vec<Subtask>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_toggle: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let key = key_of(first.number);
    let title = first.title.clone();
    let avatar = first.assignee_id.map(|assignee_id| {
        view! { <PersonAvatar person=person_of(assignee_id) class="size-5 text-[9px]" /> }
    });
    let toggled_id = StoredValue::new(first.id.clone());
    let row_id = first.id.clone();
    let live = Memo::new(move |previous: Option<&Subtask>| {
        let found = subtasks.with(|all| subtask_in(all, &row_id));
        kept_subtask_of(found, previous, &first)
    });
    let is_done = Signal::derive(move || live.with(|subtask| subtask.is_done));
    let toggle = move |_: bool| on_toggle.run(toggled_id.get_value());
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <label class=ROW>
                <Checkbox checked=is_done on_checked_change=toggle />
                <span class="text-muted-foreground hidden w-16 shrink-0 text-xs tabular-nums sm:inline">
                    {key}
                </span>
                <StrikeTitle title=title is_done=is_done class="flex-1" />
                {avatar}
            </label>
        </li>
    }
}

/// The task's sub-tasks, each opening and closing in place, with a dashed
/// line to add one.
#[component]
pub fn SubtaskPanel(
    #[prop(into)] subtasks: Signal<Vec<Subtask>>,
    on_toggle: Callback<String>,
    on_add: Callback<String>,
) -> impl IntoView {
    let title = RwSignal::new(String::new());
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let can_add = Signal::derive(move || title.with(|text| !text.trim().is_empty()));
    let kbd_class = Signal::derive(move || kbd_class_of(can_add.get()));
    let rows = use_presence_list(subtasks, subtask_key_of, PresenceMode::Sync);
    let add = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let trimmed = title.with_untracked(|text| text.trim().to_string());
        if trimmed.is_empty() {
            return;
        }
        on_add.run(trimmed);
        title.set(String::new());
    };
    let change_title = move |event: ev::Event| title.set(event_target_value(&event));
    let handle_key_down = move |event: ev::KeyboardEvent| {
        if event.key() == "Escape" {
            title.set(String::new());
        }
    };
    view! {
        <div class="flex flex-col gap-1">
            <ul>
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <SubtaskRow
                        first=row.item
                        subtasks=subtasks
                        presence=row.presence
                        motion=motion
                        on_toggle=on_toggle
                    />
                </For>
            </ul>
            <form on:submit=add class=ADD_FORM>
                <PlusIcon class="text-muted-foreground size-4 shrink-0" />
                <input
                    value=""
                    prop:value=move || title.get()
                    on:input=change_title
                    on:keydown=handle_key_down
                    aria-label="New sub-task title"
                    placeholder="Add a sub-task"
                    class=TITLE_INPUT
                />
                <Kbd attr:aria-hidden="true" class=kbd_class>
                    "Enter"
                </Kbd>
                <button type="submit" class="sr-only">
                    "Add sub-task"
                </button>
            </form>
        </div>
    }
}
