use leptos::either::Either;
use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::{MoonIcon, SunIcon};
use wasm_bindgen::JsCast;
use web_sys::Element;

use super::theme::{Theme, choose_theme, use_theme};
use super::theme_transition::{TransitionOrigin, centre_of_viewport, origin_of, transition_theme};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const ICON_TURNING: &str = "flex animate-icon-turn motion-reduce:animate-icon-fade";

const ICON_STILL: &str = "flex";

fn icon_class_of(may_turn: bool) -> &'static str {
    if may_turn {
        return ICON_TURNING;
    }
    ICON_STILL
}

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
