pub mod approval_card;
pub mod data;
pub mod files;
pub mod marks;
pub mod model;
pub mod pane_bar;
pub mod run_view;
pub mod tasks;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_interval;

use crate::components::ui::live_region::LiveRegion;

use self::files::Files;
use self::model::{Desk, Pane};
use self::pane_bar::PaneBar;
use self::run_view::RunView;
use self::tasks::Tasks;

const TICK_MS: u64 = 1_100;

fn act_on_key(event: &ev::KeyboardEvent, desk: RwSignal<Desk>) {
    let is_command = event.ctrl_key() || event.meta_key();
    if is_command {
        return;
    }
    desk.update(|desk| desk.press_key(&event.key()));
}

fn pane_look_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "";
    }
    "hidden"
}

#[component]
pub fn App19() -> impl IntoView {
    let desk = RwSignal::new(Desk::new());
    let is_working = Memo::new(move |_| desk.with(Desk::is_working));
    Effect::new(move |_| {
        if !is_working.get() {
            return;
        }
        let timer = start_interval(move || desk.update(Desk::tick), TICK_MS);
        on_cleanup(move || timer.clear());
    });
    let pane = Memo::new(move |_| desk.with(|desk| desk.pane));
    let message = Memo::new(move |_| desk.with(|desk| desk.spoken.clone()));
    let tasks_class = move || {
        cn(&[
            "min-h-0 w-full min-w-0 @3xl:col-start-1 @3xl:row-start-1 @3xl:block",
            pane_look_of(pane.get() == Pane::Tasks),
        ])
    };
    let run_class = move || {
        cn(&[
            "bg-card @3xl:hairline-ring @3xl:ring-border min-h-0 min-w-0 flex-1 @3xl:col-start-2 @3xl:row-span-2 @3xl:row-start-1 @3xl:my-3 @3xl:mr-3 @3xl:block @3xl:rounded-xl @3xl:shadow-[0_1px_2px_rgb(0_0_0/0.04)] @5xl:row-span-1 @5xl:mr-0",
            pane_look_of(pane.get() == Pane::Run),
        ])
    };
    let files_class = move || {
        cn(&[
            "min-h-0 w-full min-w-0 @3xl:col-start-1 @3xl:row-start-2 @3xl:block @3xl:max-h-80 @3xl:overflow-y-auto @5xl:col-start-3 @5xl:row-start-1 @5xl:max-h-none",
            pane_look_of(pane.get() == Pane::Files),
        ])
    };
    view! {
        <div
            tabindex="-1"
            on:keydown=move |event: ev::KeyboardEvent| act_on_key(&event, desk)
            class="bg-sidebar text-foreground @container flex h-dvh min-h-[40rem] w-full flex-col overflow-hidden outline-none"
        >
            <div class="flex min-h-0 flex-1 @3xl:grid @3xl:grid-cols-[18rem_minmax(0,1fr)] @3xl:grid-rows-[minmax(0,1fr)_auto] @5xl:grid-cols-[18rem_minmax(0,1fr)_18rem] @5xl:grid-rows-[minmax(0,1fr)]">
                <aside aria-label="Tasks" class=tasks_class>
                    <Tasks desk=desk />
                </aside>
                <main class=run_class>
                    <RunView desk=desk />
                </main>
                <aside aria-label="Files" class=files_class>
                    <Files desk=desk />
                </aside>
            </div>
            <PaneBar desk=desk />
            <LiveRegion message=message />
        </div>
    }
}
