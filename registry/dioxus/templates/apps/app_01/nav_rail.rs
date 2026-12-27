use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{DiscIcon, HeartIcon, MusicIcon, PlusIcon, Volume2Icon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::mesh_tile::MeshTile;

use super::dom::{focus_later, hold_typing};
use super::model::Page;
use super::store::{Store, act};

const ROW: &str = "flex w-full min-w-0 cursor-pointer items-center gap-2.5 rounded-md px-2 py-1.5 text-start text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] focus-visible:ring-ring/25";

const TILE: &str =
    "keycap-3d text-muted-foreground grid size-8 shrink-0 place-items-center rounded-md";

const LIBRARY_OPENER: &str = "[data-sheet-open=\"library\"]";

const NAMING_OPENER: &str = "[aria-label=\"New playlist\"]:not([inert] *)";

fn row_tone_of(is_current: bool) -> &'static str {
    if is_current {
        return "bg-foreground/[0.07] font-medium";
    }
    "hover:bg-foreground/[0.04]"
}

fn current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("page")
}

#[component]
fn NavRow(
    store: Store,
    page: Page,
    #[props(into)] label: String,
    #[props(into)] meta: String,
    #[props(default)] is_sounding: bool,
    children: Element,
) -> Element {
    let is_searching = store.read().is_searching();
    let is_current = store.read().page == page && !is_searching;
    let press = move |_| {
        act(store, |player| player.go(page));
        focus_later(LIBRARY_OPENER);
    };
    rsx! {
        li {
            button {
                r#type: "button",
                "aria-current": current_of(is_current),
                class: cn(&[ROW, row_tone_of(is_current)]),
                onclick: press,
                {children}
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "truncate", "{label}" }
                    span { class: "text-muted-foreground truncate text-xs font-normal", "{meta}" }
                }
                if is_sounding {
                    Volume2Icon { class: "text-primary-ink size-3.5 shrink-0" }
                }
            }
        }
    }
}

#[component]
fn NewPlaylist(store: Store, mut is_open: Signal<bool>) -> Element {
    let mut name = use_signal(String::new);
    let mut problem = use_signal(|| None::<&'static str>);
    let mut close = move || {
        is_open.set(false);
        name.set(String::new());
        problem.set(None);
        focus_later(NAMING_OPENER);
    };
    let submit = move |event: FormEvent| {
        event.prevent_default();
        let found = store.peek().name_problem(&name.peek());
        if found.is_some() {
            problem.set(found);
            return;
        }
        act(store, |player| player.create_playlist(&name.peek()));
        close();
        focus_later(LIBRARY_OPENER);
    };
    let press = move |event: KeyboardEvent| {
        hold_typing(&event);
        if event.key() == Key::Escape {
            event.stop_propagation();
            close();
        }
    };
    rsx! {
        form {
            onsubmit: submit,
            class: "bg-foreground/[0.04] flex flex-col gap-2 rounded-lg p-2 transition-opacity duration-200 starting:opacity-0",
            Input {
                "data-new-playlist": "true",
                aria_label: "Playlist name",
                aria_invalid: "{problem().is_some()}",
                placeholder: "Playlist name",
                value: name(),
                on_value_change: move |text: String| {
                    name.set(text);
                    problem.set(None);
                },
                onkeydown: press,
            }
            if let Some(text) = problem() {
                p { role: "alert", class: "text-destructive-ink text-xs", "{text}" }
            }
            div { class: "flex justify-end gap-1.5",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| close(),
                    "Cancel"
                }
                Button { r#type: "submit", size: ButtonSize::Sm, "Create playlist" }
            }
        }
    }
}

#[component]
pub fn NavRail(store: Store) -> Element {
    let mut is_naming = use_signal(|| false);
    let player = store.read();
    let playing = player.playing().map(|track| track.id);
    let is_playing = player.is_playing;
    let liked = count_of(player.liked.len(), "song", None);
    rsx! {
        div { class: "flex min-h-0 w-full flex-1 flex-col gap-4",
            div { class: "flex h-9 shrink-0 items-center gap-2 px-2",
                DiscIcon { class: "text-primary-ink size-5" }
                span { class: "text-sm font-semibold", "Hushwave" }
            }
            ul { class: "flex flex-col gap-px",
                NavRow { store, page: Page::Library, label: "Albums", meta: "Your collection",
                    span { class: TILE,
                        MusicIcon { class: "size-4" }
                    }
                }
                NavRow { store, page: Page::Liked, label: "Liked songs", meta: liked,
                    span { class: TILE,
                        HeartIcon { class: "size-4" }
                    }
                }
            }
            nav { aria_label: "Playlists", class: "flex min-h-0 flex-1 flex-col gap-1",
                div { class: "flex h-7 shrink-0 items-center justify-between ps-2",
                    h2 { class: "text-muted-foreground text-xs font-medium", "Playlists" }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: "New playlist",
                        aria_expanded: "{is_naming}",
                        onclick: move |_| {
                            is_naming.set(true);
                            focus_later("[data-new-playlist]");
                        },
                        PlusIcon {}
                    }
                }
                if is_naming() {
                    NewPlaylist { store, is_open: is_naming }
                }
                ul { class: "-mx-1 flex min-h-0 flex-1 flex-col gap-px overflow-y-auto px-1 pb-1",
                    for playlist in player.playlists.iter() {
                        NavRow {
                            key: "{playlist.id}",
                            store,
                            page: Page::Playlist(playlist.id),
                            label: playlist.name.clone(),
                            meta: count_of(playlist.tracks.len(), "song", None),
                            is_sounding: is_playing && playing.is_some_and(|id| playlist.tracks.contains(&id)),
                            MeshTile { seed: playlist.name.clone(), class: "size-8 rounded-md" }
                        }
                    }
                }
                if player.playlists.is_empty() {
                    p { class: "text-muted-foreground px-2 text-xs", "No playlists yet. Create the first one." }
                }
            }
        }
    }
}
