use self::parts::cover_art::CoverArt;
use self::parts::playlist::{Playlist, Transport, use_playlist};
use self::parts::tracks::{CARD, TRACKS, Track, TrackLabel};
use crate::components::media_clock::format_clock;
use crate::components::audio_player::{AudioPlayer, MediaClock, MediaControls, MediaSeekBar};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use dioxus::prelude::*;
use ndekoui_dioxus::dnd::{
    Activation, CollisionArgs, DndContext, DragEvent, Sensors, SortTransition, Sortable,
    SortableContext, SortingStrategy, array_move, closest_center, sortable_keyboard_coordinates,
    use_sortable,
};
use ndekoui_dioxus::icons::{GripVerticalIcon, XIcon};
use ndekoui_dioxus::{cn, use_id};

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
fn QueueRow(playlist: Playlist, track: Track) -> Element {
    let sortable = use_sortable(track.id.to_string(), Some(TRAVEL));
    let is_current = playlist.is_current(track);
    let remove = move |_| {
        let mut order = playlist.order;
        let kept = order_without(&order.peek(), track);
        order.set(kept);
    };
    rsx! {
        div {
            "data-ndekoui-dnd": sortable.mark(),
            style: sortable_style_of(sortable),
            "data-dragging": mark_of(sortable.is_dragging()),
            "data-current": mark_of(is_current),
            class: ROW,
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                class: GRIP,
                role: "button",
                tabindex: 0,
                "aria-pressed": sortable.aria_pressed(),
                "aria-roledescription": "sortable",
                "aria-describedby": sortable.described_by(),
                "data-ndekoui-dnd-handle": sortable.handle_mark(),
                "aria-label": "Move {track.title}",
                GripVerticalIcon {}
            }
            button {
                r#type: "button",
                class: PICK,
                "aria-current": is_current.then_some("true"),
                onclick: move |_| playlist.pick(track),
                CoverArt { cover: track.cover, class: "size-9" }
                TrackLabel { track, class: "flex-1" }
                span { class: "text-muted-foreground text-xs tabular-nums",
                    {format_clock(track.duration)}
                }
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                disabled: is_current,
                "aria-label": "Remove {track.title} from the queue",
                title: "Remove from the queue",
                onclick: remove,
                XIcon {}
            }
        }
    }
}

#[component]
pub fn AudioPlayer06() -> Element {
    let dnd_id = use_id();
    let playlist = use_playlist(&TRACKS, TRACKS[0]);
    let player = playlist.player;
    let track = playlist.track();
    let mut order = playlist.order;
    let tracks = order();
    let has_only_current = tracks.len() <= 1;
    let is_whole = tracks.len() == TRACKS.len();
    let move_track = move |event: DragEvent| {
        let moved = moved_order_of(&order.peek(), &event);
        if let Some(moved) = moved {
            order.set(moved);
        }
    };
    let clear = move |_| {
        let current = *playlist.current.peek();
        order.set(vec![current]);
    };
    let restore = move |_| order.set(TRACKS.to_vec());
    rsx! {
        div { class: cn(&[CARD, ROOT]),
            AudioPlayer { player, label: "Now playing", class: "rounded-lg",
                MediaControls { class: "flex flex-col gap-1 px-1",
                    MediaSeekBar { player, label: "Seek in {track.title}" }
                    div { class: "flex items-center justify-between",
                        MediaClock { player }
                        Transport { playlist }
                    }
                }
            }
            div { class: "flex h-9 items-center justify-between ps-2",
                h3 { class: "text-sm font-medium", "Queue" }
                div { class: "flex gap-1",
                    if !is_whole {
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "rounded-md",
                            onclick: restore,
                            "Restore queue"
                        }
                    }
                    if !has_only_current {
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "rounded-md",
                            onclick: clear,
                            "Clear queue"
                        }
                    }
                }
            }
            DndContext {
                id: dnd_id,
                sensors: SENSORS,
                collision: move |args: CollisionArgs| closest_center(&args),
                on_drag_end: move_track,
                SortableContext {
                    items: ids_of(&tracks),
                    strategy: SortingStrategy::VerticalList,
                    div { class: "flex flex-col gap-0.5",
                        for track in tracks {
                            QueueRow { key: "{track.id}", playlist, track }
                        }
                    }
                }
            }
            if has_only_current {
                p { class: EMPTY, "Nothing comes after this track" }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
