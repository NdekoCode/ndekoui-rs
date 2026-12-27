use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{DiscIcon, HeartIcon, MusicIcon, PlusIcon, Volume2Icon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::mesh_tile::MeshTile;

use super::dom::{focus_later, hold_typing};
use super::model::{Page, Playlist};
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
    #[prop(into)] label: Signal<String>,
    #[prop(into)] meta: Signal<String>,
    #[prop(into, optional)] is_sounding: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let is_current = Memo::new(move |_| {
        store.with(|player| {
            let is_searching = player.is_searching();
            player.page == page && !is_searching
        })
    });
    let press = move |_| {
        act(store, |player| player.go(page));
        focus_later(LIBRARY_OPENER);
    };
    view! {
        <li>
            <button
                type="button"
                aria-current=move || current_of(is_current.get())
                class=move || cn(&[ROW, row_tone_of(is_current.get())])
                on:click=press
            >
                {children()}
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate">{move || label.get()}</span>
                    <span class="text-muted-foreground truncate text-xs font-normal">
                        {move || meta.get()}
                    </span>
                </span>
                <Show when=move || is_sounding.get()>
                    <Volume2Icon class="text-primary-ink size-3.5 shrink-0" />
                </Show>
            </button>
        </li>
    }
}

#[component]
fn NewPlaylist(store: Store, is_open: RwSignal<bool>) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let problem = RwSignal::new(None::<&'static str>);
    let close = move || {
        is_open.set(false);
        name.set(String::new());
        problem.set(None);
        focus_later(NAMING_OPENER);
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let typed = name.get_untracked();
        let found = store.with_untracked(|player| player.name_problem(&typed));
        if found.is_some() {
            problem.set(found);
            return;
        }
        act(store, |player| player.create_playlist(&typed));
        close();
        focus_later(LIBRARY_OPENER);
    };
    let press = move |event: ev::KeyboardEvent| {
        hold_typing(&event);
        if event.key() == "Escape" {
            event.stop_propagation();
            close();
        }
    };
    let change = move |text: String| {
        name.set(text);
        problem.set(None);
    };
    let alert = move || {
        let text = problem.get()?;
        Some(view! {
            <p role="alert" class="text-destructive-ink text-xs">
                {text}
            </p>
        })
    };
    view! {
        <form
            on:submit=submit
            class="bg-foreground/[0.04] flex flex-col gap-2 rounded-lg p-2 transition-opacity duration-200 starting:opacity-0"
        >
            <Input
                attr:data-new-playlist="true"
                attr:aria-label="Playlist name"
                attr:aria-invalid=move || problem.get().is_some().to_string()
                attr:placeholder="Playlist name"
                value=name
                on_value_change=change
                on:keydown=press
            />
            {alert}
            <div class="flex justify-end gap-1.5">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_: ev::MouseEvent| close()
                >
                    "Cancel"
                </Button>
                <Button r#type="submit" size=ButtonSize::Sm>
                    "Create playlist"
                </Button>
            </div>
        </form>
    }
}

fn is_sounding_in(store: Store, id: u32) -> bool {
    store.with(|player| {
        let Some(track) = player.playing() else {
            return false;
        };
        let playlist = player.playlist(id);
        let is_here = playlist.is_some_and(|playlist| playlist.tracks.contains(&track.id));
        player.is_playing && is_here
    })
}

fn playlist_row(store: Store, playlist: Playlist) -> impl IntoView {
    let id = playlist.id;
    let name = playlist.name.clone();
    let is_sounding = Memo::new(move |_| is_sounding_in(store, id));
    let meta = Signal::derive(move || {
        let count = store.with(|player| player.playlist_tracks(id).len());
        count_of(count, "song", None)
    });
    view! {
        <NavRow
            store=store
            page=Page::Playlist(id)
            label=name.clone()
            meta=meta
            is_sounding=is_sounding
        >
            <MeshTile seed=name class="size-8 rounded-md" />
        </NavRow>
    }
}

#[component]
pub fn NavRail(store: Store) -> impl IntoView {
    let is_naming = RwSignal::new(false);
    let liked = Signal::derive(move || {
        let count = store.with(|player| player.liked.len());
        count_of(count, "song", None)
    });
    let has_none = move || store.with(|player| player.playlists.is_empty());
    let start_naming = move |_: ev::MouseEvent| {
        is_naming.set(true);
        focus_later("[data-new-playlist]");
    };
    view! {
        <div class="flex min-h-0 w-full flex-1 flex-col gap-4">
            <div class="flex h-9 shrink-0 items-center gap-2 px-2">
                <DiscIcon class="text-primary-ink size-5" />
                <span class="text-sm font-semibold">"Hushwave"</span>
            </div>
            <ul class="flex flex-col gap-px">
                <NavRow store=store page=Page::Library label="Albums" meta="Your collection">
                    <span class=TILE>
                        <MusicIcon class="size-4" />
                    </span>
                </NavRow>
                <NavRow store=store page=Page::Liked label="Liked songs" meta=liked>
                    <span class=TILE>
                        <HeartIcon class="size-4" />
                    </span>
                </NavRow>
            </ul>
            <nav aria-label="Playlists" class="flex min-h-0 flex-1 flex-col gap-1">
                <div class="flex h-7 shrink-0 items-center justify-between ps-2">
                    <h2 class="text-muted-foreground text-xs font-medium">"Playlists"</h2>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label="New playlist"
                        attr:aria-expanded=move || is_naming.get().to_string()
                        on_click=start_naming
                    >
                        <PlusIcon />
                    </Button>
                </div>
                <Show when=move || is_naming.get()>
                    <NewPlaylist store=store is_open=is_naming />
                </Show>
                <ul class="-mx-1 flex min-h-0 flex-1 flex-col gap-px overflow-y-auto px-1 pb-1">
                    <For
                        each=move || store.with(|player| player.playlists.clone())
                        key=|playlist| playlist.id
                        children=move |playlist| playlist_row(store, playlist)
                    />
                </ul>
                <Show when=has_none>
                    <p class="text-muted-foreground px-2 text-xs">
                        "No playlists yet. Create the first one."
                    </p>
                </Show>
            </nav>
        </div>
    }
}
