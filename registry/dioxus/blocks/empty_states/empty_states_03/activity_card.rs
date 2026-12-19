use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{RefreshCwIcon, RotateCcwIcon};
use ndekoui_dioxus::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};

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
fn FailedNotice(on_retry: EventHandler<()>) -> Element {
    rsx! {
        div { class: "flex items-start gap-3 py-1",
            StatusOrb {
                tone: StatusOrbTone::Error,
                size: StatusOrbSize::Sm,
                class: "mt-px",
            }
            div { class: "min-w-0 flex-1",
                p { class: "text-[13px] font-medium", "Couldn’t load recent activity" }
                p { class: "text-muted-foreground mt-0.5 text-[13px] text-pretty",
                    "The activity service took too long to answer, the other cards are up to date"
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_retry.call(()),
                    class: "mt-3",
                    RotateCcwIcon {}
                    "Retry"
                }
            }
        }
    }
}

#[component]
fn ActivitySkeleton() -> Element {
    rsx! {
        div { aria_busy: "true", class: "flex flex-col gap-3 py-1",
            span { class: "sr-only", "Loading recent activity" }
            for row in SKELETON_ROWS {
                div { key: "{row}", class: "flex items-center gap-2.5",
                    Skeleton { class: "size-6 rounded-full" }
                    Skeleton { class: "h-2.5 w-2/5" }
                    Skeleton { class: "ms-auto h-2.5 w-8" }
                }
            }
        }
    }
}

#[component]
fn ActivityRow(entry: &'static ActivityEntry) -> Element {
    let person = person_of(entry.person_id);
    rsx! {
        li { class: "flex items-center gap-2.5",
            PersonAvatar { person }
            p { class: "text-muted-foreground min-w-0 flex-1 truncate text-[13px]",
                span { class: "text-foreground font-medium", "{person.name}" }
                " "
                "{entry.text}"
            }
            span { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "{entry.age}" }
        }
    }
}

#[component]
fn ActivityList() -> Element {
    rsx! {
        ul { class: "flex flex-col gap-3 py-1",
            for entry in ACTIVITY.iter() {
                ActivityRow { key: "{entry.id}", entry }
            }
        }
    }
}

fn state_view_of(state: LoadState, on_load: EventHandler<()>) -> Element {
    match state {
        LoadState::Failed => rsx! {
            FailedNotice { on_retry: on_load }
        },
        LoadState::Loading => rsx! {
            ActivitySkeleton {}
        },
        LoadState::Loaded => rsx! {
            ActivityList {}
        },
    }
}

/// The card's content for one state, fading in as it takes the slot and
/// out as it leaves it.
#[component]
fn StateSlot(
    state: LoadState,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_load: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {state_view_of(state, on_load)}
        }
    }
}

/// The recent activity, which failed to load: the card says so in place
/// and offers a retry, while the other cards stay usable.
#[component]
pub fn ActivityCard(#[props(default)] class: &'static str) -> Element {
    let mut state = use_signal(|| LoadState::Failed);
    let current = state();
    let is_loaded = current == LoadState::Loaded;
    // The load finishes after a while, unless the card goes away first.
    use_cleanup_effect(move || {
        if state() != LoadState::Loading {
            return;
        }
        let finish = move || state.set(LoadState::Loaded);
        let timer = start_timeout(finish, LOAD_DURATION_MS);
        on_cleanup(move || timer.clear());
    });
    let mut load = move |()| state.set(LoadState::Loading);
    let meta = meta_of(current);
    let swap = use_swap(&current, state_key_of);
    let swap_rows = swap.rows();
    let swap_motion = fade_presence();
    rsx! {
        DashboardCard {
            title: "Recent activity",
            meta: rsx! { "{meta}" },
            action: rsx! {
                if is_loaded {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: "Reload activity",
                        onclick: move |_| load(()),
                        class: "text-muted-foreground",
                        RefreshCwIcon {}
                    }
                }
            },
            class,
            AnimatedSize {
                div { class: "relative",
                    for row in swap_rows {
                        StateSlot {
                            key: "{row.key}",
                            state: row.item,
                            presence: row.presence,
                            motion: swap_motion,
                            on_load: load,
                        }
                    }
                }
            }
        }
    }
}
