use super::parts::cover_art::CoverArt;
use super::parts::playlist::{Playlist, Transport, use_playlist};
use super::parts::tracks::{CARD, TRACKS, Track, TrackLabel};
use crate::components::lib::media_clock::format_clock;
use crate::components::ui::audio_player::{AudioPlayer, MediaClock, MediaControls, MediaSeekBar};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::dnd::{
    Activation, CollisionArgs, DndContext, DragEvent, Sensors, SortTransition, Sortable,
    SortableContext, SortingStrategy, array_move, closest_center, sortable_keyboard_coordinates,
    use_sortable,
};
use ndekoui_leptos::icons::{GripVerticalIcon, XIcon};
use ndekoui_leptos::{cn, use_id};

const ROOT: &str = "w-full max-w-md p-3";

const TRAVEL: SortTransition = SortTransition {
    duration_ms: 200,
    easing: "cubic-bezier(0.23, 1, 0.32, 1)",
};

const SENSORS: Sensors = Sensors {
    mouse: Activation::Immediate,
    touch: Activation::Immediate,
    keyboard: Some(sortable_keyboard_coordinates),
};

const ROW: &str = "bg-card data-current:bg-primary/10 flex items-center gap-2 rounded-lg py-1.5 pe-1 data-dragging:shadow-[0_4px_12px_rgb(0_0_0/0.12)]";

const GRIP: &str = "text-muted-foreground hover:text-foreground cursor-grab touch-none in-data-dragging:cursor-grabbing";

const PICK: &str = "focus-visible:ring-ring/25 flex min-w-0 flex-1 items-center gap-2.5 rounded-md outline-none focus-visible:ring-[3px]";

const EMPTY: &str =
    "text-muted-foreground flex flex-col items-center gap-2 py-6 text-center text-[13px]";

fn ids_of(order: &[Track]) -> Vec<String> {
    order.iter().map(|track| track.id.to_string()).collect()
}

fn index_of(order: &[Track], id: &str) -> Option<usize> {
    order.iter().position(|track| track.id == id)
}

fn moved_order_of(order: &[Track], event: &DragEvent) -> Option<Vec<Track>> {
    let over = event.over.as_ref()?;
    let from = index_of(order, &event.active)?;
    let to = index_of(order, &over.id)?;
    if from == to {
        return None;
    }
    Some(array_move(order, from, to))
}

fn order_without(order: &[Track], removed: Track) -> Vec<Track> {
    let kept = order.iter().filter(|track| track.id != removed.id);
    kept.copied().collect()
}

fn mark_of(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn layer_of(is_dragging: bool) -> u8 {
    u8::from(is_dragging)
}

fn sortable_style_of(sortable: Sortable) -> String {
    let transform = sortable.transform().unwrap_or("none".into());
    let transition = sortable.transition().unwrap_or("none".into());
    let layer = layer_of(sortable.is_dragging());
    format!("position:relative;transform:{transform};transition:{transition};z-index:{layer}")
}

#[component]
fn QueueRow(playlist: Playlist, track: Track) -> impl IntoView {
    let sortable = use_sortable(track.id.to_string(), Some(TRAVEL));
    let is_current = Signal::derive(move || playlist.is_current(track));
    let remove = move |_: ev::MouseEvent| {
        playlist
            .order
            .update(|order| *order = order_without(order, track));
    };
    let title = track.title;
    view! {
        <div
            data-ndekoui-dnd=move || sortable.mark()
            style=move || sortable_style_of(sortable)
            data-dragging=move || mark_of(sortable.is_dragging())
            data-current=move || mark_of(is_current.get())
            class=ROW
        >
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class=GRIP
                role="button"
                tabindex=0
                attr:aria-pressed=move || sortable.aria_pressed()
                attr:aria-roledescription="sortable"
                attr:aria-describedby=sortable.described_by()
                attr:data-ndekoui-dnd-handle=move || sortable.handle_mark()
                attr:aria-label=format!("Move {title}")
            >
                <GripVerticalIcon />
            </Button>
            <button
                type="button"
                class=PICK
                aria-current=move || is_current.get().then_some("true")
                on:click=move |_| playlist.pick(track)
            >
                <CoverArt cover=track.cover class="size-9" />
                <TrackLabel track=track class="flex-1" />
                <span class="text-muted-foreground text-xs tabular-nums">
                    {format_clock(track.duration)}
                </span>
            </button>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                disabled=is_current
                on_click=remove
                attr:aria-label=format!("Remove {title} from the queue")
                attr:title="Remove from the queue"
            >
                <XIcon />
            </Button>
        </div>
    }
}

#[component]
pub fn AudioPlayer06() -> impl IntoView {
    let dnd_id = use_id();
    let playlist = use_playlist(&TRACKS, TRACKS[0]);
    let player = playlist.player;
    let order = playlist.order;
    let ids = Signal::derive(move || order.with(|order| ids_of(order)));
    let count = Memo::new(move |_| order.with(Vec::len));
    let has_only_current = move || count.get() <= 1;
    let is_whole = move || count.get() == TRACKS.len();
    let seek_label = Signal::derive(move || format!("Seek in {}", playlist.track().title));
    let collision = Callback::new(|args: CollisionArgs| closest_center(&args));
    let move_track = move |event: DragEvent| {
        let moved = order.with_untracked(|order| moved_order_of(order, &event));
        if let Some(moved) = moved {
            order.set(moved);
        }
    };
    let clear = move |_: ev::MouseEvent| {
        let current = playlist.current.get_untracked();
        order.set(vec![current]);
    };
    let restore = move |_: ev::MouseEvent| order.set(TRACKS.to_vec());
    view! {
        <div class=cn(&[CARD, ROOT])>
            <AudioPlayer player=player label="Now playing" class="rounded-lg">
                <MediaControls class="flex flex-col gap-1 px-1">
                    <MediaSeekBar player=player label=seek_label />
                    <div class="flex items-center justify-between">
                        <MediaClock player=player />
                        <Transport playlist=playlist />
                    </div>
                </MediaControls>
            </AudioPlayer>
            <div class="flex h-9 items-center justify-between ps-2">
                <h3 class="text-sm font-medium">"Queue"</h3>
                <div class="flex gap-1">
                    <Show when=move || !is_whole()>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            class="rounded-md"
                            on_click=restore
                        >
                            "Restore queue"
                        </Button>
                    </Show>
                    <Show when=move || !has_only_current()>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            class="rounded-md"
                            on_click=clear
                        >
                            "Clear queue"
                        </Button>
                    </Show>
                </div>
            </div>
            <DndContext
                id=dnd_id
                sensors=SENSORS
                collision=collision
                on_drag_end=move_track
            >
                <SortableContext items=ids strategy=SortingStrategy::VerticalList>
                    <div class="flex flex-col gap-0.5">
                        <For each=move || order.get() key=|track| track.id let:track>
                            <QueueRow playlist=playlist track=track />
                        </For>
                    </div>
                </SortableContext>
            </DndContext>
            <Show when=has_only_current>
                <p class=EMPTY>"Nothing comes after this track"</p>
            </Show>
        </div>
    }
}
