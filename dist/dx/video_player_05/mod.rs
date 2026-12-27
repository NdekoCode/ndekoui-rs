use self::parts::control_row::{CARD, mark_style_of};
use self::parts::scene::{Scene, SceneKind};
use crate::components::media_clock::spoken_clock_of;
use crate::components::audio_player::{
    MediaClock, MediaOptions, MediaSeekBar, PlayButton, SpeedButton, use_media_player,
};
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::live_region::LiveRegion;
use crate::components::video_player::{VideoControls, VideoPlayer, VideoStage};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{FireIcon, HeartIcon, SmileIcon, ThumbsUpIcon, UndoIcon};

const DURATION: f64 = 38_000.0;

const ECHO: f64 = 1_600.0;

const ROOT: &str = "w-full max-w-sm p-3";

const RAIL: &str = "relative h-6";

const MARK: &str = "focus-visible:ring-ring/40 absolute top-0 flex size-6 -translate-x-1/2 items-center justify-center rounded-full bg-black/60 text-white outline-none transition-[scale,opacity] duration-200 ease-(--ease-out-strong) hover:scale-110 focus-visible:ring-[3px] starting:scale-95 starting:opacity-0 motion-reduce:transition-none [&_svg]:size-3.5";

const ECHOED: &str = "pointer-events-none absolute end-4 top-4 z-10 flex size-12 items-center justify-center rounded-full bg-black/60 text-white transition-[scale,opacity] duration-200 ease-(--ease-out-strong) starting:scale-95 starting:opacity-0 motion-reduce:transition-none [&_svg]:size-6";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reaction {
    Heart,
    Thumb,
    Smile,
    Fire,
}

const REACTIONS: [Reaction; 4] = [
    Reaction::Heart,
    Reaction::Thumb,
    Reaction::Smile,
    Reaction::Fire,
];

impl Reaction {
    fn label(self) -> &'static str {
        match self {
            Self::Heart => "Love",
            Self::Thumb => "Agree",
            Self::Smile => "Smile",
            Self::Fire => "Fire",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Mark {
    id: u32,
    at: f64,
    reaction: Reaction,
    is_mine: bool,
}

const FIRST_MARKS: [Mark; 2] = [
    Mark {
        id: 1,
        at: 7_000.0,
        reaction: Reaction::Smile,
        is_mine: false,
    },
    Mark {
        id: 2,
        at: 24_000.0,
        reaction: Reaction::Thumb,
        is_mine: false,
    },
];

fn echo_at(marks: &[Mark], position: f64) -> Option<Mark> {
    let recent = marks.iter().rfind(|mark| {
        let since = position - mark.at;
        (0.0..ECHO).contains(&since)
    });
    recent.copied()
}

fn next_id_of(marks: &[Mark]) -> u32 {
    let highest = marks.iter().map(|mark| mark.id).max();
    highest.unwrap_or_default() + 1
}

fn with_mark(marks: &[Mark], reaction: Reaction, at: f64) -> Vec<Mark> {
    let mark = Mark {
        id: next_id_of(marks),
        at,
        reaction,
        is_mine: true,
    };
    let mut next = marks.to_vec();
    next.push(mark);
    next
}

fn without_last_of_mine(marks: &[Mark]) -> Vec<Mark> {
    let mut next = marks.to_vec();
    let index = next.iter().rposition(|mark| mark.is_mine);
    if let Some(index) = index {
        next.remove(index);
    }
    next
}

fn mark_label_of(mark: Mark) -> String {
    let label = mark.reaction.label();
    let clock = spoken_clock_of(mark.at);
    format!("{label} at {clock}, go there")
}

fn added_words_of(reaction: Reaction, at: f64) -> String {
    let label = reaction.label();
    let clock = spoken_clock_of(at);
    format!("{label} added at {clock}")
}

fn glyph_of(reaction: Reaction) -> Element {
    match reaction {
        Reaction::Heart => rsx! {
            HeartIcon {}
        },
        Reaction::Thumb => rsx! {
            ThumbsUpIcon {}
        },
        Reaction::Smile => rsx! {
            SmileIcon {}
        },
        Reaction::Fire => rsx! {
            FireIcon {}
        },
    }
}

#[component]
pub fn VideoPlayer05() -> Element {
    let player = use_media_player(MediaOptions::simulated(DURATION));
    let mut marks = use_signal(|| FIRST_MARKS.to_vec());
    let mut message = use_signal(String::new);
    let echo = echo_at(&marks(), player.position());
    let has_mine = marks().iter().any(|mark| mark.is_mine);
    let mut react = move |reaction: Reaction| {
        let at = *player.position.peek();
        let next = with_mark(&marks(), reaction, at);
        marks.set(next);
        message.set(added_words_of(reaction, at));
    };
    let undo = move |_| {
        let next = without_last_of_mine(&marks());
        marks.set(next);
        message.set("Reaction removed".to_string());
    };
    rsx! {
        div { class: cn(&[CARD, ROOT]),
            LiveRegion { message: message() }
            div { class: "flex items-center gap-2.5 pb-3",
                Avatar { seed: "Noor Haddad", class: "size-8" }
                div { class: "min-w-0",
                    h3 { class: "truncate text-sm font-medium", "Noor Haddad" }
                    p { class: "text-muted-foreground text-xs", "Sent today at 09:42" }
                }
            }
            VideoPlayer {
                player,
                label: "Video message from Noor Haddad",
                class: "aspect-square rounded-lg",
                VideoStage { player,
                    Scene { kind: SceneKind::Person, time: player.position() }
                }
                if let Some(echo) = echo {
                    span { key: "{echo.id}", class: ECHOED, "aria-hidden": "true",
                        {glyph_of(echo.reaction)}
                    }
                }
                VideoControls { player, is_pinned: true,
                    div { class: RAIL,
                        for mark in marks() {
                            button {
                                key: "{mark.id}",
                                r#type: "button",
                                class: MARK,
                                style: mark_style_of(mark.at, DURATION),
                                "aria-label": mark_label_of(mark),
                                onclick: move |_| player.seek(mark.at),
                                {glyph_of(mark.reaction)}
                            }
                        }
                    }
                    MediaSeekBar { player, label: "Seek in the message" }
                    div { class: "flex items-center gap-1",
                        PlayButton { player, variant: ButtonVariant::Ghost }
                        MediaClock { player, class: "text-foreground" }
                        SpeedButton { player, class: "ms-auto" }
                    }
                }
            }
            div { class: "flex items-center gap-1 pt-2",
                for reaction in REACTIONS {
                    Button {
                        key: "{reaction.label()}",
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Icon,
                        "aria-label": "{reaction.label()} at this moment",
                        title: reaction.label(),
                        onclick: move |_| react(reaction),
                        {glyph_of(reaction)}
                    }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    class: "ms-auto",
                    disabled: !has_mine,
                    onclick: undo,
                    UndoIcon {}
                    "Undo reaction"
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
