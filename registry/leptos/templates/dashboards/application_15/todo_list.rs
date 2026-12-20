use leptos::prelude::*;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::checkbox::Checkbox;

use super::data::task_of;

const TASK_ROW: &str = "hover:bg-foreground/[0.04] flex cursor-pointer items-start gap-2.5 rounded-md px-2 py-2 transition-[background-color,scale] duration-150";

const TASK_TITLE: &str = "text-[13px] transition-colors duration-200";

fn done_class_of(is_done: bool) -> &'static str {
    if is_done {
        return "text-muted-foreground line-through decoration-foreground/30";
    }
    ""
}

fn task_key_of(id: &&'static str) -> &'static str {
    id
}

/// One task: a checkbox, its title and when it is due. A task done is struck through.
#[component]
fn TaskRow(
    id: &'static str,
    #[prop(into)] is_done: Signal<bool>,
    #[prop(into)] is_pressed: Signal<bool>,
    on_toggle: Callback<&'static str>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let task = task_of(id);
    let row_class = move || cn(&[TASK_ROW, pressed_quiet_of(is_pressed.get())]);
    let title_class = move || cn(&[TASK_TITLE, done_class_of(is_done.get())]);
    let toggle = move |_: bool| on_toggle.run(id);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <label class=row_class>
                <Checkbox
                    checked=is_done
                    on_checked_change=toggle
                    attr:aria-label=task.title
                    class="mt-0.5"
                />
                <span class="flex min-w-0 flex-1 flex-col leading-snug">
                    <span class=title_class>{task.title}</span>
                    <span class="text-muted-foreground text-xs">{task.due}</span>
                </span>
            </label>
        </li>
    }
}

/// The person's tasks, with the count of those left. A task the agent adds grows in at the top.
#[component]
pub fn TodoList(
    #[prop(into)] task_ids: Signal<Vec<&'static str>>,
    #[prop(into)] done_task_ids: Signal<Vec<&'static str>>,
    #[prop(into)] open_count: Signal<usize>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_toggle: Callback<&'static str>,
) -> impl IntoView {
    let title_id = use_id();
    let heading_id = title_id.clone();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let rows = use_presence_list(task_ids, task_key_of, PresenceMode::Sync);
    let open_value = Signal::derive(move || open_count.get() as f64);
    let row_of = move |id: &'static str, presence: PresenceRow| {
        let is_done = Signal::derive(move || done_task_ids.with(|done| done.contains(&id)));
        let press = format!("task-{id}");
        let is_pressed = Signal::derive(move || pressed.get() == Some(press.as_str()));
        view! {
            <TaskRow
                id=id
                is_done=is_done
                is_pressed=is_pressed
                on_toggle=on_toggle
                presence=presence
                motion=motion
            />
        }
    };
    view! {
        <section
            data-section="tasks"
            aria-labelledby=title_id
            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex scroll-mt-4 flex-col gap-2 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <header class="flex items-baseline gap-2">
                <h2 id=heading_id class="text-sm font-medium">
                    "To do"
                </h2>
                <p class="text-muted-foreground flex items-baseline gap-1 text-xs">
                    <MotionNumber value=open_value />
                    <span>"left"</span>
                </p>
            </header>
            <ul class="-mx-2 flex flex-col">
                <For each=move || rows.rows() key=|row| row.key let:row>
                    {row_of(row.item, row.presence)}
                </For>
            </ul>
        </section>
    }
}
