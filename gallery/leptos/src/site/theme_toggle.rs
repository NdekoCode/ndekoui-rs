//! The switch between the light and dark themes, as
//! `app/_site/theme-toggle.tsx` draws it: light opens in a circle from the
//! button, dark closes back into it, and the new icon turns a quarter turn as
//! it grows.

use leptos::either::Either;
use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::{MoonIcon, SunIcon};
use wasm_bindgen::JsCast;
use web_sys::Element;

use super::theme::{Theme, choose_theme, use_theme};
use super::theme_transition::{TransitionOrigin, centre_of_viewport, origin_of, transition_theme};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

/// The new icon turns in, or only fades in with reduced motion. The old icon
/// leaves at once.
const ICON_TURNING: &str = "flex animate-icon-turn motion-reduce:animate-icon-fade";

/// The icon the page starts with does not move.
const ICON_STILL: &str = "flex";

fn icon_class_of(may_turn: bool) -> &'static str {
    if may_turn {
        return ICON_TURNING;
    }
    ICON_STILL
}

/// The button that was pressed, whatever part of it the pointer hit.
fn button_of(event: &MouseEvent) -> Option<Element> {
    let target = event.target()?;
    let element = target.dyn_into::<Element>().ok()?;
    element.closest("button").ok().flatten()
}

fn origin_of_press(event: &MouseEvent) -> TransitionOrigin {
    match button_of(event) {
        Some(button) => origin_of(&button),
        None => centre_of_viewport(),
    }
}

#[component]
pub fn ThemeToggle() -> impl IntoView {
    let page_theme = use_theme();
    let has_mounted = StoredValue::new(false);
    Effect::new(move |_| has_mounted.set_value(true));
    let label = move || {
        let theme = page_theme.get();
        let next_theme = theme.opposite();
        format!("Switch to {} theme", next_theme.as_str())
    };
    let switch_theme = move |event: MouseEvent| {
        let theme = page_theme.get_untracked();
        let next_theme = theme.opposite();
        let origin = origin_of_press(&event);
        let apply = move || choose_theme(page_theme, next_theme);
        transition_theme(next_theme, apply, origin);
    };
    // Each theme has an icon of its own, so a switch puts a new icon in
    // place of the old one, and the new one plays its entrance.
    let icon = move || {
        let theme = page_theme.get();
        let may_turn = has_mounted.get_value();
        let class = icon_class_of(may_turn);
        match theme {
            Theme::Dark => Either::Left(view! {
                <span class=class>
                    <MoonIcon />
                </span>
            }),
            Theme::Light => Either::Right(view! {
                <span class=class>
                    <SunIcon />
                </span>
            }),
        }
    };
    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            attr:aria-label=label
            on_click=switch_theme
        >
            {icon}
        </Button>
    }
}
