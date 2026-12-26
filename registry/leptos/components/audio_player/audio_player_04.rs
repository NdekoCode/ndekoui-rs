use super::parts::cover_art::CoverArt;
use super::parts::playlist::{Transport, use_playlist};
use super::parts::track_row::TrackRow;
use super::parts::tracks::{CARD, TRACKS, Track, TrackLabel};
use crate::components::ui::audio_player::{
    AudioPlayer, ClockReading, MediaClock, MediaControls, MediaSeekBar, PlayButton, VolumeControl,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::media_scrubber::share_of;
use leptos::ev;
use leptos::html::{Button as ButtonElement, Div};
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronDownIcon, ChevronUpIcon};

const ROOT: &str = "relative h-[27rem] w-full max-w-sm overflow-hidden";

const LIST: &str = "h-full overflow-y-auto p-2 pb-20";

const DOCK: &str = "surface-raised absolute inset-x-2 bottom-2 overflow-hidden rounded-lg transition-[opacity,translate] duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const DOCK_AWAY: &str = "translate-y-2 opacity-0";

const DOCK_BUTTON: &str = "focus-visible:ring-ring/25 flex min-w-0 flex-1 items-center gap-2.5 rounded-md outline-none focus-visible:ring-[3px]";

const PROGRESS: &str = "bg-primary absolute inset-x-0 bottom-0 h-0.5 origin-left";

const SHEET: &str = "bg-card outline-none absolute inset-0 flex flex-col gap-4 p-4 transition-[translate,opacity] duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const SHEET_AWAY: &str = "translate-y-full opacity-0";

fn class_when(is_away: bool, away: &'static str) -> &'static str {
    if is_away {
        return away;
    }
    ""
}

fn progress_style_of(position: f64, duration: f64) -> String {
    let share = share_of(position, duration);
    format!("transform:scaleX({share})")
}

#[component]
pub fn AudioPlayer04() -> impl IntoView {
    let playlist = use_playlist(&TRACKS, TRACKS[1]);
    let player = playlist.player;
    let track = playlist.current;
    let cover = Signal::derive(move || track.get().cover);
    let is_open = RwSignal::new(false);
    let opener = NodeRef::<ButtonElement>::new();
    let sheet = NodeRef::<Div>::new();
    let move_focus = move || {
        if is_open.get_untracked() {
            let sheet = sheet.get_untracked();
            let _ = sheet.map(|sheet| sheet.focus());
            return;
        }
        let opener = opener.get_untracked();
        let _ = opener.map(|opener| opener.focus());
    };
    Effect::new(move |was_open: Option<bool>| {
        let is_open = is_open.get();
        let has_changed = was_open.is_some_and(|was_open| was_open != is_open);
        if has_changed {
            request_animation_frame(move_focus);
        }
        is_open
    });
    let close_on_escape = move |event: ev::KeyboardEvent| {
        if event.key() == "Escape" {
            is_open.set(false);
        }
    };
    let progress = move || progress_style_of(player.position(), player.duration());
    let open_label = move || format!("Open the player, {}", track.get().title);
    let seek_label = Signal::derive(move || format!("Seek in {}", track.get().title));
    let row = move |(index, track): (usize, Track)| {
        view! {
            <li>
                <TrackRow playlist=playlist track=track number=index + 1 />
            </li>
        }
    };
    let rows = TRACKS.into_iter().enumerate().map(row).collect_view();
    view! {
        <AudioPlayer player=player label="Evening list" class=cn(&[CARD, ROOT])>
            <MediaControls class="h-full">
                <div class=LIST inert=move || is_open.get()>
                    <h3 class="px-2 py-2 text-sm font-medium">"Evening list"</h3>
                    <ol class="flex flex-col gap-0.5">{rows}</ol>
                </div>
                <div
                    class=move || cn(&[DOCK, class_when(is_open.get(), DOCK_AWAY)])
                    inert=move || is_open.get()
                >
                    <div class="flex items-center gap-2 p-2">
                        <button
                            node_ref=opener
                            type="button"
                            class=DOCK_BUTTON
                            aria-label=open_label
                            aria-expanded=move || is_open.get().to_string()
                            on:click=move |_| is_open.set(true)
                        >
                            <CoverArt cover=cover class="size-9" />
                            <TrackLabel track=track class="flex-1" />
                            <ChevronUpIcon class="text-muted-foreground size-4 shrink-0" />
                        </button>
                        <PlayButton player=player variant=ButtonVariant::Ghost />
                    </div>
                    <span class=PROGRESS style=progress></span>
                </div>
                <div
                    class=move || cn(&[SHEET, class_when(!is_open.get(), SHEET_AWAY)])
                    inert=move || !is_open.get()
                    node_ref=sheet
                    tabindex="-1"
                    on:keydown=close_on_escape
                >
                    <div class="flex items-center justify-between">
                        <p class="text-muted-foreground text-xs">"Evening list"</p>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Icon
                            on_click=move |_: ev::MouseEvent| is_open.set(false)
                            attr:aria-label="Close the player"
                            attr:title="Close the player"
                        >
                            <ChevronDownIcon />
                        </Button>
                    </div>
                    <CoverArt cover=cover class="mx-auto w-44 rounded-lg" />
                    <TrackLabel track=track class="text-center" />
                    <div>
                        <MediaSeekBar player=player label=seek_label />
                        <div class="flex justify-between">
                            <MediaClock player=player reading=ClockReading::Elapsed />
                            <MediaClock player=player reading=ClockReading::Remaining />
                        </div>
                    </div>
                    <div class="flex items-center justify-between">
                        <Transport playlist=playlist />
                        <VolumeControl player=player />
                    </div>
                </div>
            </MediaControls>
        </AudioPlayer>
    }
}
