use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ChevronDownIcon, ChevronUpIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::ui::audio_player::{
    AudioPlayer, ClockReading, MediaClock, MediaControls, MediaSeekBar, PlayButton, VolumeControl,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::media_scrubber::share_of;

use super::parts::cover_art::CoverArt;
use super::parts::playlist::{Transport, use_playlist};
use super::parts::track_row::TrackRow;
use super::parts::tracks::{TRACKS, TrackLabel, card_look};

fn root_look() -> Look {
    Look::new()
        .relative()
        .h(rems(27.0))
        .w_full()
        .max_w_96()
        .overflow_hidden()
}

fn list_look() -> Look {
    Look::new().h_full().overflow_y_scroll().p_2().pb_20()
}

fn dock_look() -> Look {
    Look::new()
        .surface_raised()
        .absolute()
        .left_2()
        .right_2()
        .bottom_2()
        .overflow_hidden()
        .rounded(theme().radius_lg)
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn dock_away_look() -> Look {
    Look::new().translate_y(rems(0.5)).opacity(0.0)
}

fn dock_button_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_1()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn progress_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h_0p5()
        .origin(0.0, 0.5)
}

fn sheet_look() -> Look {
    Look::new()
        .bg(theme().card)
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .gap_4()
        .p_4()
        .transition(Moves::MOVE | Moves::OPACITY, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn sheet_away_look() -> Look {
    Look::new().translate_y(relative(1.0)).opacity(0.0)
}

fn look_when(is_away: bool, away: Look) -> Look {
    if is_away {
        return away;
    }
    Look::new()
}

fn progress_style_of(position: f64, duration: f64) -> Look {
    let share = share_of(position, duration);
    Look::new().scale_x(share as f32)
}

pub struct AudioPlayer04 {
    key: Key,
}

component!(AudioPlayer04);
ndekoui_gpui::default_new!(AudioPlayer04);

#[allow(dead_code)]
impl AudioPlayer04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AudioPlayer04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let playlist = use_playlist(window, cx, &TRACKS, TRACKS[1]);
        let player = playlist.player;
        let track = playlist.track();
        let is_open = use_signal(window, cx, || false);
        let was_open = use_signal(window, cx, || false);
        let opener = use_signal(window, cx, || None::<FocusHandle>);
        let sheet = use_signal(window, cx, || None::<FocusHandle>);
        use_effect(window, cx, {
            let is_open = is_open.clone();
            let opener = opener.clone();
            let sheet = sheet.clone();
            move || {
                let is_open = is_open();
                let has_changed = is_open != *was_open.peek();
                if !has_changed {
                    return;
                }
                was_open.set(is_open);
                let target = match is_open {
                    true => sheet.peek().clone(),
                    false => opener.peek().clone(),
                };
                let Some(target) = target else {
                    return;
                };
                spawn(async move {
                    control::focus(&target);
                });
            }
        });
        let close_on_escape = {
            let is_open = is_open.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) == WebKey::Escape {
                    is_open.set(false);
                }
            }
        };
        let progress = progress_style_of(player.position(), player.duration());
        AudioPlayer::new()
            .look(cn([card_look(), root_look()]))
            .player(player)
            .label("Evening list")
            .child(
                MediaControls::new()
                    .look(Look::new().h_full())
                    .child(
                        html::tag()
                            .look(list_look())
                            .inert(is_open())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .px_2()
                                            .py_2()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Evening list"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_0p5())
                                    .role(Role::List)
                                    .children(TRACKS.into_iter().enumerate().map(
                                        |(index, track)| {
                                            div().id(track.id).child(
                                                TrackRow::new(playlist, track).number(index + 1),
                                            )
                                        },
                                    )),
                            ),
                    )
                    .child(
                        html::tag()
                            .look(cn([dock_look(), look_when(is_open(), dock_away_look())]))
                            .inert(is_open())
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2().p_2())
                                    .child(
                                        html::button()
                                            .look(dock_button_look())
                                            .aria_label(format!("Open the player, {}", track.title))
                                            .aria_expanded(is_open())
                                            .on_mounted(move |event: FocusHandle| {
                                                opener.set(Some(event))
                                            })
                                            .on_click({
                                                let is_open = is_open.clone();
                                                move |_| is_open.set(true)
                                            })
                                            .child(
                                                CoverArt::new(track.cover)
                                                    .look(Look::new().size_9()),
                                            )
                                            .child(
                                                TrackLabel::new(track).look(Look::new().flex_1()),
                                            )
                                            .child(
                                                ChevronUpIcon::new().look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .size_4()
                                                        .flex_shrink_0(),
                                                ),
                                            ),
                                    )
                                    .child(
                                        PlayButton::new()
                                            .player(player)
                                            .variant(ButtonVariant::Ghost),
                                    ),
                            )
                            .child(div().look(cn([progress_look(), progress]))),
                    )
                    .child(
                        html::tag()
                            .look(cn([sheet_look(), look_when(!is_open(), sheet_away_look())]))
                            .inert(!is_open())
                            .tabindex(-1)
                            .on_mounted(move |event: FocusHandle| sheet.set(Some(event)))
                            .on_key_down(close_on_escape)
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().justify_between())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Evening list"),
                                    )
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Icon)
                                            .aria_label("Close the player")
                                            .title("Close the player")
                                            .on_click(move |_| is_open.set(false))
                                            .child(ChevronDownIcon::new()),
                                    ),
                            )
                            .child(
                                CoverArt::new(track.cover).look(
                                    Look::new()
                                        .mx_auto()
                                        .w(rems(11.0))
                                        .rounded(theme().radius_lg),
                                ),
                            )
                            .child(TrackLabel::new(track).look(Look::new().text_center()))
                            .child(
                                div()
                                    .child(
                                        MediaSeekBar::new()
                                            .player(player)
                                            .label(format!("Seek in {}", track.title)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().justify_between())
                                            .child(
                                                MediaClock::new()
                                                    .player(player)
                                                    .reading(ClockReading::Elapsed),
                                            )
                                            .child(
                                                MediaClock::new()
                                                    .player(player)
                                                    .reading(ClockReading::Remaining),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().justify_between())
                                    .child(Transport::new(playlist))
                                    .child(VolumeControl::new().player(player)),
                            ),
                    ),
            )
    }
}
