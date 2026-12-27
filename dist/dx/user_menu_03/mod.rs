use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ChevronsUpDownIcon, Icon, IconProps, LogOutIcon, MonitorIcon, MoonIcon, SettingsIcon, SunIcon,
};
use ndekoui_dioxus::position::Align;
use std::rc::Rc;

use crate::components::popover::{Popover, PopoverContent, PopoverTrigger};
use crate::components::user_menu_03::parts::face::{
    FACE_CHEVRON, FACE_TRIGGER, Face, FaceStage, notice,
};

struct Theme {
    id: &'static str,
    label: &'static str,
    icon: Icon,
    hint: &'static str,
}

const THEME_COUNT: usize = 3;

static THEMES: [Theme; THEME_COUNT] = [
    Theme {
        id: "system",
        label: "System",
        icon: MonitorIcon,
        hint: "Follows your device",
    },
    Theme {
        id: "light",
        label: "Light",
        icon: SunIcon,
        hint: "Light, day and night",
    },
    Theme {
        id: "dark",
        label: "Dark",
        icon: MoonIcon,
        hint: "Dark, day and night",
    },
];

const TILES: &str = "grid grid-cols-3 gap-1 px-1 pt-0.5 pb-1.5";

const TILE: &str = "text-muted-foreground hover:bg-foreground/[0.04] focus-visible:ring-ring/25 aria-checked:bg-foreground/[0.07] aria-checked:text-foreground flex h-15 flex-col items-center justify-center gap-1.5 rounded-md text-xs font-medium outline-none transition-[background-color,color,scale] duration-150 focus-visible:ring-[3px] active:scale-[0.97] motion-reduce:active:scale-100 [&_svg]:size-4";

fn theme_of(id: &str) -> &'static Theme {
    let found = THEMES.iter().find(|theme| theme.id == id);
    found.unwrap_or(&THEMES[0])
}

fn tab_index_of(is_chosen: bool) -> &'static str {
    if is_chosen {
        return "0";
    }
    "-1"
}

fn neighbour_of(id: &str, step: usize) -> &'static str {
    let found = THEMES.iter().position(|theme| theme.id == id);
    let index = found.unwrap_or_default();
    let next = (index + step) % THEME_COUNT;
    THEMES[next].id
}

const FORWARD: usize = 1;

const BACKWARD: usize = THEME_COUNT - 1;

const ROW: &str = "hover:bg-foreground/5 focus-visible:ring-ring/25 flex h-8 w-full items-center gap-2.5 rounded-md px-2 text-left text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:text-muted-foreground [&_svg]:size-4";

#[component]
fn ThemeTile(
    theme: &'static str,
    chosen: Signal<&'static str>,
    wants_focus: Signal<bool>,
) -> Element {
    let mut chosen = chosen;
    let mut wants_focus = wants_focus;
    let mut tile = use_signal(|| None::<Rc<MountedData>>);
    let option = theme_of(theme);
    let is_chosen = chosen() == option.id;
    use_effect(move || {
        let is_target = chosen() == theme && wants_focus();
        if !is_target {
            return;
        }
        wants_focus.set(false);
        if let Some(tile) = tile.peek().clone() {
            spawn(async move {
                let _ = tile.set_focus(true).await;
            });
        }
    });
    let follow_keys = move |event: KeyboardEvent| {
        let step = match event.key() {
            Key::ArrowRight | Key::ArrowDown => FORWARD,
            Key::ArrowLeft | Key::ArrowUp => BACKWARD,
            _ => return,
        };
        event.prevent_default();
        chosen.set(neighbour_of(option.id, step));
        wants_focus.set(true);
    };
    rsx! {
        button {
            r#type: "button",
            role: "radio",
            aria_checked: is_chosen.to_string(),
            tabindex: tab_index_of(is_chosen),
            class: TILE,
            onmounted: move |event: MountedEvent| tile.set(Some(event.data())),
            onclick: move |_| chosen.set(option.id),
            onkeydown: follow_keys,
            {(option.icon)(IconProps::default())}
            "{option.label}"
        }
    }
}

#[component]
pub fn UserMenu03() -> Element {
    let chosen = use_signal(|| THEMES[0].id);
    let wants_focus = use_signal(|| false);
    let hint = theme_of(chosen()).hint;
    rsx! {
        FaceStage {
            Popover {
                PopoverTrigger { class: FACE_TRIGGER,
                    Face { name: "Mika Sorel", hint }
                    ChevronsUpDownIcon { class: FACE_CHEVRON }
                }
                PopoverContent { align: Align::Start, class: "w-61 p-1",
                    p { id: "user-menu-03-theme", class: "text-muted-foreground px-2 py-1.5 text-xs font-medium", "Theme" }
                    div { role: "radiogroup", aria_labelledby: "user-menu-03-theme", class: TILES,
                        for theme in THEMES.iter() {
                            ThemeTile { key: "{theme.id}", theme: theme.id, chosen, wants_focus }
                        }
                    }
                    button { r#type: "button", class: ROW, onclick: notice("The preferences would open here"),
                        SettingsIcon {}
                        "Preferences"
                    }
                    button { r#type: "button", class: ROW, onclick: notice("You would be signed out here"),
                        LogOutIcon {}
                        "Sign out"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
