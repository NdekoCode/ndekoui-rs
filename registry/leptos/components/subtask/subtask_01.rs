use leptos::prelude::*;

use crate::components::ui::checkbox::Checkbox;

use super::parts::motion_parts::RollingCount;
use super::parts::people::person_of;
use super::parts::subtask_data::{
    Subtask, done_count_of, first_subtasks, use_done_state, with_toggled,
};
use super::parts::subtask_parts::{PersonAvatar, ProgressRing, StrikeTitle};

const FIRST_COUNT: usize = 5;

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
            <label class="hover:bg-foreground/[0.03] flex h-9 cursor-pointer items-center gap-3 rounded-lg px-2">
                <Checkbox checked=is_checked on_checked_change=toggle />
                <StrikeTitle title=subtask.title is_done=is_checked />
                {avatar}
            </label>
        </li>
    }
}

/// A checklist of sub-tasks: each check strikes its title and moves the
/// ring, which becomes a check mark once all are done.
#[component]
pub fn Subtask01() -> impl IntoView {
    let subtasks = RwSignal::new(first_subtasks(FIRST_COUNT));
    let done_count = Signal::derive(move || subtasks.with(|all| done_count_of(all)));
    let total = Signal::derive(move || subtasks.with(Vec::len));
    let toggle = Callback::new(move |subtask_id: String| {
        subtasks.update(|current| *current = with_toggled(current, &subtask_id));
    });
    view! {
        <section aria-label="Sub-tasks" class="w-full max-w-md">
            <header class="flex items-center justify-between gap-3 px-2">
                <h3 class="text-sm font-medium">"Sub-tasks"</h3>
                <span class="text-muted-foreground flex items-center gap-1.5 text-xs font-medium">
                    <ProgressRing done=done_count total=total />
                    <span aria-hidden="true" class="flex tabular-nums">
                        <RollingCount value=done_count />
                        "/"
                        {move || total.get()}
                    </span>
                    <span class="sr-only" aria-live="polite">
                        {move || done_count.get()}
                        " of "
                        {move || total.get()}
                        " done"
                    </span>
                </span>
            </header>
            <ul class="mt-2 flex flex-col">
                <For each=move || subtasks.get() key=|subtask| subtask.id.clone() let:subtask>
                    <ChecklistRow subtask=subtask subtasks=subtasks on_toggle=toggle />
                </For>
            </ul>
        </section>
    }
}
