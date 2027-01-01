use ndekoui_gpui::icons::{CheckCheckIcon, ChevronDownIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::audio_player::{
    AudioPlayer, ClockReading, MediaClock, MediaControls, MediaOptions, PlayButton, SpeedButton,
    use_media_player,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::waveform::{Waveform, sketched_samples};

const BAR_COUNT: usize = 44;

fn thread_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .max_w(rems(28.0))
        .flex_col()
        .gap_3()
}

fn bubble_look() -> Look {
    Look::new().w_full().max_w(rems(19.0)).p_2p5()
}

fn their_bubble_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .rounded(theme().radius_2xl)
        .rounded_bl(theme().radius_md)
}

fn my_bubble_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .rounded(theme().radius_2xl)
        .rounded_br(theme().radius_md)
}

fn chevron_look() -> Look {
    Look::new()
        .transition(Moves::MOVE, 150, Curve::Default)
        .motion_reduce(|look| look.no_transition())
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct VoiceNote {
    id: &'static str,
    sender: &'static str,
    sent_at: &'static str,
    duration: f64,
    seed: f64,
    is_mine: bool,
    src: &'static str,
    transcript: &'static str,
}

const NOTES: [VoiceNote; 2] = [
    VoiceNote {
        id: "call",
        sender: "You",
        sent_at: "18:04",
        duration: 16_000.0,
        seed: 7.0,
        is_mine: true,
        src: "/audio/call-me-back.m4a",
        transcript: "Hey, it\u{2019}s me again. I\u{2019}ve called, I wanna say, five times today and you haven\u{2019}t picked up once. So I\u{2019}m gonna try this again. Please call me back. I have some urgent things to talk to you about. Thanks. Bye.",
    },
    VoiceNote {
        id: "story",
        sender: "Noor Haddad",
        sent_at: "18:09",
        duration: 19_000.0,
        seed: 2.0,
        is_mine: false,
        src: "/audio/in-their-eyes.m4a",
        transcript: "I just can\u{2019}t describe it, you know. Something happened when we locked eyes yesterday, like actual, true, authentic love. It was genuine. And I\u{2019}ve never experienced that with anyone before. I just felt it, like it was in their eyes.",
    },
];

fn bubble_look_of(is_mine: bool) -> Look {
    if is_mine {
        return my_bubble_look();
    }
    their_bubble_look()
}

fn row_look_of(is_mine: bool) -> Look {
    if is_mine {
        return Look::new().justify_end();
    }
    Look::new()
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new()
}

fn transcript_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Hide transcript";
    }
    "Show transcript"
}

struct VoiceBubble {
    key: Key,
    note: VoiceNote,
    active: Signal<Option<&'static str>>,
}

component!(VoiceBubble);

impl VoiceBubble {
    #[track_caller]
    pub fn new(note: VoiceNote, active: Signal<Option<&'static str>>) -> Self {
        Self {
            key: Key::here(),
            note,
            active,
        }
    }
}

impl RenderOnce for VoiceBubble {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { note, active, .. } = self;

        let active = active;
        let transcript_id = use_id(window, cx);
        let player = use_media_player(
            window,
            cx,
            MediaOptions::source(note.src).or_silent(note.duration),
        );
        let samples = use_hook(window, cx, || sketched_samples(BAR_COUNT, note.seed));
        let is_open = use_signal(window, cx, || false);
        use_effect(window, cx, {
            let active = active.clone();
            let note = note.clone();
            let player = player.clone();
            move || {
                if player.is_playing() {
                    active.set(Some(note.id));
                }
            }
        });
        use_effect(window, cx, {
            let note = note.clone();
            let player = player.clone();
            move || {
                let is_other = active() != Some(note.id);
                if is_other {
                    player.pause();
                }
            }
        });
        div()
            .look(cn([
                Look::new().flex().items_end().gap_2(),
                row_look_of(note.is_mine),
            ]))
            .when(!note.is_mine, |parent| {
                parent.child(Avatar::new().look(Look::new().size_7()).seed(note.sender))
            })
            .child(
                AudioPlayer::new()
                    .look(cn([bubble_look(), bubble_look_of(note.is_mine)]))
                    .player(player)
                    .label(format!("Voice message from {}", note.sender))
                    .child(
                        MediaControls::new()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2p5())
                                    .child(PlayButton::new().player(player))
                                    .child(
                                        Waveform::new()
                                            .look(Look::new().h_8())
                                            .samples(samples)
                                            .position(player.position())
                                            .duration(player.duration())
                                            .on_seek({
                                                let player = player.clone();
                                                move |target| player.seek(target)
                                            })
                                            .label("Seek in the message"),
                                    )
                                    .child(SpeedButton::new().player(player)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(
                                        MediaClock::new()
                                            .player(player)
                                            .reading(ClockReading::Remaining),
                                    )
                                    .child(
                                        Button::new()
                                            .look(Look::new().rounded(theme().radius_md))
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .aria_expanded(is_open())
                                            .on_click({
                                                let is_open = is_open.clone();
                                                move |_| is_open.toggle()
                                            })
                                            .child(transcript_label_of(is_open()))
                                            .child(ChevronDownIcon::new().look(cn([
                                                chevron_look(),
                                                chevron_turn_of(is_open()),
                                            ]))),
                                    )
                                    .child(div().look(Look::new().ml_auto()).child(note.sent_at))
                                    .when(note.is_mine, |parent| {
                                        parent
                                            .child(
                                                CheckCheckIcon::new().look(
                                                    Look::new()
                                                        .text_color(theme().primary_ink)
                                                        .size_3p5(),
                                                ),
                                            )
                                            .child(div().look(Look::new().sr_only()).child("Heard"))
                                    }),
                            )
                            .child(
                                Fold::new().open(is_open()).id(transcript_id).child(
                                    div()
                                        .look(Look::new().px_1().pb_1().text_size(px(13.0)))
                                        .child(note.transcript),
                                ),
                            ),
                    ),
            )
    }
}

pub struct AudioPlayer08 {
    key: Key,
}

component!(AudioPlayer08);
ndekoui_gpui::default_new!(AudioPlayer08);

#[allow(dead_code)]
impl AudioPlayer08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AudioPlayer08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active = use_signal(window, cx, || None::<&'static str>);
        div().look(thread_look()).children(
            NOTES
                .into_iter()
                .map(|note| VoiceBubble::new(note, active).key(note.id)),
        )
    }
}
