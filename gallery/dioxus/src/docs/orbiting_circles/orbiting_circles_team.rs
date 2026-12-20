//! The team of ndekoui's Orbiting Circles page, as
//! `app/docs/orbiting-circles/orbiting-circles-team.tsx` draws it: a button
//! holds the members where they are.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon, UsersIcon};

use crate::components::core::orbiting_circles::OrbitingCircles;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const MEMBERS: [&str; 5] = [
    "Amani Diallo",
    "Lea Moreau",
    "Tomas Ilunga",
    "Noor Haddad",
    "Ines Mbuyi",
];

fn toggle_label_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Resume";
    }
    "Pause"
}

fn member_of(name: &'static str) -> Element {
    rsx! {
        Avatar { class: "size-10", seed: name }
    }
}

#[component]
pub fn OrbitingCirclesTeam() -> Element {
    let mut is_paused = use_signal(|| false);
    let toggle_pause = move |_| is_paused.toggle();
    let toggle_label = toggle_label_of(is_paused());
    let members = MEMBERS.map(member_of).into_iter().collect::<Vec<_>>();

    rsx! {
        div { class: "flex w-full flex-col items-center gap-2 py-4",
            div {
                role: "img",
                "aria-label": "Five members of a fictional team around their workspace",
                class: "relative h-[300px] w-full max-w-sm overflow-hidden",
                span { class: "bg-muted text-muted-foreground absolute top-1/2 left-1/2 flex size-12 -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-xl",
                    UsersIcon { class: "size-5" }
                }
                OrbitingCircles {
                    items: members,
                    radius: 110.0,
                    duration: 30.0,
                    icon_size: 40.0,
                    paused: is_paused(),
                }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: toggle_pause,
                if is_paused() {
                    PlayIcon {}
                }
                if !is_paused() {
                    PauseIcon {}
                }
                {toggle_label}
            }
        }
    }
}
