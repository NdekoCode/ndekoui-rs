//! The wall of pictures of ndekoui's In View page, as
//! `app/docs/in-view/in-view-images-grid.tsx` draws it: the tiles come into
//! view one after the other.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CompassIcon, FeatherIcon, Icon, IconProps, ImageIcon, MoonIcon, SunIcon,
};
use ndekoui_dioxus::motion::{InViewOptions, Reveal, Target, use_reveal};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::core::in_view::{InView, InViewState};

/// How long each tile waits after the one before it, in seconds.
const STAGGER: f64 = 0.09;

/// The colours of a tile and of its icon.
struct Tone {
    tile: &'static str,
    gem: &'static str,
}

const TONES: [Tone; 5] = [
    Tone {
        tile: "bg-primary/10",
        gem: "[--gem:var(--primary)]",
    },
    Tone {
        tile: "bg-success/10",
        gem: "[--gem:var(--success)]",
    },
    Tone {
        tile: "bg-warning/10",
        gem: "[--gem:var(--warning)]",
    },
    Tone {
        tile: "bg-info/10",
        gem: "[--gem:var(--info)]",
    },
    Tone {
        tile: "bg-foreground/[0.04]",
        gem: "[--gem:var(--muted-foreground)]",
    },
];

struct Shot {
    label: &'static str,
    icon: Icon,
    ratio: &'static str,
}

const SHOTS: [Shot; 10] = [
    Shot {
        label: "Shoreline",
        icon: SunIcon,
        ratio: "aspect-[3/4]",
    },
    Shot {
        label: "Ceramics",
        icon: ImageIcon,
        ratio: "aspect-square",
    },
    Shot {
        label: "Night ferry",
        icon: MoonIcon,
        ratio: "aspect-[4/5]",
    },
    Shot {
        label: "Orchard",
        icon: FeatherIcon,
        ratio: "aspect-[3/2]",
    },
    Shot {
        label: "Old map",
        icon: CompassIcon,
        ratio: "aspect-[3/4]",
    },
    Shot {
        label: "Studio wall",
        icon: ImageIcon,
        ratio: "aspect-[3/2]",
    },
    Shot {
        label: "Market day",
        icon: SunIcon,
        ratio: "aspect-square",
    },
    Shot {
        label: "Window light",
        icon: MoonIcon,
        ratio: "aspect-[4/5]",
    },
    Shot {
        label: "Paper cuts",
        icon: FeatherIcon,
        ratio: "aspect-[3/4]",
    },
    Shot {
        label: "Harbour",
        icon: CompassIcon,
        ratio: "aspect-square",
    },
];

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const LIT: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const BLURRED: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.8),
    blur: Some(10.0),
    ..Target::NONE
};

const SHARP: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

fn tile_reveal_of(delay: f64, should_reduce_motion: bool) -> Reveal {
    if should_reduce_motion {
        return Reveal {
            hidden: FADED,
            visible: LIT,
            transition: None,
            delay,
            skips_movement: true,
        };
    }
    Reveal {
        hidden: BLURRED,
        visible: SHARP,
        transition: None,
        delay,
        skips_movement: false,
    }
}

/// The tile of one shot, which moves with the `InView` around it.
#[component]
fn ShotTile(index: usize) -> Element {
    let shot = &SHOTS[index];
    let state = use_context::<InViewState>();
    let should_reduce_motion = use_prefers_reduced_motion();
    let delay = index as f64 * STAGGER;
    let reveal = tile_reveal_of(delay, should_reduce_motion());
    let style = use_reveal(&reveal, state.is_visible());
    let tone_index = index % TONES.len();
    let tone = &TONES[tone_index];
    let tile_class = cn(&[
        "flex w-full flex-col justify-between rounded-lg p-3",
        shot.ratio,
        tone.tile,
    ]);
    let gem_class = cn(&[
        "gem-plate grid size-8 place-items-center rounded-md",
        tone.gem,
    ]);
    let icon_props = IconProps {
        class: Some("size-4".to_string()),
        ..Default::default()
    };

    rsx! {
        div {
            style,
            class: "mb-4",
            div {
                class: tile_class,
                span {
                    class: gem_class,
                    {(shot.icon)(icon_props)}
                }
                span {
                    class: "text-foreground text-[13px] font-medium",
                    {shot.label}
                }
            }
        }
    }
}

#[component]
pub fn InViewImagesGrid() -> Element {
    let view_options = InViewOptions {
        once: true,
        margin: Some("0px 0px -250px 0px"),
        ..InViewOptions::default()
    };
    let places = 0..SHOTS.len();
    let tiles = places.map(|index| {
        rsx! {
            ShotTile {
                key: "{index}",
                index,
            }
        }
    });

    rsx! {
        div {
            class: "h-full w-full overflow-auto",
            div {
                class: "text-muted-foreground mb-20 py-12 text-center text-[13px]",
                "Scroll down"
            }
            div {
                class: "flex h-[1200px] items-end justify-center pb-12",
                InView {
                    view_options,
                    div {
                        class: "columns-2 gap-4 px-8 sm:columns-3",
                        {tiles}
                    }
                }
            }
        }
    }
}
