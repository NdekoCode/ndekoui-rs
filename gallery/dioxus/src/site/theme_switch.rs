//! The light and dark themes as two tabs, as `app/kit/theme-switch.tsx`
//! draws them. The change plays in a circle from the tab that was picked.
//! Until the page's theme is known, the switch keeps its room empty, as
//! ndekoui's does until it runs in the browser.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MoonIcon, SunIcon};
use ndekoui_dioxus::use_id;

use super::theme::{Theme, TransitionOrigin, use_page_theme};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

/// Sends the centre of the element whose id it receives, or `null`.
const READ_CENTRE: &str = r#"
const id = await dioxus.recv();
const element = document.getElementById(id);
if (element === null) {
  dioxus.send(null);
} else {
  const box = element.getBoundingClientRect();
  const x = box.left + box.width / 2;
  const y = box.top + box.height / 2;
  dioxus.send({ x, y });
}
"#;

fn theme_named(name: &str) -> Theme {
    if name == Theme::Dark.as_str() {
        return Theme::Dark;
    }
    Theme::Light
}

/// The centre of the tab, where the circle starts.
async fn origin_of_tab(tab_id: String) -> Option<TransitionOrigin> {
    let mut reading = document::eval(READ_CENTRE);
    reading.send(tab_id).ok()?;
    let centre = reading.recv::<Option<TransitionOrigin>>().await;
    centre.ok().flatten()
}

#[component]
pub fn ThemeSwitch() -> Element {
    let page_theme = use_page_theme();
    let light_id = use_id();
    let dark_id = use_id();
    let Some(current) = page_theme.current() else {
        return rsx! {
            div { class: "h-8 w-[156px]", "aria-hidden": "true" }
        };
    };
    let light_tab = light_id.clone();
    let dark_tab = dark_id.clone();
    let change_theme = move |name: String| {
        let theme = theme_named(&name);
        let tab_id = match theme {
            Theme::Light => light_id.clone(),
            Theme::Dark => dark_id.clone(),
        };
        spawn(async move {
            let origin = origin_of_tab(tab_id).await;
            page_theme.choose(theme, origin);
        });
    };
    rsx! {
        Tabs { value: current.as_str(), on_value_change: change_theme,
            TabsList { variant: TabsListVariant::Segmented, aria_label: "Theme",
                TabsTab { value: Theme::Light.as_str(), id: light_tab,
                    SunIcon {}
                    "Light"
                }
                TabsTab { value: Theme::Dark.as_str(), id: dark_tab,
                    MoonIcon {}
                    "Dark"
                }
            }
        }
    }
}
