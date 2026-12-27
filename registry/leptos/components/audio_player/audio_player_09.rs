use super::parts::tracks::CARD;
use crate::components::ui::audio_player::{
    AudioPlayer, MediaClock, MediaControls, MediaOptions, PlayButton, use_media_player,
};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::switch::Switch;
use crate::components::ui::waveform::{Waveform, sketched_samples};
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::use_id;

const DURATION: f64 = 96_000.0;

const BAR_COUNT: usize = 80;

const SEED: f64 = 11.0;

const ROUGH_LEVEL: f64 = 0.55;

// 3.2 dB under full volume.
const QUIETER: f64 = 69.0;

const ROOT: &str = "w-full max-w-xl p-4";

const MIX: &str =
    "flex items-center gap-3 rounded-lg p-2 transition-[background-color,color] duration-200";

const HEARD_MIX: &str = "bg-foreground/[0.04]";

const SILENT_MIX: &str = "text-muted-foreground [&>[role=slider]]:opacity-50";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mix {
    Before,
    After,
}

impl Mix {
    fn id(self) -> &'static str {
        match self {
            Self::Before => "before",
            Self::After => "after",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Before => "Before",
            Self::After => "After",
        }
    }

    fn sound(self) -> &'static str {
        match self {
            Self::Before => "/audio/paper-lanterns-before.m4a",
            Self::After => "/audio/paper-lanterns-after.m4a",
        }
    }

    fn from_id(id: &str) -> Self {
        if id == "after" {
            return Self::After;
        }
        Self::Before
    }
}

const MIXES: [Mix; 2] = [Mix::Before, Mix::After];

fn options_of(mix: Mix) -> MediaOptions {
    MediaOptions::source(mix.sound()).or_silent(DURATION)
}

fn volume_of(mix: Mix, is_matched: bool) -> f64 {
    let is_quieter = mix == Mix::Before && !is_matched;
    if is_quieter {
        return QUIETER;
    }
    100.0
}

fn segments() -> Vec<Segment> {
    MIXES
        .into_iter()
        .map(|mix| Segment::new(mix.id(), mix.label()))
        .collect()
}

fn samples_of(mix: Mix, is_matched: bool) -> Vec<f64> {
    let samples = sketched_samples(BAR_COUNT, SEED);
    if mix == Mix::After {
        return samples;
    }
    if is_matched {
        return samples.into_iter().map(f64::sqrt).collect();
    }
    let quieter = samples.into_iter().map(|sample| sample * ROUGH_LEVEL);
    quieter.collect()
}

fn mix_class_of(is_heard: bool) -> &'static str {
    if is_heard {
        return HEARD_MIX;
    }
    SILENT_MIX
}

fn level_words_of(is_matched: bool) -> &'static str {
    if is_matched {
        return "Both mixes play at the same loudness";
    }
    "After plays 3.2 dB louder"
}

#[component]
pub fn AudioPlayer09() -> impl IntoView {
    let player = use_media_player(options_of(Mix::Before));
    let switch_id = use_id();
    let heard = RwSignal::new(Mix::Before);
    let is_matched = RwSignal::new(true);
    let choose = move |mix: Mix| {
        let was_playing = player.is_playing.get_untracked();
        let position = player.position.get_untracked();
        heard.set(mix);
        if !was_playing {
            player.pause();
        }
        player.load(options_of(mix).starting_at(position));
        player.set_volume(volume_of(mix, is_matched.get_untracked()));
    };
    let match_loudness = move |next: bool| {
        is_matched.set(next);
        player.set_volume(volume_of(heard.get_untracked(), next));
    };
    let heard_id = Signal::derive(move || heard.get().id().to_string());
    let row = move |mix: Mix| {
        let samples = Signal::derive(move || samples_of(mix, is_matched.get()));
        view! {
            <div class=move || cn(&[MIX, mix_class_of(heard.get() == mix)])>
                <span class="w-11 shrink-0 text-xs font-medium">{mix.label()}</span>
                <Waveform
                    samples=samples
                    position=player.position
                    duration=player.duration
                    on_seek=move |target: f64| player.seek(target)
                    label=format!("Seek in the {} mix", mix.id())
                />
            </div>
        }
    };
    let rows = MIXES.into_iter().map(row).collect_view();
    view! {
        <div class=cn(&[CARD, ROOT])>
            <AudioPlayer
                player=player
                label="Compare two mixes of Paper lanterns"
                class="rounded-lg"
            >
                <MediaControls class="flex flex-col gap-3">
                    <div class="flex flex-wrap items-center gap-3">
                        <PlayButton player=player />
                        <div class="min-w-0 flex-1">
                            <h3 class="truncate text-sm font-medium">"Paper lanterns"</h3>
                            <MediaClock player=player />
                        </div>
                        <Segments
                            value=heard_id
                            segments=segments()
                            on_value_change=move |id: String| choose(Mix::from_id(&id))
                            label="Mix you hear"
                        />
                    </div>
                    {rows}
                </MediaControls>
            </AudioPlayer>
            <div class="mt-3 flex items-center gap-3 px-2">
                <label r#for=switch_id.clone() class="min-w-0 flex-1">
                    <span class="block text-[13px] font-medium">"Match loudness"</span>
                    <span class="text-muted-foreground block text-xs">
                        {move || level_words_of(is_matched.get())}
                    </span>
                </label>
                <Switch
                    id=switch_id
                    checked=is_matched
                    on_checked_change=match_loudness
                />
            </div>
        </div>
    }
}
