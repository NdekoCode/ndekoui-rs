//! What opens the search from the bar, as
//! `app/_site/site-search/search-trigger.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::SearchIcon;

use super::search_copy::{FIELD_CLASS, KEY_SHORTCUTS, SEARCH_LABEL};
use super::search_keys::shortcut_label_of;
use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;

#[component]
pub fn SearchField(on_open: Callback<()>) -> impl IntoView {
    let user_agent = window().navigator().user_agent();
    let user_agent = user_agent.unwrap_or_default();
    let shortcut_label = shortcut_label_of(&user_agent);
    let class = cn(&[CONTROL_RECIPE, FIELD_CLASS]);
    view! {
        <button
            type="button"
            on:click=move |_| on_open.run(())
            aria-label=SEARCH_LABEL
            aria-keyshortcuts=KEY_SHORTCUTS
            class=class
        >
            <SearchIcon class="size-4 shrink-0" />
            <span class="min-w-0 flex-1 truncate">"Search"</span>
            <Kbd>{shortcut_label}</Kbd>
        </button>
    }
}

#[component]
pub fn SearchIconButton(on_open: Callback<()>) -> impl IntoView {
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            on_click=move |_| on_open.run(())
            attr:aria-label=SEARCH_LABEL
            attr:aria-keyshortcuts=KEY_SHORTCUTS
            class="lg:hidden"
        >
            <SearchIcon />
        </Button>
    }
}
