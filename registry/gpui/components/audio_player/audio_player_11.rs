use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, MoonIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::media_clock::format_clock;
use crate::components::ui::audio_player::{
    AudioPlayer, MediaClock, MediaControls, MediaPlayer, MediaSeekBar, PlayButton, use_media_player,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};

use super::parts::cover_art::CoverArt;
use super::parts::tracks::{TRACKS, Track, TrackLabel, card_look, options_of};

const TRACK: Track = TRACKS[4];

fn root_look() -> Look {
    Look::new().w_full().max_w_96().p_3()
}

const SECOND: f64 = 1_000.0;

const MINUTE: f64 = 60_000.0;

const FADE: f64 = 20_000.0;

const FULL_VOLUME: f64 = 100.0;

const EXTENSION: f64 = 900_000.0;

fn option_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .items_center()
        .justify_between()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(13.0))
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn asleep_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .mt_2()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .rounded(theme().radius_md)
        .py_1p5()
        .pl_3()
        .pr_1p5()
        .text_size(px(13.0))
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Sleep {
    Off,
    After(f64),
    AtTrackEnd,
}

const CHOICES: [(Sleep, &str); 6] = [
    (Sleep::Off, "Off"),
    (Sleep::After(MINUTE), "1 minute"),
    (Sleep::After(15.0 * MINUTE), "15 minutes"),
    (Sleep::After(30.0 * MINUTE), "30 minutes"),
    (Sleep::After(60.0 * MINUTE), "1 hour"),
    (Sleep::AtTrackEnd, "End of this track"),
];

fn starting_time_of(choice: Sleep) -> f64 {
    match choice {
        Sleep::After(length) => length,
        _ => 0.0,
    }
}

fn faded_volume_of(left: f64) -> f64 {
    let share = left / FADE;
    share.min(1.0) * FULL_VOLUME
}

fn timer_text_of(choice: Sleep, left: f64, track_left: f64) -> String {
    match choice {
        Sleep::Off => "Sleep timer".to_string(),
        Sleep::After(_) => format_clock(left),
        Sleep::AtTrackEnd => format_clock(track_left),
    }
}

fn timer_label_of(choice: Sleep, text: &str) -> String {
    if choice == Sleep::Off {
        return text.to_string();
    }
    format!("Sleep timer, {text}")
}

#[derive(Clone, Copy, PartialEq)]
struct SleepTimer {
    player: MediaPlayer,
    choice: Signal<Sleep>,
    left: Signal<f64>,
    is_asleep: Signal<bool>,
}

impl SleepTimer {
    fn choose(self, next: Sleep) {
        let choice = self.choice;
        let left = self.left;
        let is_asleep = self.is_asleep;
        choice.set(next);
        left.set(starting_time_of(next));
        is_asleep.set(false);
        self.player.set_looping(next != Sleep::AtTrackEnd);
        self.player.set_volume(FULL_VOLUME);
    }

    fn fall_asleep(self) {
        self.choose(Sleep::Off);
        self.player.pause();
        let is_asleep = self.is_asleep;
        is_asleep.set(true);
    }

    fn count_down(self) {
        let left = self.left;
        let next = *left.peek() - SECOND;
        if next <= 0.0 {
            self.fall_asleep();
            return;
        }
        left.set(next);
        if next <= FADE {
            self.player.set_volume(faded_volume_of(next));
        }
    }

    fn extend(self) {
        self.choose(Sleep::After(EXTENSION));
        self.player.play();
    }

    fn is_counting(self) -> bool {
        let is_playing = self.player.is_playing();
        let has_length = matches!(*self.choice.read(), Sleep::After(_));
        is_playing && has_length
    }
}

