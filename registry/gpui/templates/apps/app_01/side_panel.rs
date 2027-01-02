use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CaptionsIcon, ChevronDownIcon, ChevronUpIcon, PlaylistIcon, XIcon};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::segments::{Segment, Segments};

use super::data::{Track, album_of, track_of};
use super::model::{Panel, QueueEntry};
use super::parts::EmptyNote;
use super::store::{Store, act};

fn line_look() -> Look {
    Look::new()
        .w_full()
        .cursor_pointer()
        .rounded(theme().radius_md)
        .px_2()
        .py_1()
        .text_left()
        .text_base()
        .line_height(relative(1.375))
        .font_weight(FontWeight::MEDIUM)
        .balance()
        .transition(Moves::COLORS | Moves::OPACITY, 200, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn line_tone_of(index: usize, current: Option<usize>) -> Look {
    let Some(current) = current else {
        return Look::new().text_color(theme().muted_foreground);
    };
    if index == current {
        return Look::new().text_color(theme().foreground);
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .hover(|look| look.text_color(theme().foreground))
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

struct QueueRow {
    key: Key,
    store: Store,
    entry: QueueEntry,
    is_first: bool,
    is_last: bool,
}

component!(QueueRow);

impl QueueRow {
    #[track_caller]
    pub fn new(store: Store, entry: QueueEntry) -> Self {
        Self {
            key: Key::here(),
            store,
            entry,
            is_first: false,
            is_last: false,
        }
    }

    pub fn is_first(mut self, is_first: bool) -> Self {
        self.is_first = is_first;
        self
    }

    pub fn is_last(mut self, is_last: bool) -> Self {
        self.is_last = is_last;
        self
    }
}

impl RenderOnce for QueueRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            entry,
            is_first,
            is_last,
            ..
        } = self;

        let track = track_of(entry.track);
        let album = album_of(track.album);
        let key = entry.key;
        div()
            .look(
                Look::new()
                    .group("entry")
                    .flex()
                    .items_center()
                    .rounded(theme().radius_lg)
                    .pr_1()
                    .transition(Moves::COLORS | Moves::OPACITY, 150, Curve::Default)
                    .focus_within(|look| look.bg(theme().foreground.opacity(0.04)))
                    .hover(|look| look.bg(theme().foreground.opacity(0.04)))
                    .starting(|look| look.opacity(0.0)),
            )
            .child(
                html::button()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .cursor_pointer()
                            .items_center()
                            .gap_2p5()
                            .rounded(theme().radius_lg)
                            .p_1p5()
                            .text_left()
                            .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
                    )
                    .aria_label(format!("Play {}", track.title))
                    .on_click({
                        let key = key.clone();
                        let store = store.clone();
                        move |_| act(store, |player| player.play_entry(key))
                    })
                    .child(
                        MeshTile::new()
                            .look(Look::new().size_8().rounded(theme().radius_md))
                            .seed(album.title),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(track.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(album.artist),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .opacity(0.0)
                            .transition(Moves::OPACITY, 150, Curve::Default)
                            .group_focus_within("entry", |look| look.opacity(1.0))
                            .group_hover("entry", |look| look.opacity(1.0)),
                    )
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .size_6()
                                    .rounded_full(),
                            )
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .disabled(is_first)
                            .aria_label(format!("Move {} up", track.title))
                            .on_click({
                                let key = key.clone();
                                let store = store.clone();
                                move |_| act(store, |player| player.move_entry(key, true))
                            })
                            .child(ChevronUpIcon::new().look(Look::new().size_3p5())),
                    )
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .size_6()
                                    .rounded_full(),
                            )
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .disabled(is_last)
                            .aria_label(format!("Move {} down", track.title))
                            .on_click({
                                let key = key.clone();
                                let store = store.clone();
                                move |_| act(store, |player| player.move_entry(key, false))
                            })
                            .child(ChevronDownIcon::new().look(Look::new().size_3p5())),
                    )
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .size_6()
                                    .rounded_full(),
                            )
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(format!("Remove {} from the queue", track.title))
                            .on_click(move |_| act(store, |player| player.remove_entry(key)))
                            .child(XIcon::new().look(Look::new().size_3p5())),
                    ),
            )
    }
}

struct Queue {
    key: Key,
    store: Store,
}

roots!(Queue);

impl Queue {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
        }
    }
}

impl RenderRoots for Queue {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { store, .. } = self;

