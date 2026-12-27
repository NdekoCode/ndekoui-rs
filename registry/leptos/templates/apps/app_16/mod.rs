pub mod data;
pub mod model;
pub mod parts;
pub mod shelf;
pub mod stage;
pub mod top_bar;

use leptos::ev;
use leptos::prelude::*;

use crate::components::ui::live_region::LiveRegion;

use self::model::Studio;
use self::parts::{PartOptions, PartTabs};
use self::shelf::Shelf;
use self::stage::Stage;
use self::top_bar::TopBar;

fn act_on_key(event: &ev::KeyboardEvent, studio: RwSignal<Studio>) {
    let key = event.key();
    let is_command = event.ctrl_key() || event.meta_key();
    if !is_command {
        studio.update(|studio| studio.press_key(&key));
        return;
    }
    if !key.eq_ignore_ascii_case("z") {
        return;
    }
    event.prevent_default();
    if event.shift_key() {
        studio.update(Studio::redo);
        return;
    }
    studio.update(Studio::undo);
}

#[component]
pub fn App16() -> impl IntoView {
    let studio = RwSignal::new(Studio::new());
    let message = Memo::new(move |_| studio.with(|studio| studio.spoken.clone()));
    view! {
        <div
            tabindex="-1"
            on:keydown=move |event: ev::KeyboardEvent| act_on_key(&event, studio)
            class="bg-sidebar text-foreground @container flex h-dvh min-h-[40rem] w-full flex-col overflow-hidden outline-none"
        >
            <TopBar studio=studio />
            <div class="flex min-h-0 flex-1 flex-col @3xl:flex-row @3xl:px-3">
                <main class="flex min-h-0 min-w-0 flex-1 flex-col">
                    <Stage studio=studio />
                    <Shelf studio=studio />
                </main>
                <aside
                    aria-label="Parts of the avatar"
                    class="bg-card @3xl:hairline-ring @3xl:ring-border flex h-[42%] shrink-0 flex-col gap-2 rounded-t-2xl pt-2 @3xl:h-auto @3xl:w-96 @3xl:flex-row @3xl:rounded-xl @3xl:p-3 @3xl:shadow-[0_1px_2px_rgb(0_0_0/0.04)] @5xl:w-[28rem]"
                >
                    <PartTabs studio=studio />
                    <div class="min-h-0 min-w-0 flex-1 overflow-y-auto px-2 pb-3 @3xl:px-0 @3xl:pb-0">
                        <PartOptions studio=studio />
                    </div>
                </aside>
            </div>
            <div class="h-3 shrink-0 max-@3xl:hidden"></div>
            <LiveRegion message=message />
        </div>
    }
}
