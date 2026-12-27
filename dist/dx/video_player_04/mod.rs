use self::parts::control_row::{CARD, ControlRow};
use self::parts::scene::{Scene, SceneKind};
use crate::components::media_clock::format_clock;
use crate::components::audio_player::{
    MediaOptions, MediaSeekBar, PlayButton, use_media_player,
};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::video_player::{VideoControls, VideoPlayer, VideoStage};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{LayoutIcon, PanelRightIcon, PictureInPictureIcon};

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
pub fn VideoPlayer04() -> Element {
    let player = use_media_player(options_of(CLIPS[0]));
    let mut clip = use_signal(|| CLIPS[0]);
    let mut layout = use_signal(|| Layout::Beside);
    let is_corner = layout() == Layout::Corner;
    let mut pick = move |next: Clip| {
        clip.set(next);
        player.load(options_of(next));
        player.play();
    };
    rsx! {
        div { class: cn(&[CARD, ROOT]),
            div { class: cn(&[GRID, grid_class_of(layout())]),
                div { class: "min-w-0",
                    div { class: SEAT,
                        if is_corner {
                            div { class: AWAY,
                                "Playing in the corner"
                                Button {
                                    r#type: "button",
                                    variant: ButtonVariant::Outline,
                                    onclick: move |_| layout.set(Layout::Beside),
                                    "Bring the video back"
                                }
                            }
                        }
                        VideoPlayer {
                            player,
                            label: clip().title,
                            class: video_class_of(layout()),
                            VideoStage { player, shows_play: !is_corner,
                                Scene { kind: clip().scene, time: player.position() }
                            }
                            VideoControls { player,
                                MediaSeekBar { player, label: "Seek in {clip().title}" }
                                if is_corner {
                                    PlayButton { player, variant: ButtonVariant::Ghost }
                                } else {
                                    ControlRow { player,
                                        Button {
                                            r#type: "button",
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::Icon,
                                            "aria-label": "Play in the corner",
                                            title: "Play in the corner",
                                            onclick: move |_| layout.set(Layout::Corner),
                                            PictureInPictureIcon {}
                                        }
                                        Button {
                                            r#type: "button",
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::Icon,
                                            class: "@max-md:hidden",
                                            "aria-label": theatre_label_of(layout()),
                                            title: theatre_label_of(layout()),
                                            onclick: move |_| layout.set(toggled_theatre_of(layout())),
                                            if layout() == Layout::Theatre {
                                                PanelRightIcon {}
                                            } else {
                                                LayoutIcon {}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    h3 { class: "mt-3 truncate text-sm font-medium", {clip().title} }
                    p { class: "text-muted-foreground text-xs", {clip().maker} }
                }
                ol { class: "flex flex-col gap-1", "aria-label": "More videos",
                    for option in CLIPS {
                        li { key: "{option.title}",
                            button {
                                r#type: "button",
                                class: cn(&[ROW, row_class_of(option == clip())]),
                                "aria-current": (option == clip()).then_some("true"),
                                onclick: move |_| pick(option),
                                span { class: THUMB,
                                    Scene { kind: option.scene, time: 0.0 }
                                }
                                span { class: "min-w-0",
                                    span { class: "line-clamp-2 text-[13px] font-medium", "{option.title}" }
                                    span { class: "text-muted-foreground text-xs tabular-nums",
                                        {format_clock(option.duration)}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
