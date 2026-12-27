use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    DiscIcon, EllipsisIcon, ListIcon, PlayIcon, PlaylistIcon, PlusIcon, TrashIcon,
};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuSub,
    DropdownMenuSubContent, DropdownMenuSubTrigger, DropdownMenuTrigger,
};
use crate::components::ui::level_bars::LevelBars;

use super::data::{Track, album_of};
use super::model::{Page, clock_of};
use super::parts::LikeButton;
use super::store::{Store, act};

const ROW: &str = "group/row relative flex items-center gap-1 rounded-lg pe-1 transition-colors duration-150 hover:bg-foreground/[0.04] focus-within:bg-foreground/[0.04] data-current:bg-primary/[0.07]";

const PLAY: &str = "flex min-w-0 flex-1 cursor-pointer items-center gap-3 rounded-lg px-2 py-1.5 text-start outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25";

fn title_tone_of(is_current: bool) -> &'static str {
    if is_current {
        return "text-primary-ink";
    }
    "text-foreground"
}

fn add_to(store: Store, id: u32, name: &str, track: &'static Track) {
    let mut is_added = false;
    act(store, |player| {
        is_added = player.add_to_playlist(id, track.id);
    });
    if is_added {
        toast::success(format!("Added to {name}"), ToastOptions::new());
        return;
    }
    toast::message(format!("Already in {name}"), ToastOptions::new());
}

fn playlist_choice(
    store: Store,
    id: u32,
    name: String,
    track: &'static Track,
) -> impl IntoView + use<> {
    let label = name.clone();
    view! {
        <DropdownMenuItem on_click=move |_: ev::MouseEvent| add_to(store, id, &name, track)>
            {label}
        </DropdownMenuItem>
    }
}

#[component]
fn TrackMenu(store: Store, track: &'static Track, playlist: Option<u32>) -> impl IntoView {
    let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&trigger, "text-muted-foreground rounded-full"]);
    let trigger_label = format!("More for {}", track.title);
    let choices = Memo::new(move |_| {
        store.with(|player| {
            let choices = player.playlists.iter();
            let choices = choices.map(|playlist| (playlist.id, playlist.name.clone()));
            choices.collect::<Vec<_>>()
        })
    });
    let choice_items = move || {
        let choices = choices.get().into_iter();
        let choices = choices.map(move |(id, name)| playlist_choice(store, id, name, track));
        choices.collect_view()
    };
    let has_choices = move || choices.with(|choices| !choices.is_empty());
    let play_next = Callback::new(move |_: ev::MouseEvent| {
        act(store, |player| player.queue_next(track.id));
        toast::message(format!("{} plays next", track.title), ToastOptions::new());
    });
    let play_last = Callback::new(move |_: ev::MouseEvent| {
        act(store, |player| player.queue_last(track.id));
        toast::message(
            format!("{} added to the queue", track.title),
            ToastOptions::new(),
        );
    });
    let go_to_album = Callback::new(move |_: ev::MouseEvent| {
        act(store, |player| player.go(Page::Album(track.album)));
    });
    let remove_item = move || {
        let id = playlist?;
        let remove = move |_: ev::MouseEvent| {
            act(store, |player| player.remove_from_playlist(id, track.id));
        };
        Some(view! {
            <DropdownMenuItem on_click=remove>
                <TrashIcon />
                "Remove from playlist"
            </DropdownMenuItem>
        })
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class attr:aria-label=trigger_label>
                <EllipsisIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="w-52">
                <DropdownMenuItem on_click=play_next>
                    <ListIcon />
                    "Play next"
                </DropdownMenuItem>
                <DropdownMenuItem on_click=play_last>
                    <PlaylistIcon />
                    "Add to queue"
                </DropdownMenuItem>
                <Show when=has_choices>
                    <DropdownMenuSub>
                        <DropdownMenuSubTrigger>
                            <PlusIcon />
                            "Add to playlist"
                        </DropdownMenuSubTrigger>
                        <DropdownMenuSubContent>{choice_items}</DropdownMenuSubContent>
                    </DropdownMenuSub>
                </Show>
                <DropdownMenuSeparator />
                <DropdownMenuItem on_click=go_to_album>
                    <DiscIcon />
                    "Go to album"
                </DropdownMenuItem>
                {remove_item}
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
fn TrackMark(
    #[prop(into)] number: Signal<usize>,
    #[prop(into)] is_current: Signal<bool>,
    #[prop(into)] is_playing: Signal<bool>,
) -> impl IntoView {
    let resting = move || {
        view! {
            <span class="transition-opacity duration-150 group-hover/row:opacity-0 group-focus-within/row:opacity-0">
                {move || number.get()}
            </span>
            <PlayIcon class="text-foreground size-3.5 opacity-0 transition-opacity duration-150 group-hover/row:opacity-100 group-focus-within/row:opacity-100" />
        }
    };
    view! {
        <span class="text-muted-foreground grid w-6 shrink-0 place-items-center text-xs tabular-nums [&>*]:col-start-1 [&>*]:row-start-1">
            <Show when=move || is_current.get() fallback=resting>
                <LevelBars is_active=is_playing count=3 class="h-3 gap-0.5" />
            </Show>
        </span>
    }
}

#[component]
pub fn TrackList(
    store: Store,
    #[prop(into)] tracks: Signal<Vec<&'static Track>>,
    #[prop(default = None)] playlist: Option<u32>,
    #[prop(optional)] shows_album: bool,
) -> impl IntoView {
    let is_playing = Memo::new(move |_| store.with(|player| player.is_playing));
    let index_of = move |id: u32| {
        let found = tracks.with(|tracks| tracks.iter().position(|track| track.id == id));
        found.unwrap_or(0)
    };
    let press = move |track: u32| {
        let ids: Vec<u32> =
            tracks.with_untracked(|tracks| tracks.iter().map(|track| track.id).collect());
        let index = untrack(|| index_of(track));
        act(store, |player| {
            if player.is_current_track(track) {
                player.toggle();
                return;
            }
            player.play_from(&ids, index);
        });
    };
    let row = move |track: &'static Track| {
        let is_current = Memo::new(move |_| store.with(|player| player.is_current_track(track.id)));
        let number = Signal::derive(move || index_of(track.id) + 1);
        let album = album_of(track.album);
        view! {
            <li class=ROW data-current=move || is_current.get().then_some("true")>
                <button type="button" class=PLAY on:click=move |_| press(track.id)>
                    <TrackMark number=number is_current=is_current is_playing=is_playing />
                    <span class="flex min-w-0 flex-1 flex-col">
                        <span class=move || {
                            cn(&[
                                "truncate text-[13px] font-medium",
                                title_tone_of(is_current.get()),
                            ])
                        }>{track.title}</span>
                        <span class="text-muted-foreground truncate text-xs">{album.artist}</span>
                    </span>
                    {shows_album
                        .then(|| {
                            view! {
                                <span class="text-muted-foreground hidden w-40 truncate text-xs @3xl/page:block">
                                    {album.title}
                                </span>
                            }
                        })}
                </button>
                <LikeButton store=store track=track />
                <span class="text-muted-foreground w-10 text-end text-xs tabular-nums">
                    {clock_of(f64::from(track.seconds))}
                </span>
                <TrackMenu store=store track=track playlist=playlist />
            </li>
        }
    };
    view! {
        <ol class="flex flex-col gap-px">
            <For each=move || tracks.get() key=|track| track.id children=row />
        </ol>
    }
}
