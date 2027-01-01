use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::media_clock::format_clock;
use crate::components::ui::level_bars::LevelBars;

use super::playlist::Playlist;
use super::tracks::Track;

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2()
        .py_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn current_row_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .hover(|look| look.bg(theme().primary.opacity(0.1)))
}

fn number_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .w_5()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
}

fn figure_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .ml_auto()
        .pl_2()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
}

fn row_look_of(is_current: bool) -> Look {
    if is_current {
        return current_row_look();
    }
    Look::new()
}

fn row_label_of(track: Track, is_playing: bool) -> String {
    if is_playing {
        return format!("Pause {}", track.title);
    }
    format!("Play {}", track.title)
}

pub struct TrackRow {
    key: Key,
    playlist: Playlist,
    track: Track,
    number: usize,
}

component!(TrackRow);

#[allow(dead_code)]
impl TrackRow {
    #[track_caller]
    pub fn new(playlist: Playlist, track: Track) -> Self {
        Self {
            key: Key::here(),
            playlist,
            track,
            number: 0,
        }
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = number;
        self
    }
}

impl RenderOnce for TrackRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            playlist,
            track,
            number,
            ..
        } = self;

        let is_current = playlist.is_current(track);
        let is_playing = is_current && playlist.player.is_playing();
        html::button()
            .look(cn([row_look(), row_look_of(is_current)]))
            .aria_label(row_label_of(track, is_playing))
            .when(is_current, |parent| parent.aria_current("true"))
            .on_click({
                let track = track.clone();
                move |_| playlist.pick(track)
            })
            .child(div().look(number_look()).map(|parent| {
                if is_current {
                    return parent.child(
                        LevelBars::new()
                            .look(Look::new().h_3().gap_0p5())
                            .is_active(is_playing)
                            .count(3),
                    );
                }
                parent.child(number.to_string())
            }))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .block()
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
                                    .block()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(track.artist),
                    ),
            )
            .child(
                div()
                    .look(figure_look())
                    .child(format_clock(track.duration)),
            )
    }
}
