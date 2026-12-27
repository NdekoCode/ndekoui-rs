use leptos::ev;
use leptos::html::Ol;
use leptos::prelude::*;
use leptos::web_sys::{ScrollBehavior, ScrollToOptions};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CaptionsIcon, ChevronDownIcon, ChevronUpIcon, PlaylistIcon, XIcon};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::segments::{Segment, Segments};

use super::data::{Track, album_of, track_of};
use super::model::{Panel, QueueEntry};
use super::parts::EmptyNote;
use super::store::{Store, act};

const LINE: &str = "w-full cursor-pointer rounded-md px-2 py-1 text-start text-base leading-snug font-medium text-balance outline-none transition-[color,opacity] duration-200 focus-visible:ring-[3px] focus-visible:ring-ring/25";

const CURRENT_LINE: &str = "[data-lyric=\"current\"]";

fn follow_line(list: NodeRef<Ol>, behavior: ScrollBehavior) {
    let Some(list) = list.get_untracked() else {
        return;
    };
    let found = list.query_selector(CURRENT_LINE).ok().flatten();
    let Some(line) = found else {
        return;
    };
    let text = line.get_bounding_client_rect();
    let frame = list.get_bounding_client_rect();
    let middle = text.top() + text.height() / 2.0;
    let center = frame.top() + frame.height() / 2.0;
    let options = ScrollToOptions::new();
    options.set_top(middle - center);
    options.set_behavior(behavior);
    list.scroll_by_with_scroll_to_options(&options);
}

fn line_tone_of(index: usize, current: Option<usize>) -> &'static str {
    let Some(current) = current else {
        return "text-muted-foreground";
    };
    if index == current {
        return "text-foreground";
    }
    "text-muted-foreground hover:text-foreground"
}

fn panel_value_of(panel: Panel) -> &'static str {
    match panel {
        Panel::Queue => "queue",
        Panel::Lyrics => "lyrics",
    }
}

fn panel_from(value: &str) -> Panel {
    if value == "lyrics" {
        return Panel::Lyrics;
    }
    Panel::Queue
}

#[component]
fn QueueRow(
    store: Store,
    entry: QueueEntry,
    #[prop(into)] is_first: Signal<bool>,
    #[prop(into)] is_last: Signal<bool>,
) -> impl IntoView {
    let track = track_of(entry.track);
    let album = album_of(track.album);
    let key = entry.key;
    view! {
        <li class="group/entry hover:bg-foreground/[0.04] focus-within:bg-foreground/[0.04] flex items-center rounded-lg pe-1 transition-[background-color,opacity] duration-150 starting:opacity-0">
            <button
                type="button"
                aria-label=format!("Play {}", track.title)
                class="focus-visible:ring-ring/25 flex min-w-0 flex-1 cursor-pointer items-center gap-2.5 rounded-lg p-1.5 text-start outline-none focus-visible:ring-[3px]"
                on:click=move |_| act(store, |player| player.play_entry(key))
            >
                <MeshTile seed=album.title class="size-8 rounded-md" />
                <span class="flex min-w-0 flex-col">
                    <span class="truncate text-[13px] font-medium">{track.title}</span>
                    <span class="text-muted-foreground truncate text-xs">{album.artist}</span>
                </span>
            </button>
            <div class="flex opacity-0 transition-opacity duration-150 group-focus-within/entry:opacity-100 group-hover/entry:opacity-100 pointer-coarse:opacity-100">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    class="text-muted-foreground size-6 rounded-full"
                    disabled=is_first
                    attr:aria-label=format!("Move {} up", track.title)
                    on_click=move |_: ev::MouseEvent| {
                        act(store, |player| player.move_entry(key, true));
                    }
                >
                    <ChevronUpIcon class="size-3.5" />
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    class="text-muted-foreground size-6 rounded-full"
                    disabled=is_last
                    attr:aria-label=format!("Move {} down", track.title)
                    on_click=move |_: ev::MouseEvent| {
                        act(store, |player| player.move_entry(key, false));
                    }
                >
                    <ChevronDownIcon class="size-3.5" />
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    class="text-muted-foreground size-6 rounded-full"
                    attr:aria-label=format!("Remove {} from the queue", track.title)
                    on_click=move |_: ev::MouseEvent| {
                        act(store, |player| player.remove_entry(key));
                    }
                >
                    <XIcon class="size-3.5" />
                </Button>
            </div>
        </li>
    }
}

