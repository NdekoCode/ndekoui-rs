//! The wallpapers of ndekoui's iPhone page, as
//! `app/docs/iphone/iphone-screens.tsx` draws them: a lock screen whose
//! picture fades into the next one.

#[path = "lock_screen.rs"]
pub mod lock_screen;

use dioxus::prelude::*;

use crate::components::core::iphone::{Iphone, IphoneStatusBar};
use crate::components::ui::toggle::{ToggleSize, ToggleVariant};
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use self::lock_screen::{IphoneLockScreen, LockScreenTone};

struct Wallpaper {
    id: &'static str,
    label: &'static str,
    src: &'static str,
    tone: LockScreenTone,
    status_bar: IphoneStatusBar,
}

const WALLPAPERS: [Wallpaper; 3] = [
    Wallpaper {
        id: "lavender",
        label: "Lavender",
        src: "/images/scenes/scene-01.svg",
        tone: LockScreenTone::Dark,
        status_bar: IphoneStatusBar::Dark,
    },
    Wallpaper {
        id: "mint",
        label: "Mint",
        src: "/images/scenes/scene-02.svg",
        tone: LockScreenTone::Dark,
        status_bar: IphoneStatusBar::Dark,
    },
    Wallpaper {
        id: "night",
        label: "Night",
        src: "/images/scenes/scene-07.svg",
        tone: LockScreenTone::Light,
        status_bar: IphoneStatusBar::Light,
    },
];

fn wallpaper_of(id: &str) -> &'static Wallpaper {
    let found = WALLPAPERS.iter().find(|wallpaper| wallpaper.id == id);
    found.unwrap_or(&WALLPAPERS[0])
}

fn label_of(wallpaper: &Wallpaper) -> String {
    let name = wallpaper.label;
    format!("Lock screen with the {name} wallpaper")
}

#[component]
pub fn IphoneScreens() -> Element {
    let mut wallpaper_id = use_signal(|| WALLPAPERS[0].id.to_string());
    let pressed = wallpaper_id();
    let wallpaper = wallpaper_of(&pressed);
    let select_wallpaper = move |values: Vec<String>| {
        let Some(next) = values.into_iter().next() else {
            return;
        };
        wallpaper_id.set(next);
    };

    rsx! {
        div { class: "flex w-full flex-col items-center gap-6 px-4 py-10",
            Iphone {
                class: "w-[280px]",
                image_src: wallpaper.src,
                status_bar: wallpaper.status_bar,
                time: "",
                label: label_of(wallpaper),
                IphoneLockScreen { tone: wallpaper.tone }
            }
            ToggleGroup {
                travel: true,
                variant: ToggleVariant::Outline,
                size: ToggleSize::Sm,
                aria_label: "Wallpaper",
                value: vec![pressed],
                on_value_change: select_wallpaper,
                for option in &WALLPAPERS {
                    ToggleGroupItem { key: "{option.id}", value: option.id, {option.label} }
                }
            }
        }
    }
}
