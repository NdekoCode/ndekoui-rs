//! The team of ndekoui's Orbiting Circles page, as
//! `app/docs/orbiting-circles/orbiting-circles-team.tsx` draws it: a button
//! holds the members where they are.

use leptos::prelude::*;
use ndekoui_leptos::icons::{PauseIcon, PlayIcon, UsersIcon};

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

fn member_of(name: &'static str) -> AnyView {
    view! { <Avatar class="size-10" seed=name /> }.into_any()
}

#[component]
pub fn OrbitingCirclesTeam() -> impl IntoView {
    let is_paused = RwSignal::new(false);
    let toggle_pause = move |_| is_paused.update(|paused| *paused = !*paused);
    let members = MEMBERS.map(member_of).into_iter().collect::<Vec<_>>();

    view! {
        <div class="flex w-full flex-col items-center gap-2 py-4">
            <div
                role="img"
                aria-label="Five members of a fictional team around their workspace"
                class="relative h-[300px] w-full max-w-sm overflow-hidden"
            >
                <span class="bg-muted text-muted-foreground absolute top-1/2 left-1/2 flex size-12 -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-xl">
                    <UsersIcon class="size-5" />
                </span>
                <OrbitingCircles
                    items=members
                    radius=110.0
                    duration=30.0
                    icon_size=40.0
                    paused=is_paused
                />
            </div>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on_click=Callback::new(toggle_pause)
            >
                <Show when=move || is_paused.get()>
                    <PlayIcon />
                </Show>
                <Show when=move || !is_paused.get()>
                    <PauseIcon />
                </Show>
                {move || toggle_label_of(is_paused.get())}
            </Button>
        </div>
    }
}