        let upcoming = store.read().upcoming();
        let count = upcoming.len();
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_7()
                            .flex_shrink_0()
                            .items_center()
                            .justify_between()
                            .pl_1p5(),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .child("Next up, ")
                            .child(count_of(count, "song", None)),
                    )
                    .when(count > 0, |parent| {
                        parent.child(
                            Button::new()
                                .look(Look::new().text_color(theme().muted_foreground))
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let store = store.clone();
                                    move |_| act(store, |player| player.clear_upcoming())
                                })
                                .child("Clear queue"),
                        )
                    }),
            )
            .when(count == 0, |parent| {
                parent.child(
                    EmptyNote::new()
                        .title("Nothing is queued")
                        .line("Choose Add to queue in the menu of a song.")
                        .icon(
                            PlaylistIcon::new()
                                .look(Look::new().size_4())
                                .into_any_element(),
                        ),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_px()
                            .overflow_y_scroll()
                            .pb_2(),
                    )
                    .role(Role::List)
                    .children(upcoming.iter().copied().enumerate().map(|(index, entry)| {
                        QueueRow::new(store, entry)
                            .key(entry.key.to_string())
                            .is_first(index == 0)
                            .is_last(index + 1 == count)
                    })),
            )
    }
}

const LYRICS: &str = "[data-lyrics]";

fn height_on(selector: &str) -> Option<f64> {
    let place = page::place_of(selector)?;
    Some(f64::from(place.size.height))
}

/// Brings the line that is sung to the middle of the list.
fn follow_line(index: usize, glides: bool) {
    let line = format!("[data-lyric=\"{index}\"]");
    let heights = height_on(LYRICS).zip(height_on(&line));
    let Some((list_height, line_height)) = heights else {
        return;
    };
    let gap = (list_height - line_height) / 2.0;
    page::start_on(&line, gap, glides);
}

struct Lyrics {
    key: Key,
    store: Store,
    track: &'static Track,
}

component!(Lyrics);

impl Lyrics {
    #[track_caller]
    pub fn new(store: Store, track: &'static Track) -> Self {
        Self {
            key: Key::here(),
            store,
            track,
        }
    }
}

impl RenderOnce for Lyrics {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { store, track, .. } = self;

        let current = use_memo(window, cx, {
            let store = store.clone();
            move || store.read().lyric_index()
        });
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        use_effect(window, cx, move || {
            let Some(index) = current() else {
                return;
            };
            let glides = !*should_reduce_motion.peek();
            follow_line(index, glides);
        });
        if track.lyrics.is_empty() {
            return EmptyNote::new()
                .title("No lyrics for this song")
                .line("Breakwater and Windfall have theirs.")
                .icon(
                    CaptionsIcon::new()
                        .look(Look::new().size_4())
                        .into_any_element(),
                )
                .into_any_element();
        }
        html::tag()
            .data("lyrics", true)
            .look(
                Look::new()
                    .flex()
                    .min_h_0()
                    .flex_1()
                    .flex_col()
                    .gap_1()
                    .overflow_y_scroll()
                    .py_10(),
            )
            .role(Role::List)
            .children(track.lyrics.iter().enumerate().map(|(index, line)| {
                div().id(line.at.to_string()).child(
                    html::button()
                        .look(cn([line_look(), line_tone_of(index, current())]))
                        .data(format!("lyric={index}"), true)
                        .on_click({
                            let line = line.clone();
                            let store = store.clone();
                            move |_| act(store, |player| player.seek(f64::from(line.at)))
                        })
                        .child(line.text),
                )
            }))
            .into_any_element()
    }
}

pub struct SidePanel {
    key: Key,
    store: Store,
    panel: Panel,
}

component!(SidePanel);

#[allow(dead_code)]
impl SidePanel {
    #[track_caller]
    pub fn new(store: Store, panel: Panel) -> Self {
        Self {
            key: Key::here(),
            store,
            panel,
        }
    }
}

impl RenderOnce for SidePanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { store, panel, .. } = self;

        let playing = store.read().playing();
        let segments = vec![
            Segment::new("queue", "Queue"),
            Segment::new("lyrics", "Lyrics"),
        ];
        let change = {
            let store = store.clone();
            move |value: String| {
                let next = panel_from(&value);
                act(store, |player| player.panel = Some(next));
            }
        };
        div()
            .look(Look::new().flex().min_h_0().flex_1().flex_col().gap_3())
            .child(
                Segments::new()
                    .look(Look::new().flex_shrink_0())
                    .label("Panel")
                    .value(panel_value_of(panel))
                    .segments(segments)
                    .on_value_change(change),
            )
            .when(panel == Panel::Queue, |parent| {
                parent.children(Queue::new(store).roots(window, cx))
            })
            .when(panel == Panel::Lyrics, |parent| {
                parent.when_some(playing, |parent, track| {
                    parent.child(Lyrics::new(store, track))
                })
            })
    }
}
