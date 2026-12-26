use super::parts::control_row::ControlRow;
use super::parts::scene::{Scene, SceneKind};
use crate::components::lib::media_clock::format_clock;
use crate::components::ui::audio_player::{
    MediaOptions, MediaSeekBar, SpeedButton, use_media_player,
};
use crate::components::ui::media_scrubber::{Chapter, chapter_index_at};
use crate::components::ui::video_player::{VideoControls, VideoPlayer, VideoStage};
use leptos::prelude::*;
use ndekoui_leptos::cn;

const DURATION: f64 = 184_000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Part {
    start: f64,
    title: &'static str,
    scene: SceneKind,
}

const PARTS: [Part; 4] = [
    Part {
        start: 0.0,
        title: "Leaving the city",
        scene: SceneKind::City,
    },
    Part {
        start: 42_000.0,
        title: "Along the coast",
        scene: SceneKind::Coast,
    },
    Part {
        start: 98_000.0,
        title: "Up with the wind",
        scene: SceneKind::Balloon,
    },
    Part {
        start: 146_000.0,
        title: "Reading the map",
        scene: SceneKind::Lesson,
    },
];

const PREVIEW: &str =
    "hairline-ring ring-foreground/20 block aspect-video w-36 overflow-hidden rounded-md";

const CARD_BUTTON: &str = "group/part focus-visible:ring-ring/25 hover:bg-foreground/[0.04] flex w-full flex-col gap-2 rounded-lg p-1.5 text-start transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const CURRENT_CARD: &str = "bg-primary/10 hover:bg-primary/10";

const THUMB: &str =
    "hairline-ring ring-foreground/10 block aspect-video w-full overflow-hidden rounded-sm";

fn chapters() -> Vec<Chapter> {
    PARTS
        .into_iter()
        .map(|part| Chapter::new(part.start, part.title))
        .collect()
}

fn scene_at(position: f64) -> SceneKind {
    let part = PARTS.iter().rfind(|part| part.start <= position);
    part.map(|part| part.scene).unwrap_or_default()
}

fn card_class_of(is_current: bool) -> &'static str {
    if is_current {
        return CURRENT_CARD;
    }
    ""
}

#[component]
pub fn VideoPlayer02() -> impl IntoView {
    let player = use_media_player(MediaOptions::simulated(DURATION));
    let current = Memo::new(move |_| chapter_index_at(&chapters(), player.position()));
    let scene = Memo::new(move |_| scene_at(player.position()));
    let preview = Callback::new(move |time: f64| {
        view! {
            <span class=PREVIEW>
                <Scene kind=scene_at(time) time=time />
            </span>
        }
        .into_any()
    });
    let jump_to = move |start: f64| {
        player.seek(start);
        player.play();
    };
    let card = move |(index, part): (usize, Part)| {
        let is_current = move || current.get() == Some(index);
        view! {
            <li>
                <button
                    type="button"
                    class=move || cn(&[CARD_BUTTON, card_class_of(is_current())])
                    aria-current=move || is_current().then_some("true")
                    on:click=move |_| jump_to(part.start)
                >
                    <span class=THUMB>
                        <Scene kind=part.scene time=part.start />
                    </span>
                    <span class="flex min-w-0 items-baseline justify-between gap-2 px-0.5">
                        <span class="truncate text-[13px] font-medium">{part.title}</span>
                        <span class="text-muted-foreground text-xs tabular-nums">
                            {format_clock(part.start)}
                        </span>
                    </span>
                </button>
            </li>
        }
    };
    let cards = PARTS.into_iter().enumerate().map(card).collect_view();
    view! {
        <div class="@container flex w-full max-w-3xl flex-col gap-3">
            <VideoPlayer player=player label="A slow way north">
                <VideoStage player=player>
                    <Scene kind=scene time=player.position />
                </VideoStage>
                <VideoControls player=player>
                    <MediaSeekBar
                        player=player
                        chapters=chapters()
                        preview=preview
                        label="Seek in the video"
                    />
                    <ControlRow player=player>
                        <SpeedButton player=player />
                    </ControlRow>
                </VideoControls>
            </VideoPlayer>
            <ol class="grid grid-cols-2 gap-1 @xl:grid-cols-4" aria-label="Chapters">
                {cards}
            </ol>
        </div>
    }
}
