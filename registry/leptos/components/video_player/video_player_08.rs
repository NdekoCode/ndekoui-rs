use super::parts::control_row::CARD;
use super::parts::scene::{Scene, SceneKind};
use crate::components::ui::audio_player::{
    MediaClock, MediaOptions, MediaSeekBar, PlayButton, use_media_player,
};
use crate::components::ui::button::ButtonVariant;
use crate::components::ui::media_scrubber::{presence_mark_of, use_scrub};
use crate::components::ui::video_player::{VideoPlayer, VideoStage};
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ArrowLeftRightIcon;

const DURATION: f64 = 52_000.0;

const STEP: f64 = 0.05;

const ROOT: &str = "w-full max-w-2xl p-3";

const CUT: &str = "absolute inset-0";

const EARLY_LOOK: &str = "saturate-50 contrast-75 brightness-110";

const DIVIDER: &str =
    "group/divider absolute inset-0 z-10 cursor-ew-resize touch-none outline-none select-none";

const LINE: &str = "pointer-events-none absolute inset-y-0 w-0.5 -translate-x-1/2 bg-white shadow-[0_0_4px_rgb(0_0_0/0.4)]";

const GRIP: &str = "absolute top-1/2 left-1/2 flex size-8 -translate-x-1/2 -translate-y-1/2 items-center justify-center rounded-full bg-white text-black shadow-[0_1px_4px_rgb(0_0_0/0.3)] transition-[scale] duration-150 ease-(--ease-out-strong) group-focus-visible/divider:ring-[3px] group-focus-visible/divider:ring-ring/50 group-data-dragging/divider:scale-110 motion-reduce:transition-none [&_svg]:size-4";

const NAME: &str = "pointer-events-none absolute top-3 rounded-md bg-black/60 px-2 py-0.5 text-xs font-medium text-white transition-opacity duration-150";

fn moved_share_of(key: &str, share: f64) -> Option<f64> {
    let target = match key {
        "ArrowLeft" | "ArrowDown" => share - STEP,
        "ArrowRight" | "ArrowUp" => share + STEP,
        "Home" => 0.0,
        "End" => 1.0,
        _ => return None,
    };
    let bounded = target.clamp(0.0, 1.0);
    Some(bounded)
}

fn percent_of(share: f64) -> f64 {
    let percent = share * 100.0;
    percent.round()
}

fn clip_style_of(share: f64) -> String {
    let hidden = (1.0 - share) * 100.0;
    format!("clip-path:inset(0 {hidden}% 0 0)")
}

fn line_style_of(share: f64) -> String {
    let left = share * 100.0;
    format!("left:{left}%")
}

fn name_tone_of(is_visible: bool) -> &'static str {
    if is_visible {
        return "opacity-100";
    }
    "opacity-0"
}

fn split_words_of(share: f64) -> String {
    let percent = percent_of(share);
    format!("{percent}% first cut")
}

#[component]
pub fn VideoPlayer08() -> impl IntoView {
    let player = use_media_player(MediaOptions::simulated(DURATION));
    let share = RwSignal::new(0.5_f64);
    let set_share = Callback::new(move |next: f64| share.set(next));
    let scrub = use_scrub(set_share);
    let press_key = move |event: leptos::ev::KeyboardEvent| {
        let key = event.key();
        let Some(next) = moved_share_of(&key, share.get_untracked()) else {
            return;
        };
        event.prevent_default();
        event.stop_propagation();
        share.set(next);
    };
    let has_first = move || share.get() > 0.2;
    let has_final = move || share.get() < 0.8;
    view! {
        <div class=cn(&[CARD, ROOT])>
            <VideoPlayer player=player label="Compare two cuts" class="rounded-lg">
                <VideoStage player=player shows_play=false>
                    <div class=CUT>
                        <Scene kind=SceneKind::Coast time=player.position />
                    </div>
                    <div class=CUT style=move || clip_style_of(share.get())>
                        <Scene kind=SceneKind::Coast time=player.position class=EARLY_LOOK />
                    </div>
                </VideoStage>
                <div
                    role="slider"
                    tabindex="0"
                    aria-label="Divider between the two cuts"
                    aria-valuemin="0"
                    aria-valuemax="100"
                    aria-valuenow=move || percent_of(share.get()).to_string()
                    aria-valuetext=move || split_words_of(share.get())
                    data-dragging=move || presence_mark_of(scrub.is_dragging())
                    class=DIVIDER
                    on:pointerdown=move |event| scrub.press(&event)
                    on:pointermove=move |event| scrub.follow(&event)
                    on:pointerup=move |event| scrub.release(&event)
                    on:pointercancel=move |event| scrub.release(&event)
                    on:pointerleave=move |event| scrub.leave(&event)
                    on:keydown=press_key
                >
                    <span class=move || cn(&[NAME, "start-3", name_tone_of(has_first())])>
                        "First cut"
                    </span>
                    <span class=move || cn(&[NAME, "end-3", name_tone_of(has_final())])>
                        "Final cut"
                    </span>
                    <span class=LINE style=move || line_style_of(share.get())>
                        <span class=GRIP>
                            <ArrowLeftRightIcon />
                        </span>
                    </span>
                </div>
            </VideoPlayer>
            <div class="flex items-center gap-2 pt-2">
                <PlayButton player=player variant=ButtonVariant::Ghost />
                <MediaSeekBar player=player label="Seek in both cuts" />
                <MediaClock player=player />
            </div>
        </div>
    }
}
