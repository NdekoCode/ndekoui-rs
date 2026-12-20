//! The dark phone of ndekoui's Android page, as
//! `app/docs/android/android-dark.tsx` draws it: the agenda in the dark
//! theme, in a white phone.

use leptos::prelude::*;

use crate::components::core::android::{Android, AndroidFinish};

use super::android_agenda::agenda_screen::AgendaScreen;

#[component]
pub fn AndroidDark() -> impl IntoView {
    view! {
        <div class="flex w-full justify-center px-4 py-10">
            <div class="dark">
                <Android
                    class="w-[300px]"
                    finish=AndroidFinish::White
                    label="This week’s agenda on a phone in dark mode"
                >
                    <AgendaScreen />
                </Android>
            </div>
        </div>
    }
}
