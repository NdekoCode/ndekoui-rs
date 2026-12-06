use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{PlusIcon, XIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::kbd::Kbd;

use super::parts::motion_parts::{RollingCount, height_presence_of};
use super::parts::subtask_data::{Subtask, first_subtasks, use_done_state, with_toggled};
use super::parts::subtask_parts::{StatusId, StrikeTitle, spoken_text_of};

const FIRST_COUNT: usize = 3;

const FIRST_FREE_NUMBER: u32 = 230;

const ROW: &str =
    "group/row hover:bg-foreground/[0.03] flex h-9 items-center gap-3 rounded-lg ps-2 pe-1";

const REMOVE: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 inline-flex size-7 shrink-0 cursor-pointer items-center justify-center rounded-md opacity-0 transition-opacity outline-none group-focus-within/row:opacity-100 group-hover/row:opacity-100 focus-visible:ring-[3px] pointer-coarse:opacity-100";

const ADD_FORM: &str = "hairline-border border-foreground/20 focus-within:border-foreground/35 mt-1 flex h-9 items-center gap-3 rounded-lg border-dashed ps-2 pe-1.5 transition-colors";

const TITLE_INPUT: &str = "placeholder:text-muted-foreground/75 h-8 min-w-0 flex-1 bg-transparent text-base outline-none md:text-[13px]";

fn next_number_of(subtasks: &[Subtask]) -> u32 {
    let numbers = subtasks.iter().map(|subtask| subtask.number);
    let highest = numbers.fold(FIRST_FREE_NUMBER, u32::max);
    highest + 1
}

fn new_subtask_of(subtasks: &[Subtask], title: &str) -> Subtask {
    let number = next_number_of(subtasks);
    Subtask {
        id: format!("new-{number}"),
        number,
        title: title.to_string(),
        status: StatusId::Todo,
        assignee_id: None,
    }
}

fn without(subtasks: &[Subtask], subtask_id: &str) -> Vec<Subtask> {
    let left = subtasks.iter().filter(|item| item.id != subtask_id);
    left.cloned().collect()
}

fn kbd_class_of(can_add: bool) -> String {
    if can_add {
        return cn(&["transition-opacity duration-150"]);
    }
    cn(&["transition-opacity duration-150", "opacity-0"])
}

fn done_label_of(title: &str) -> String {
    format!("Done: {title}")
}

fn remove_label_of(title: &str) -> String {
    format!("Remove {title}")
}

#[component]
fn EditableRow(
    subtask: Subtask,
    #[prop(into)] subtasks: Signal<Vec<Subtask>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_toggle: Callback<String>,
    on_remove: Callback<Subtask>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let is_checked = use_done_state(subtasks, &subtask);
    let removed = StoredValue::new(subtask.clone());
    let toggle = move |_: bool| removed.with_value(|shown| on_toggle.run(shown.id.clone()));
    let remove = move |_| on_remove.run(removed.get_value());
    let done_label = done_label_of(&subtask.title);
    let remove_label = remove_label_of(&subtask.title);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class=ROW>
                <Checkbox
                    checked=is_checked
                    on_checked_change=toggle
                    attr:aria-label=done_label
                />
                <StrikeTitle title=subtask.title is_done=is_checked class="flex-1" />
                <button type="button" on:click=remove aria-label=remove_label class=REMOVE>
                    <XIcon class="size-3.5" />
                </button>
            </div>
        </li>
    }
}

/// Sub-tasks to add and remove: a new title goes in from the dashed line,
/// and each row opens and closes in place.
#[component]
pub fn Subtask02() -> impl IntoView {
    let subtasks = RwSignal::new(first_subtasks(FIRST_COUNT));
    let title = RwSignal::new(String::new());
    let announcement = RwSignal::new(String::new());
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let can_add = Signal::derive(move || title.with(|text| !text.trim().is_empty()));
    let count = Signal::derive(move || subtasks.with(Vec::len));
    let kbd_class = Signal::derive(move || kbd_class_of(can_add.get()));
    let rows = use_presence_list(
        subtasks,
        |subtask: &Subtask| subtask.id.clone(),
        PresenceMode::Sync,
    );
    let add = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let trimmed = title.with_untracked(|text| text.trim().to_string());
        if trimmed.is_empty() {
            return;
        }
        let subtask = subtasks.with_untracked(|all| new_subtask_of(all, &trimmed));
        subtasks.update(|current| current.push(subtask));
        title.set(String::new());
        announcement.set(format!("Added {trimmed}"));
    };
    let toggle = Callback::new(move |subtask_id: String| {
        subtasks.update(|current| *current = with_toggled(current, &subtask_id));
    });
    let remove = Callback::new(move |subtask: Subtask| {
        subtasks.update(|current| *current = without(current, &subtask.id));
        announcement.set(format!("Removed {}", subtask.title));
    });
    let change_title = move |event: ev::Event| title.set(event_target_value(&event));
    let handle_key_down = move |event: ev::KeyboardEvent| {
        if event.key() == "Escape" {
            title.set(String::new());
        }
    };
    view! {
        <section aria-label="Sub-tasks" class="w-full max-w-md">
            <header class="flex items-center justify-between gap-3 px-2">
                <h3 class="text-sm font-medium">"Sub-tasks"</h3>
                <span class="text-muted-foreground text-xs">
                    <RollingCount value=count />
                    " in this task"
                </span>
            </header>
            <ul class="mt-2">
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <EditableRow
                        subtask=row.item
                        subtasks=subtasks
                        presence=row.presence
                        motion=motion
                        on_toggle=toggle
                        on_remove=remove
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
            <p aria-live="polite" class="sr-only">
                {move || spoken_text_of(announcement.get())}
            </p>
        </section>
    }
}
