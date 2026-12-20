//! The wallpapers of ndekoui's Android page, as
//! `app/docs/android/android-screens.tsx` draws them: a lock screen whose
//! picture fades into the next one.

#[path = "lock_screen.rs"]
pub mod lock_screen;

use leptos::prelude::*;

use crate::components::core::android::{Android, AndroidStatusBar};
use crate::components::ui::toggle::{ToggleSize, ToggleVariant};
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use self::lock_screen::{AndroidLockScreen, LockScreenTone};

struct Wallpaper {
    id: &'static str,
    label: &'static str,
    src: &'static str,
    tone: LockScreenTone,
    status_bar: AndroidStatusBar,
}

const WALLPAPERS: [Wallpaper; 3] = [
    Wallpaper {
        id: "blush",
        label: "Blush",
        src: "/images/scenes/scene-05.svg",
        tone: LockScreenTone::Dark,
        status_bar: AndroidStatusBar::Dark,
    },
    Wallpaper {
        id: "sky",
        label: "Sky",
        src: "/images/scenes/scene-08.svg",
        tone: LockScreenTone::Dark,
        status_bar: AndroidStatusBar::Dark,
    },
    Wallpaper {
        id: "night",
        label: "Night",
        src: "/images/scenes/scene-07.svg",
        tone: LockScreenTone::Light,
        status_bar: AndroidStatusBar::Light,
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
pub fn AndroidScreens() -> impl IntoView {
    let wallpaper_id = RwSignal::new(WALLPAPERS[0].id.to_string());
    let wallpaper = move || wallpaper_id.with(|id| wallpaper_of(id));
    let pressed = Signal::derive(move || Some(vec![wallpaper_id.get()]));
    let src = Signal::derive(move || Some(wallpaper().src.to_string()));
    let status_bar = Signal::derive(move || wallpaper().status_bar);
    let label = Signal::derive(move || label_of(wallpaper()));
    let tone = Signal::derive(move || wallpaper().tone);
    let select_wallpaper = move |values: Vec<String>| {
        let Some(next) = values.into_iter().next() else {
            return;
        };
        wallpaper_id.set(next);
    };
    let options = move || {
        let items = WALLPAPERS.iter().map(
            |option| view! { <ToggleGroupItem value=option.id>{option.label}</ToggleGroupItem> },
        );
        items.collect_view()
    };

    view! {
        <div class="flex w-full flex-col items-center gap-6 px-4 py-10">
            <Android class="w-[280px]" image_src=src status_bar=status_bar time="" label=label>
                <AndroidLockScreen tone=tone />
            </Android>
            <ToggleGroup
                travel=true
                variant=ToggleVariant::Outline
                size=ToggleSize::Sm
                attr:aria-label="Wallpaper"
                value=pressed
                on_value_change=select_wallpaper
            >
                {options}
            </ToggleGroup>
        </div>
    }
}
