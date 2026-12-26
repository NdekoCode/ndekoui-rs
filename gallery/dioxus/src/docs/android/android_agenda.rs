#[path = "agenda_screen.rs"]
pub mod agenda_screen;

use dioxus::prelude::*;

use crate::components::core::android::Android;

use self::agenda_screen::AgendaScreen;

#[component]
pub fn AndroidAgenda() -> Element {
    rsx! {
        div { class: "flex w-full justify-center px-4 py-10",
            Android { class: "w-[300px]", label: "This week’s agenda on a phone", AgendaScreen {} }
        }
    }
}
