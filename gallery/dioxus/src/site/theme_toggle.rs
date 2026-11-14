//! The switch between the light and dark themes, as
//! `app/_site/theme-toggle.tsx` draws it: light opens in a circle from the
//! button, dark closes back into it, and the new icon turns a quarter turn
//! as it grows. Until the page's theme is known, the toggle keeps its room
//! empty, as ndekoui's does until it runs in the browser.

use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MoonIcon, SunIcon};

use super::theme::{Theme, TransitionOrigin, use_page_theme};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// The new icon turns in, or only fades in with reduced motion. The old icon
/// leaves at once.
const ICON_TURNING: &str = "flex animate-icon-turn motion-reduce:animate-icon-fade";

/// The first icon the toggle shows does not move.
const ICON_STILL: &str = "flex";

fn icon_class_of(may_turn: bool) -> &'static str {
    if may_turn {
        return ICON_TURNING;
    }
    ICON_STILL
}

/// The centre of the button, where the circle starts.
async fn centre_of(button: Option<Rc<MountedData>>) -> Option<TransitionOrigin> {
    let button = button?;
    let bounds = button.get_client_rect().await;
    let bounds = bounds.ok()?;
    let centre = bounds.center();
    Some(TransitionOrigin {
        x: centre.x,
        y: centre.y,
    })
}

#[component]
pub fn ThemeToggle() -> Element {
    let page_theme = use_page_theme();
    let mut button = use_hook(|| CopyValue::new(None::<Rc<MountedData>>));
    // Whether an icon was shown before. Writing it draws nothing again, so
    // the first icon keeps its class and never turns.
    let mut has_shown_icon = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let is_known = page_theme.current().is_some();
        if is_known {
            has_shown_icon.set(true);
        }
    });
    let Some(theme) = page_theme.current() else {
        return rsx! {
            span { "aria-hidden": "true", class: "size-7" }
        };
    };
    let next_theme = theme.opposite();
    let label = format!("Switch to {} theme", next_theme.as_str());
    let may_turn = has_shown_icon.cloned();
    let icon_class = icon_class_of(may_turn);
    let keep_button = move |event: MountedEvent| button.set(Some(event.data()));
    let switch_theme = move |_| {
        spawn(async move {
            let pressed = button.cloned();
            let origin = centre_of(pressed).await;
            page_theme.choose(next_theme, origin);
        });
    };
    let glyph = match theme {
        Theme::Dark => rsx! {
            MoonIcon {}
        },
        Theme::Light => rsx! {
            SunIcon {}
        },
    };
    // Each theme's icon has a key of its own, so a switch puts a new icon in
    // place of the old one, and the new one plays its entrance. Without the
    // key, Dioxus would keep the old element and the icon would turn once.
    let icon_key = theme.as_str();
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            aria_label: label,
            onclick: switch_theme,
            onmounted: keep_button,
            span { key: "{icon_key}", class: icon_class, {glyph} }
        }
    }
}