#[track_caller]
fn use_sleep_timer(window: &mut Window, cx: &mut App, player: MediaPlayer) -> SleepTimer {
    let choice = use_signal(window, cx, || Sleep::Off);
    let left = use_signal(window, cx, || 0.0);
    let is_asleep = use_signal(window, cx, || false);
    let timer = SleepTimer {
        player,
        choice,
        left,
        is_asleep,
    };
    use_hook(window, cx, || player.set_looping(true));
    let is_counting = use_memo(window, cx, {
        let timer = timer.clone();
        move || timer.is_counting()
    });
    use_cleanup_effect(window, cx, {
        let timer = timer.clone();
        move || {
            if !is_counting() {
                return;
            }
            let interval = start_interval(
                {
                    let timer = timer.clone();
                    move || timer.count_down()
                },
                SECOND as u64,
            );
            on_cleanup(move || interval.clear());
        }
    });
    use_effect(window, cx, {
        let timer = timer.clone();
        move || {
            let has_ended = player.has_ended();
            let waits_for_end = *choice.peek() == Sleep::AtTrackEnd;
            if has_ended && waits_for_end {
                timer.fall_asleep();
            }
        }
    });
    timer
}

pub struct AudioPlayer11 {
    key: Key,
}

component!(AudioPlayer11);
ndekoui_gpui::default_new!(AudioPlayer11);

#[allow(dead_code)]
impl AudioPlayer11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AudioPlayer11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let player = use_media_player(window, cx, options_of(TRACK));
        let timer = use_sleep_timer(window, cx, player);
        let is_open = use_signal(window, cx, || false);
        let choice = *timer.choice.read();
        let track_left = player.duration() - player.position();
        let timer_text = timer_text_of(choice, *timer.left.read(), track_left);
        let has_slept = *timer.is_asleep.read();
        let is_asleep = has_slept && !player.is_playing();
        let message = is_asleep.then_some("Paused by the sleep timer");
        div()
            .look(cn([card_look(), root_look()]))
            .child(LiveRegion::new().message(message.unwrap_or_default()))
            .child(
                AudioPlayer::new()
                    .look(Look::new().rounded(theme().radius_lg))
                    .player(player)
                    .label("Seven chimneys by Tomas Verrill")
                    .child(
                        MediaControls::new()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_3())
                                    .child(CoverArt::new(TRACK.cover).look(Look::new().size_12()))
                                    .child(TrackLabel::new(TRACK).look(Look::new().flex_1()))
                                    .child(PlayButton::new().player(player)),
                            )
                            .child(
                                MediaSeekBar::new()
                                    .player(player)
                                    .label("Seek in Seven chimneys"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().mt_1().flex().items_center().justify_between())
                    .child(MediaClock::new().player(player))
                    .child(
                        Popover::new()
                            .open(is_open())
                            .on_open_change({
                                let is_open = is_open.clone();
                                move |(next, _): (bool, OpenChangeReason)| is_open.set(next)
                            })
                            .child(
                                PopoverTrigger::new()
                                    .look(cn([
                                        button_variants(ButtonVariant::Ghost, ButtonSize::Sm),
                                        Look::new().rounded(theme().radius_md).tabular(),
                                    ]))
                                    .aria_label(timer_label_of(choice, &timer_text))
                                    .child(MoonIcon::new())
                                    .child(timer_text),
                            )
                            .child(
                                PopoverContent::new()
                                    .look(Look::new().w_48().p_1())
                                    .align(Align::End)
                                    .children(CHOICES.into_iter().map(|(option, label)| {
                                        html::button()
                                            .key(label)
                                            .look(option_look())
                                            .aria_pressed(option == choice)
                                            .on_click({
                                                let is_open = is_open.clone();
                                                let option = option.clone();
                                                let timer = timer.clone();
                                                move |_| {
                                                    timer.choose(option);
                                                    is_open.set(false);
                                                }
                                            })
                                            .child(label)
                                            .when(option == choice, |parent| {
                                                parent.child(
                                                    CheckIcon::new().look(Look::new().size_4()),
                                                )
                                            })
                                    })),
                            ),
                    ),
            )
            .when(is_asleep, |parent| {
                parent.child(
                    div()
                        .look(asleep_look())
                        .child("Paused by the sleep timer")
                        .child(
                            Button::new()
                                .look(Look::new().rounded(theme().radius_md))
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| timer.extend())
                                .child("Play 15 more minutes"),
                        ),
                )
            })
    }
}
