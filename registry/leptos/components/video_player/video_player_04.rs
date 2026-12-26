use super::parts::control_row::{CARD, ControlRow};
use super::parts::scene::{Scene, SceneKind};
use crate::components::lib::media_clock::format_clock;
use crate::components::ui::audio_player::{
    MediaOptions, MediaSeekBar, PlayButton, use_media_player,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::video_player::{VideoControls, VideoPlayer, VideoStage};
use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{LayoutIcon, PanelRightIcon, PictureInPictureIcon};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Layout {
    Beside,
    Theatre,
    Corner,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Clip {
    title: &'static str,
    maker: &'static str,
    duration: f64,
    scene: SceneKind,
}

const CLIPS: [Clip; 3] = [
    Clip {
        title: "Last tram to the harbour",
        maker: "Field Notes",
        duration: 134_000.0,
        scene: SceneKind::City,
    },
    Clip {
        title: "A morning with the boats",
        maker: "Field Notes",
        duration: 98_000.0,
        scene: SceneKind::Coast,
    },
    Clip {
        title: "Above the orchards",
        maker: "Ines Okafor",
        duration: 76_000.0,
        scene: SceneKind::Balloon,
    },
];

const ROOT: &str = "@container relative w-full max-w-4xl overflow-hidden p-3";

const GRID: &str = "grid gap-3";

const BESIDE_GRID: &str = "@2xl:grid-cols-[minmax(0,1fr)_15rem]";

const SEAT: &str = "bg-foreground/[0.04] aspect-video rounded-lg";

const CORNER_VIDEO: &str =
    "absolute end-3 bottom-3 z-20 w-52 rounded-lg shadow-[0_8px_24px_rgb(0_0_0/0.24)]";

const SEATED_VIDEO: &str = "rounded-lg";

const AWAY: &str =
    "text-muted-foreground flex h-full flex-col items-center justify-center gap-2 text-[13px]";

const ROW: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.04] flex w-full items-center gap-2.5 rounded-lg p-1.5 text-start transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const CURRENT_ROW: &str = "bg-primary/10 hover:bg-primary/10";

const THUMB: &str =
    "hairline-ring ring-foreground/10 block aspect-video w-20 shrink-0 overflow-hidden rounded-sm";

fn grid_class_of(layout: Layout) -> &'static str {
    match layout {
        Layout::Theatre => "",
        _ => BESIDE_GRID,
    }
}

fn video_class_of(layout: Layout) -> &'static str {
    match layout {
        Layout::Corner => CORNER_VIDEO,
        _ => SEATED_VIDEO,
    }
}

fn row_class_of(is_current: bool) -> &'static str {
    if is_current {
        return CURRENT_ROW;
    }
    ""
}

fn theatre_label_of(layout: Layout) -> &'static str {
    match layout {
        Layout::Theatre => "Leave theatre view",
        _ => "Theatre view",
    }
}

fn toggled_theatre_of(layout: Layout) -> Layout {
    match layout {
        Layout::Theatre => Layout::Beside,
        _ => Layout::Theatre,
    }
}

fn options_of(clip: Clip) -> MediaOptions {
    MediaOptions::simulated(clip.duration)
}

#[component]
pub fn VideoPlayer04() -> impl IntoView {
    let player = use_media_player(options_of(CLIPS[0]));
    let clip = RwSignal::new(CLIPS[0]);
    let layout = RwSignal::new(Layout::Beside);
    let is_corner = Memo::new(move |_| layout.get() == Layout::Corner);
    let is_theatre = Memo::new(move |_| layout.get() == Layout::Theatre);
    let shows_play = Signal::derive(move || !is_corner.get());
    let pick = move |next: Clip| {
        clip.set(next);
        player.load(options_of(next));
        player.play();
    };
    let label = Signal::derive(move || clip.get().title.to_string());
    let seek_label = Signal::derive(move || format!("Seek in {}", clip.get().title));
    let scene = Signal::derive(move || clip.get().scene);
    let video_class = Signal::derive(move || video_class_of(layout.get()).to_string());
    let theatre_label = move || theatre_label_of(layout.get());
    let theatre_glyph = move || {
        if is_theatre.get() {
            return view! { <PanelRightIcon /> }.into_any();
        }
        view! { <LayoutIcon /> }.into_any()
    };
    let controls = move || {
        if is_corner.get() {
            return view! { <PlayButton player=player variant=ButtonVariant::Ghost /> }.into_any();
        }
        view! {
            <ControlRow player=player>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    on_click=move |_: ev::MouseEvent| layout.set(Layout::Corner)
                    attr:aria-label="Play in the corner"
                    attr:title="Play in the corner"
                >
                    <PictureInPictureIcon />
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    class="@max-md:hidden"
                    on_click=move |_: ev::MouseEvent| layout.update(|layout| *layout = toggled_theatre_of(*layout))
                    attr:aria-label=theatre_label
                    attr:title=theatre_label
                >
                    {theatre_glyph}
                </Button>
            </ControlRow>
        }
        .into_any()
    };
    let row = move |option: Clip| {
        let is_current = move || option == clip.get();
        view! {
            <li>
                <button
                    type="button"
                    class=move || cn(&[ROW, row_class_of(is_current())])
                    aria-current=move || is_current().then_some("true")
                    on:click=move |_| pick(option)
                >
                    <span class=THUMB>
                        <Scene kind=option.scene time=0.0 />
                    </span>
                    <span class="min-w-0">
                        <span class="line-clamp-2 text-[13px] font-medium">{option.title}</span>
                        <span class="text-muted-foreground text-xs tabular-nums">
                            {format_clock(option.duration)}
                        </span>
                    </span>
                </button>
            </li>
        }
    };
    let rows = CLIPS.into_iter().map(row).collect_view();
    view! {
        <div class=cn(&[CARD, ROOT])>
            <div class=move || cn(&[GRID, grid_class_of(layout.get())])>
                <div class="min-w-0">
                    <div class=SEAT>
                        <Show when=move || is_corner.get()>
                            <div class=AWAY>
                                "Playing in the corner"
                                <Button
                                    r#type="button"
                                    variant=ButtonVariant::Outline
                                    on_click=move |_: ev::MouseEvent| layout.set(Layout::Beside)
                                >
                                    "Bring the video back"
                                </Button>
                            </div>
                        </Show>
                        <VideoPlayer player=player label=label class=video_class>
                            <VideoStage player=player shows_play=shows_play>
                                <Scene kind=scene time=player.position />
                            </VideoStage>
                            <VideoControls player=player>
                                <MediaSeekBar player=player label=seek_label />
                                {controls}
                            </VideoControls>
                        </VideoPlayer>
                    </div>
                    <h3 class="mt-3 truncate text-sm font-medium">{move || clip.get().title}</h3>
                    <p class="text-muted-foreground text-xs">{move || clip.get().maker}</p>
                </div>
                <ol class="flex flex-col gap-1" aria-label="More videos">
                    {rows}
                </ol>
            </div>
        </div>
    }
}
