pub mod lock_screen;

use ndekoui_gpui::prelude::*;

use crate::components::core::android::{Android, AndroidStatusBar};
use crate::components::ui::toggle::{ToggleSize, ToggleVariant};
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use self::lock_screen::{AndroidLockScreen, LockScreenTone};

#[derive(Clone)]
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

pub struct AndroidScreens {
    key: Key,
}

component!(AndroidScreens);
ndekoui_gpui::default_new!(AndroidScreens);

#[allow(dead_code)]
impl AndroidScreens {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AndroidScreens {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let wallpaper_id = use_signal(window, cx, || WALLPAPERS[0].id.to_string());
        let pressed = wallpaper_id();
        let wallpaper = wallpaper_of(&pressed);
        let select_wallpaper = move |values: Vec<String>| {
            let Some(next) = values.into_iter().next() else {
                return;
            };
            wallpaper_id.set(next);
        };

        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .flex_col()
                    .items_center()
                    .gap_6()
                    .px_4()
                    .py_10(),
            )
            .child(
                Android::new()
                    .look(Look::new().w(px(280.0)))
                    .image_src(wallpaper.src)
                    .status_bar(wallpaper.status_bar)
                    .time("")
                    .label(label_of(wallpaper))
                    .child(AndroidLockScreen::new(wallpaper.tone)),
            )
            .child(
                ToggleGroup::new()
                    .travel(true)
                    .variant(ToggleVariant::Outline)
                    .size(ToggleSize::Sm)
                    .aria_label("Wallpaper")
                    .value(vec![pressed])
                    .on_value_change(select_wallpaper)
                    .children(WALLPAPERS.iter().map(|option| {
                        ToggleGroupItem::new()
                            .key(option.id)
                            .value(option.id)
                            .child(option.label)
                    })),
            )
    }
}
