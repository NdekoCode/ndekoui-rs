use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{RefreshCwIcon, RotateCcwIcon};
use ndekoui_leptos::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::skeleton::Skeleton;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};

use super::dashboard_card::DashboardCard;
use super::data::{ACTIVITY, ActivityEntry, LOAD_DURATION_MS};
use super::motion_parts::fade_presence;
use super::people::person_of;
use super::working_cards::PersonAvatar;

const SKELETON_ROWS: [&str; 3] = ["first", "second", "third"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum LoadState {
    Failed,
    Loading,
    Loaded,
}

fn meta_of(state: LoadState) -> &'static str {
    match state {
        LoadState::Failed => "Not loaded",
        LoadState::Loading => "Loading",
        LoadState::Loaded => "Last 24 hours",
    }
}

/// The key React gives the state's slot.
fn state_key_of(state: &LoadState) -> &'static str {
    match state {
        LoadState::Failed => "failed",
        LoadState::Loading => "loading",
        LoadState::Loaded => "loaded",
    }
}

#[component]
fn FailedNotice(on_retry: Callback<()>) -> impl IntoView {
    view! {
        <div class="flex items-start gap-3 py-1">
            <StatusOrb tone=StatusOrbTone::Error size=StatusOrbSize::Sm class="mt-px" />
            <div class="min-w-0 flex-1">
                <p class="text-[13px] font-medium">"Couldn’t load recent activity"</p>
                <p class="text-muted-foreground mt-0.5 text-[13px] text-pretty">
                    "The activity service took too long to answer, the other cards are up to date"
                </p>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=move |_| on_retry.run(())
                    class="mt-3"
                >
                    <RotateCcwIcon />
                    "Retry"
                </Button>
            </div>
        </div>
    }
}

#[component]
fn ActivitySkeleton() -> impl IntoView {
    let rows = move || {
        let rows = SKELETON_ROWS.iter().map(|_| {
            view! {
                <div class="flex items-center gap-2.5">
                    <Skeleton class="size-6 rounded-full" />
                    <Skeleton class="h-2.5 w-2/5" />
                    <Skeleton class="ms-auto h-2.5 w-8" />
                </div>
            }
        });
        rows.collect_view()
    };
    view! {
        <div aria-busy="true" class="flex flex-col gap-3 py-1">
            <span class="sr-only">"Loading recent activity"</span>
            {rows}
        </div>
    }
}

fn activity_row_of(entry: &'static ActivityEntry) -> impl IntoView {
    let person = person_of(entry.person_id);
    view! {
        <li class="flex items-center gap-2.5">
            <PersonAvatar person=person />
            <p class="text-muted-foreground min-w-0 flex-1 truncate text-[13px]">
                <span class="text-foreground font-medium">{person.name}</span>
                " "
                {entry.text}
            </p>
            <span class="text-muted-foreground shrink-0 text-xs tabular-nums">{entry.age}</span>
        </li>
    }
}

#[component]
fn ActivityList() -> impl IntoView {
    view! {
        <ul class="flex flex-col gap-3 py-1">
            <For each=|| ACTIVITY.iter() key=|entry| entry.id let:entry>
                {activity_row_of(entry)}
            </For>
        </ul>
    }
}

fn state_view_of(state: LoadState, on_load: Callback<()>) -> AnyView {
    match state {
        LoadState::Failed => view! { <FailedNotice on_retry=on_load /> }.into_any(),
        LoadState::Loading => view! { <ActivitySkeleton /> }.into_any(),
        LoadState::Loaded => view! { <ActivityList /> }.into_any(),
    }
}

/// The card's content for one state, fading in as it takes the slot and
/// out as it leaves it.
#[component]
fn StateSlot(
    state: LoadState,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_load: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {state_view_of(state, on_load)}
        </div>
    }
}

/// The recent activity, which failed to load: the card says so in place
/// and offers a retry, while the other cards stay usable.
#[component]
pub fn ActivityCard(#[prop(optional)] class: &'static str) -> impl IntoView {
    let state = RwSignal::new(LoadState::Failed);
    let is_loaded = Memo::new(move |_| state.get() == LoadState::Loaded);
    // The load finishes after a while, unless the card goes away first.
    Effect::new(move |_| {
        if state.get() != LoadState::Loading {
            return;
        }
        let finish = move || state.set(LoadState::Loaded);
        let timer = start_timeout(finish, LOAD_DURATION_MS);
        on_cleanup(move || timer.clear());
    });
    let load = Callback::new(move |()| state.set(LoadState::Loading));
    let meta = move || meta_of(state.get());
    let reload_button = move || {
        view! {
            <Show when=move || is_loaded.get()>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Reload activity"
                    on_click=move |_| load.run(())
                    class="text-muted-foreground"
                >
                    <RefreshCwIcon />
                </Button>
            </Show>
        }
    };
    let swap = use_swap(state, state_key_of);
    let swap_motion = Signal::stored(fade_presence());
    view! {
        <DashboardCard title="Recent activity" meta=meta action=reload_button class=class>
            <AnimatedSize>
                <div class="relative">
                    <For each=move || swap.rows() key=|row| row.key let:row>
                        <StateSlot
                            state=row.item
                            presence=row.presence
                            motion=swap_motion
                            on_load=load
                        />
                    </For>
                </div>
            </AnimatedSize>
        </DashboardCard>
    }
}
