use ndekoui_gpui::prelude::*;

use crate::components::blocks::dashboards_01::Dashboards01;
use crate::components::core::android::{Android, AndroidFinish, AndroidStatusBar};
use crate::components::core::iphone::{Iphone, IphoneStatusBar};
use crate::components::core::safari::Safari;

use super::android_screens::lock_screen::{AndroidLockScreen, LockScreenTone as AndroidTone};
use super::iphone_screens::lock_screen::{IphoneLockScreen, LockScreenTone as IphoneTone};

pub struct DevicesHero {
    key: Key,
}

component!(DevicesHero);
ndekoui_gpui::default_new!(DevicesHero);

#[allow(dead_code)]
impl DevicesHero {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DevicesHero {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .relative()
                    .w_full()
                    .max_w(rems(48.0))
                    .px_6()
                    .pt_10()
                    .pb_24()
                    .sm(|look| look.px_12()),
            )
            .child(
                Safari::new()
                    .url("app.tidewell.studio/overview")
                    .aspect_ratio(1.6)
                    .label("The Tidewell Studio overview in a browser")
                    .child(Dashboards01::new()),
            )
            .child(
                Android::new()
                    .look(Look::new().absolute().bottom_8().left_0().w(relative(0.21)))
                    .finish(AndroidFinish::White)
                    .image_src("/images/scenes/scene-02.svg")
                    .status_bar(AndroidStatusBar::Dark)
                    .time("")
                    .label("Lock screen of a phone")
                    .child(AndroidLockScreen::new(AndroidTone::Dark)),
            )
            .child(
                Iphone::new()
                    .look(
                        Look::new()
                            .absolute()
                            .right_0()
                            .bottom_0()
                            .w(relative(0.24)),
                    )
                    .image_src("/images/scenes/scene-07.svg")
                    .status_bar(IphoneStatusBar::Light)
                    .time("")
                    .label("Lock screen of a second phone")
                    .child(IphoneLockScreen::new(IphoneTone::Light)),
            )
    }
}
