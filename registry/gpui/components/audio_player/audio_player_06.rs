use ndekoui_gpui::dnd::{
    Activation, CollisionArgs, DndContext, DragEvent, Sensors, SortTransition, SortableContext,
    SortingStrategy, array_move, closest_center, sortable_keyboard_coordinates, use_sortable,
};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{GripVerticalIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::media_clock::format_clock;
use crate::components::ui::audio_player::{AudioPlayer, MediaClock, MediaControls, MediaSeekBar};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::cover_art::CoverArt;
use super::parts::playlist::{Playlist, Transport, use_playlist};
use super::parts::tracks::{TRACKS, Track, TrackLabel, card_look};

fn root_look() -> Look {
    Look::new().w_full().max_w(rems(28.0)).p_3()
}

const TRAVEL: SortTransition = SortTransition {
    duration_ms: 200,
    easing: "cubic-bezier(0.23, 1, 0.32, 1)",
};

const SENSORS: Sensors = Sensors {
    mouse: Activation::Immediate,
    touch: Activation::Immediate,
    keyboard: Some(sortable_keyboard_coordinates),
};

fn row_look() -> Look {
    Look::new()
        .bg(theme().card)
        .flex()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .py_1p5()
        .pr_1()
        .when_data("current", |look| look.bg(theme().primary.opacity(0.1)))
        .when_data("dragging", |look| {
            look.shadow_css(&[
                BoxShadow::new(px(0.0), px(4.0), black().opacity(0.12)).blur_radius(px(12.0))
            ])
        })
}

fn grip_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .cursor_grab()
        .hover(|look| look.text_color(theme().foreground))
        .in_data("dragging", |look| look.cursor_grabbing())
}

fn pick_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_1()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn empty_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .py_6()
        .text_center()
        .text_size(px(13.0))
}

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

fn layer_look_of(is_dragging: bool) -> Look {
    let layer = layer_of(is_dragging);
    Look::new().relative().z(layer as i32)
}

struct QueueRow {
    key: Key,
    playlist: Playlist,
    track: Track,
}

component!(QueueRow);

impl QueueRow {
    #[track_caller]
    pub fn new(playlist: Playlist, track: Track) -> Self {
        Self {
            key: Key::here(),
            playlist,
            track,
        }
    }
}

impl RenderOnce for QueueRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            playlist, track, ..
        } = self;

        let sortable = use_sortable(window, cx, track.id.to_string(), Some(TRAVEL));
        let is_current = playlist.is_current(track);
        let remove = {
            let playlist = playlist.clone();
            let track = track.clone();
            move |_| {
                let order = playlist.order;
                let kept = order_without(&order.peek(), track);
                order.set(kept);
            }
        };
        div()
            .look(cn([layer_look_of(sortable.is_dragging()), row_look()]))
            .data("dragging", mark_of(sortable.is_dragging()).is_some())
            .data("current", mark_of(is_current).is_some())
            .child(
                Button::new()
                    .look(grip_look())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .tabindex(0)
                    .aria_pressed(sortable.aria_pressed())
                    .aria_label(format!("Move {}", track.title))
                    .child(GripVerticalIcon::new())
                    .carried(sortable.handle()),
            )
            .child(
                html::button()
                    .look(pick_look())
                    .when(is_current, |parent| parent.aria_current("true"))
                    .on_click({
                        let track = track.clone();
                        move |_| playlist.pick(track)
                    })
                    .child(CoverArt::new(track.cover).look(Look::new().size_9()))
                    .child(TrackLabel::new(track).look(Look::new().flex_1()))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format_clock(track.duration)),
                    ),
            )
            .child(
                Button::new()
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .disabled(is_current)
                    .aria_label(format!("Remove {} from the queue", track.title))
                    .title("Remove from the queue")
                    .on_click(remove)
                    .child(XIcon::new()),
            )
            .carried(sortable)
    }
}

pub struct AudioPlayer06 {
    key: Key,
}

component!(AudioPlayer06);
ndekoui_gpui::default_new!(AudioPlayer06);

#[allow(dead_code)]
impl AudioPlayer06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AudioPlayer06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let dnd_id = use_id(window, cx);
        let playlist = use_playlist(window, cx, &TRACKS, TRACKS[0]);
        let player = playlist.player;
        let track = playlist.track();
        let order = playlist.order;
        let tracks = order();
        let has_only_current = tracks.len() <= 1;
        let is_whole = tracks.len() == TRACKS.len();
        let move_track = {
            let order = order.clone();
            move |event: DragEvent| {
                let moved = moved_order_of(&order.peek(), &event);
                if let Some(moved) = moved {
                    order.set(moved);
                }
            }
        };
        let clear = {
            let order = order.clone();
            let playlist = playlist.clone();
            move |_| {
                let current = *playlist.current.peek();
                order.set(vec![current]);
            }
        };
        let restore = move |_| order.set(TRACKS.to_vec());
        div()
            .look(cn([card_look(), root_look()]))
            .child(
                AudioPlayer::new()
                    .look(Look::new().rounded(theme().radius_lg))
                    .player(player)
                    .label("Now playing")
                    .child(
                        MediaControls::new()
                            .look(Look::new().flex().flex_col().gap_1().px_1())
                            .child(
                                MediaSeekBar::new()
                                    .player(player)
                                    .label(format!("Seek in {}", track.title)),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().justify_between())
                                    .child(MediaClock::new().player(player))
                                    .child(Transport::new(playlist)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_9()
                            .items_center()
                            .justify_between()
                            .pl_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Queue"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().gap_1())
                            .when(!is_whole, |parent| {
                                parent.child(
                                    Button::new()
                                        .look(Look::new().rounded(theme().radius_md))
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click(restore)
                                        .child("Restore queue"),
                                )
                            })
                            .when(!has_only_current, |parent| {
                                parent.child(
                                    Button::new()
                                        .look(Look::new().rounded(theme().radius_md))
                                        .r#type("button")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::Sm)
                                        .on_click(clear)
                                        .child("Clear queue"),
                                )
                            }),
                    ),
            )
            .child(
                DndContext::new()
                    .id(dnd_id)
                    .sensors(SENSORS)
                    .collision(move |args: CollisionArgs| closest_center(&args))
                    .on_drag_end(move_track)
                    .child(
                        SortableContext::new()
                            .items(ids_of(&tracks))
                            .strategy(SortingStrategy::VerticalList)
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_0p5())
                                    .children(
                                        tracks.into_iter().map(|track| {
                                            QueueRow::new(playlist, track).key(track.id)
                                        }),
                                    ),
                            ),
                    ),
            )
            .when(has_only_current, |parent| {
                parent.child(
                    div()
                        .look(empty_look())
                        .child("Nothing comes after this track"),
                )
            })
    }
}
