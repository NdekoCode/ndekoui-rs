//! The first picture of ndekoui's Safari page, a window between two phones, as
//! `app/docs/safari/devices-hero.tsx` draws it.

use leptos::prelude::*;

use crate::components::blocks::dashboards::dashboards_01::Dashboards01;
use crate::components::core::android::{Android, AndroidFinish, AndroidStatusBar};
use crate::components::core::iphone::{Iphone, IphoneStatusBar};
use crate::components::core::safari::Safari;

use super::android_screens::lock_screen::{AndroidLockScreen, LockScreenTone as AndroidTone};
use super::iphone_screens::lock_screen::{IphoneLockScreen, LockScreenTone as IphoneTone};

#[component]
pub fn DevicesHero() -> impl IntoView {
    view! {
        <div class="relative w-full max-w-3xl px-6 pt-10 pb-24 sm:px-12">
            <Safari
                url="app.tidewell.studio/overview"
                aspect_ratio=1.6
                label="The Tidewell Studio overview in a browser"
            >
                <Dashboards01 />
            </Safari>
            <Android
                class="absolute bottom-8 left-0 w-[21%]"
                finish=AndroidFinish::White
                image_src="/images/scenes/scene-02.svg"
                status_bar=AndroidStatusBar::Dark
                time=""
                label="Lock screen of a phone"
            >
                <AndroidLockScreen tone=AndroidTone::Dark />
            </Android>
            <Iphone
                class="absolute right-0 bottom-0 w-[24%]"
                image_src="/images/scenes/scene-07.svg"
                status_bar=IphoneStatusBar::Light
                time=""
                label="Lock screen of a second phone"
            >
                <IphoneLockScreen tone=IphoneTone::Light />
            </Iphone>
        </div>
    }
}
