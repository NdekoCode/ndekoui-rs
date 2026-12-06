use leptos::prelude::*;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::ui::checkbox::Checkbox;

use super::parts::motion_parts::{RollingCount, height_presence_of};
use super::parts::people::person_of;
use super::parts::subtask_data::{
    Subtask, done_count_of, is_done, subtasks, use_done_state, with_toggled,
};
use super::parts::subtask_parts::{PersonAvatar, SegmentMeter, StrikeTitle};

const HEADER_BUTTON: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex w-full cursor-pointer flex-col gap-2 rounded-lg px-3 py-2.5 text-left outline-none focus-visible:ring-[3px]";

const CHEVRON: &str = "text-muted-foreground ms-auto size-4 transition-transform duration-200 ease-(--ease-out-strong)";

const ROW_LABEL: &str =
    "hover:bg-foreground/[0.03] flex h-9 cursor-pointer items-center gap-3 rounded-lg px-3";

fn states_of(subtasks: &[Subtask]) -> Vec<bool> {
    let states = subtasks.iter().map(is_done);
    states.collect()
}

fn chevron_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&[CHEVRON, "rotate-180"]);
    }
    cn(&[CHEVRON])
}

#[component]
fn ChecklistRow(
    subtask: Subtask,
    #[prop(into)] subtasks: Signal<Vec<Subtask>>,
    on_toggle: Callback<String>,
) -> impl IntoView {
    let is_checked = use_done_state(subtasks, &subtask);
    let id = StoredValue::new(subtask.id);
    let toggle = move |_: bool| on_toggle.run(id.get_value());
    let avatar = subtask.assignee_id.map(|assignee_id| {
        view! { <PersonAvatar person=person_of(assignee_id) class="ms-auto" /> }
    });
    view! {
        <li>
            <label class=ROW_LABEL>
                <Checkbox checked=is_checked on_checked_change=toggle />
                <StrikeTitle title=subtask.title is_done=is_checked />
                {avatar}
            </label>
        </li>
    }
}

/// Sub-tasks folded under a meter: one segment fills per sub-task done, and
/// the header opens the list.
#[component]
pub fn Subtask06() -> impl IntoView {
    let all_subtasks = RwSignal::new(subtasks());
    let is_open = RwSignal::new(false);
    let list_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let list = use_presence(is_open, motion);
    let done_count = Signal::derive(move || all_subtasks.with(|all| done_count_of(all)));
    let total = move || all_subtasks.with(Vec::len);
    let states = Signal::derive(move || all_subtasks.with(|all| states_of(all)));
    let chevron_class = Signal::derive(move || chevron_class_of(is_open.get()));
    let expanded = move || is_open.get().to_string();
    let toggle_open = move |_| is_open.update(|open| *open = !*open);
    let toggle = Callback::new(move |subtask_id: String| {
        all_subtasks.update(|current| *current = with_toggled(current, &subtask_id));
    });
    view! {
        <section aria-label="Sub-tasks" class="bg-foreground/[0.025] w-full max-w-md rounded-xl p-1">
            <button
                type="button"
                aria-expanded=expanded
                aria-controls=list_id.clone()
                on:click=toggle_open
                class=HEADER_BUTTON
            >
                <span class="flex w-full items-center gap-2">
                    <span class="text-[13px] font-medium">"Sub-tasks"</span>
                    <span class="text-muted-foreground text-xs">
                        <RollingCount value=done_count />
                        " of "
                        {total}
                        " done"
                    </span>
                    <ChevronDownIcon class=chevron_class />
                </span>
                <SegmentMeter states=states class="w-full" />
            </button>
            <div id=list_id>
                <Show when=move || list.is_mounted()>
                    <ul class="overflow-hidden" style=move || list.style() node_ref=list.node()>
                        <For
                            each=move || all_subtasks.get()
                            key=|subtask| subtask.id.clone()
                            let:subtask
                        >
                            <ChecklistRow subtask=subtask subtasks=all_subtasks on_toggle=toggle />
                        </For>
                    </ul>
                </Show>
            </div>
        </section>
    }
}