fn no_queue() -> AnyView {
    view! {
        <EmptyNote
            title="Nothing is queued"
            line="Choose Add to queue in the menu of a song."
            icon=|| view! { <PlaylistIcon class="size-4" /> }
        />
    }
    .into_any()
}

#[component]
fn Queue(store: Store) -> impl IntoView {
    let upcoming = Memo::new(move |_| store.with(|player| player.upcoming()));
    let count = move || upcoming.with(Vec::len);
    let has_songs = move || count() > 0;
    let row = move |entry: QueueEntry| {
        let is_first = Signal::derive(move || {
            let first = upcoming.with(|entries| entries.first().copied());
            first == Some(entry)
        });
        let is_last = Signal::derive(move || {
            let last = upcoming.with(|entries| entries.last().copied());
            last == Some(entry)
        });
        view! { <QueueRow store=store entry=entry is_first=is_first is_last=is_last /> }
    };
    view! {
        <div class="flex h-7 shrink-0 items-center justify-between ps-1.5">
            <h2 class="text-muted-foreground text-xs font-medium tabular-nums">
                "Next up, " {move || count_of(count(), "song", None)}
            </h2>
            <Show when=has_songs>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    class="text-muted-foreground"
                    on_click=move |_: ev::MouseEvent| act(store, |player| player.clear_upcoming())
                >
                    "Clear queue"
                </Button>
            </Show>
        </div>
        <Show when=has_songs fallback=no_queue>
            <ol class="flex min-h-0 flex-1 flex-col gap-px overflow-y-auto pb-2">
                <For each=move || upcoming.get() key=|entry| entry.key children=row />
            </ol>
        </Show>
    }
}

fn mark_of(index: usize, current: Option<usize>) -> Option<&'static str> {
    let is_current = Some(index) == current;
    is_current.then_some("current")
}

fn no_lyrics() -> AnyView {
    view! {
        <EmptyNote
            title="No lyrics for this song"
            line="Breakwater and Windfall have theirs."
            icon=|| view! { <CaptionsIcon class="size-4" /> }
        />
    }
    .into_any()
}

#[component]
fn Lyrics(store: Store, track: &'static Track) -> impl IntoView {
    if track.lyrics.is_empty() {
        return no_lyrics();
    }
    let current = Memo::new(move |_| store.with(|player| player.lyric_index()));
    let should_reduce_motion = use_prefers_reduced_motion();
    let list = NodeRef::<Ol>::new();
    Effect::new(move |_| {
        let has_line = current.get().is_some();
        if !has_line {
            return;
        }
        let mut behavior = ScrollBehavior::Smooth;
        if should_reduce_motion.get_untracked() {
            behavior = ScrollBehavior::Auto;
        }
        request_animation_frame(move || follow_line(list, behavior));
    });
    let lines = track.lyrics.iter().enumerate();
    let lines = lines.map(|(index, line)| {
        view! {
            <li>
                <button
                    type="button"
                    data-lyric=move || mark_of(index, current.get())
                    class=move || cn(&[LINE, line_tone_of(index, current.get())])
                    on:click=move |_| act(store, |player| player.seek(f64::from(line.at)))
                >
                    {line.text}
                </button>
            </li>
        }
    });
    let lines = lines.collect_view();
    view! {
        <ol node_ref=list class="flex min-h-0 flex-1 flex-col gap-1 overflow-y-auto py-10">
            {lines}
        </ol>
    }
    .into_any()
}

#[component]
pub fn SidePanel(store: Store, #[prop(into)] panel: Signal<Panel>) -> impl IntoView {
    let playing = Memo::new(move |_| store.with(|player| player.playing()));
    let segments = vec![
        Segment::new("queue", "Queue"),
        Segment::new("lyrics", "Lyrics"),
    ];
    let value = Signal::derive(move || panel_value_of(panel.get()).to_string());
    let shows_queue = Memo::new(move |_| panel.get() == Panel::Queue);
    let change = move |value: String| {
        let next = panel_from(&value);
        act(store, |player| player.panel = Some(next));
    };
    let lyrics = move || {
        let track = playing.get()?;
        Some(view! { <Lyrics store=store track=track /> })
    };
    view! {
        <div class="flex min-h-0 flex-1 flex-col gap-3">
            <Segments
                label="Panel"
                value=value
                segments=segments
                on_value_change=change
                class="shrink-0"
            />
            <Show when=move || shows_queue.get() fallback=move || lyrics>
                <Queue store=store />
            </Show>
        </div>
    }
}
