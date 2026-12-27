pub mod data;
pub mod model;
pub mod parts;
pub mod shelf;
pub mod stage;
pub mod top_bar;

use dioxus::prelude::*;

use crate::components::ui::live_region::LiveRegion;

use self::model::Studio;
use self::parts::{PartOptions, PartTabs};
use self::shelf::Shelf;
use self::stage::Stage;
use self::top_bar::TopBar;

fn act_on_key(event: &KeyboardEvent, mut studio: Signal<Studio>) {
    let key = event.key().to_string();
    let modifiers = event.modifiers();
    let is_command = modifiers.ctrl() || modifiers.meta();
    if !is_command {
        studio.write().press_key(&key);
        return;
    }
    if !key.eq_ignore_ascii_case("z") {
        return;
    }
    event.prevent_default();
    if modifiers.shift() {
        studio.write().redo();
        return;
    }
    studio.write().undo();
}

#[component]
pub fn App16() -> Element {
    let studio = use_signal(Studio::new);
    let message = studio.read().spoken.clone();
    rsx! {
        div {
            tabindex: "-1",
            onkeydown: move |event: KeyboardEvent| act_on_key(&event, studio),
            class: "bg-sidebar text-foreground @container flex h-dvh min-h-[40rem] w-full flex-col overflow-hidden outline-none",
            TopBar { studio }
            div { class: "flex min-h-0 flex-1 flex-col @3xl:flex-row @3xl:px-3",
                main { class: "flex min-h-0 min-w-0 flex-1 flex-col",
                    Stage { studio }
                    Shelf { studio }
                }
                aside { "aria-label": "Parts of the avatar", class: "bg-card @3xl:hairline-ring @3xl:ring-border flex h-[42%] shrink-0 flex-col gap-2 rounded-t-2xl pt-2 @3xl:h-auto @3xl:w-96 @3xl:flex-row @3xl:rounded-xl @3xl:p-3 @3xl:shadow-[0_1px_2px_rgb(0_0_0/0.04)] @5xl:w-[28rem]",
                    PartTabs { studio }
                    div { class: "min-h-0 min-w-0 flex-1 overflow-y-auto px-2 pb-3 @3xl:px-0 @3xl:pb-0",
                        PartOptions { studio }
                    }
                }
            }
            div { class: "h-3 shrink-0 max-@3xl:hidden" }
            LiveRegion { message }
        }
    }
}
