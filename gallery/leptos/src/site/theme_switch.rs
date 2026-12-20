//! The light and dark themes as two tabs, as `app/kit/theme-switch.tsx`
//! draws them. The change plays in a circle from the tab that was picked.

use leptos::prelude::*;
use ndekoui_leptos::icons::{MoonIcon, SunIcon};
use ndekoui_leptos::use_id;

use super::theme::{Theme, choose_theme, use_theme};
use super::theme_transition::{TransitionOrigin, centre_of_viewport, origin_of, transition_theme};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

fn theme_named(name: &str) -> Theme {
    if name == Theme::Dark.as_str() {
        return Theme::Dark;
    }
    Theme::Light
}

/// The centre of the tab, where the circle starts.
fn origin_of_tab(tab_id: &str) -> TransitionOrigin {
    let tab = document().get_element_by_id(tab_id);
    match tab {
        Some(tab) => origin_of(&tab),
        None => centre_of_viewport(),
    }
}

#[component]
pub fn ThemeSwitch() -> impl IntoView {
    let page_theme = use_theme();
    let light_id = use_id();
    let dark_id = use_id();
    let light_tab = light_id.clone();
    let dark_tab = dark_id.clone();
    let current = Signal::derive(move || page_theme.get().as_str().to_string());
    let change_theme = move |name: String| {
        let theme = theme_named(&name);
        let tab_id = match theme {
            Theme::Light => &light_id,
            Theme::Dark => &dark_id,
        };
        let origin = origin_of_tab(tab_id);
        let apply = move || choose_theme(page_theme, theme);
        transition_theme(theme, apply, origin);
    };
    view! {
        <Tabs value=current on_value_change=change_theme>
            <TabsList variant=TabsListVariant::Segmented attr:aria-label="Theme">
                <TabsTab value=Theme::Light.as_str() id=light_tab>
                    <SunIcon />
                    "Light"
                </TabsTab>
                <TabsTab value=Theme::Dark.as_str() id=dark_tab>
                    <MoonIcon />
                    "Dark"
                </TabsTab>
            </TabsList>
        </Tabs>
    }
}
