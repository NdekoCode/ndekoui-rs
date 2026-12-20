//! What opens the search from the bar, as
//! `app/_site/site-search/search-trigger.tsx` draws it.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::SearchIcon;

use super::search_copy::{FIELD_CLASS, KEY_SHORTCUTS, SEARCH_LABEL};
use super::search_keys::shortcut_label_of;
use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;

const READ_USER_AGENT: &str = "return navigator.userAgent;";

#[component]
pub fn SearchField(on_open: EventHandler<()>) -> Element {
    // None until the page answers, as ndekoui waits to know the platform.
    let mut shortcut_label = use_signal(|| None::<&'static str>);
    use_future(move || async move {
        let script = document::eval(READ_USER_AGENT);
        let user_agent = script.join::<String>().await;
        if let Ok(user_agent) = user_agent {
            let label = shortcut_label_of(&user_agent);
            shortcut_label.set(Some(label));
        }
    });
    let class = cn(&[CONTROL_RECIPE, FIELD_CLASS]);
    rsx! {
        button {
            r#type: "button",
            onclick: move |_| on_open.call(()),
            "aria-label": SEARCH_LABEL,
            "aria-keyshortcuts": KEY_SHORTCUTS,
            class,
            SearchIcon { class: "size-4 shrink-0" }
            span { class: "min-w-0 flex-1 truncate", "Search" }
            if let Some(label) = shortcut_label() {
                Kbd { {label} }
            }
        }
    }
}

#[component]
pub fn SearchIconButton(on_open: EventHandler<()>) -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            onclick: move |_| on_open.call(()),
            aria_label: SEARCH_LABEL,
            "aria-keyshortcuts": KEY_SHORTCUTS,
            class: "lg:hidden",
            SearchIcon {}
        }
    }
}
