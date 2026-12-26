use super::parts::control_row::{CARD, mark_style_of};
use super::parts::scene::{Scene, SceneKind};
use crate::components::lib::media_clock::spoken_clock_of;
use crate::components::ui::audio_player::{
    MediaClock, MediaOptions, MediaSeekBar, PlayButton, SpeedButton, use_media_player,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::video_player::{VideoControls, VideoPlayer, VideoStage};
use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{FireIcon, HeartIcon, SmileIcon, ThumbsUpIcon, UndoIcon};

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

fn glyph_of(reaction: Reaction) -> AnyView {
    match reaction {
        Reaction::Heart => view! { <HeartIcon /> }.into_any(),
        Reaction::Thumb => view! { <ThumbsUpIcon /> }.into_any(),
        Reaction::Smile => view! { <SmileIcon /> }.into_any(),
        Reaction::Fire => view! { <FireIcon /> }.into_any(),
    }
}

#[component]
pub fn VideoPlayer05() -> impl IntoView {
    let player = use_media_player(MediaOptions::simulated(DURATION));
    let marks = RwSignal::new(FIRST_MARKS.to_vec());
    let message = RwSignal::new(String::new());
    let echo = Memo::new(move |_| {
        let position = player.position();
        marks.with(|marks| echo_at(marks, position))
    });
    let has_none_of_mine =
        Signal::derive(move || marks.with(|marks| !marks.iter().any(|mark| mark.is_mine)));
    let react = move |reaction: Reaction| {
        let at = player.position.get_untracked();
        marks.update(|marks| *marks = with_mark(marks, reaction, at));
        message.set(added_words_of(reaction, at));
    };
    let undo = move |_: ev::MouseEvent| {
        marks.update(|marks| *marks = without_last_of_mine(marks));
        message.set("Reaction removed".to_string());
    };
    let echoed = move || {
        let echo = echo.get();
        echo.map(|echo| {
            view! {
                <span class=ECHOED aria-hidden="true">
                    {glyph_of(echo.reaction)}
                </span>
            }
        })
    };
    let reaction_button = move |reaction: Reaction| {
        let label = reaction.label();
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                on_click=move |_: ev::MouseEvent| react(reaction)
                attr:aria-label=format!("{label} at this moment")
                attr:title=label
            >
                {glyph_of(reaction)}
            </Button>
        }
    };
    let reaction_buttons = REACTIONS.into_iter().map(reaction_button).collect_view();
    view! {
        <div class=cn(&[CARD, ROOT])>
            <LiveRegion message=message />
            <div class="flex items-center gap-2.5 pb-3">
                <Avatar seed="Noor Haddad" class="size-8" />
                <div class="min-w-0">
                    <h3 class="truncate text-sm font-medium">"Noor Haddad"</h3>
                    <p class="text-muted-foreground text-xs">"Sent today at 09:42"</p>
                </div>
            </div>
            <VideoPlayer
                player=player
                label="Video message from Noor Haddad"
                class="aspect-square rounded-lg"
            >
                <VideoStage player=player>
                    <Scene kind=SceneKind::Person time=player.position />
                </VideoStage>
                {echoed}
                <VideoControls player=player is_pinned=true>
                    <div class=RAIL>
                        <For each=move || marks.get() key=|mark| mark.id let:mark>
                            <button
                                type="button"
                                class=MARK
                                style=mark_style_of(mark.at, DURATION)
                                aria-label=mark_label_of(mark)
                                on:click=move |_| player.seek(mark.at)
                            >
                                {glyph_of(mark.reaction)}
                            </button>
                        </For>
                    </div>
                    <MediaSeekBar player=player label="Seek in the message" />
                    <div class="flex items-center gap-1">
                        <PlayButton player=player variant=ButtonVariant::Ghost />
                        <MediaClock player=player class="text-foreground" />
                        <SpeedButton player=player class="ms-auto" />
                    </div>
                </VideoControls>
            </VideoPlayer>
            <div class="flex items-center gap-1 pt-2">
                {reaction_buttons}
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    class="ms-auto"
                    disabled=has_none_of_mine
                    on_click=undo
                >
                    <UndoIcon />
                    "Undo reaction"
                </Button>
            </div>
        </div>
    }
}
