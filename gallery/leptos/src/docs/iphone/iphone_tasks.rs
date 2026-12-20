//! The phone of tasks of ndekoui's iPhone page, as
//! `app/docs/iphone/iphone-tasks.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::iphone::Iphone;

#[path = "task_screen.rs"]
pub mod task_screen;

use self::task_screen::TaskScreen;

#[component]
pub fn IphoneTasks() -> impl IntoView {
    view! {
        <div class="flex w-full justify-center px-4 py-10">
            <Iphone class="w-[300px]" label="Today’s tasks on a phone">
                <TaskScreen />
            </Iphone>
        </div>
    }
}
