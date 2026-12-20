use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use self::parts::models::{
    CHATGPT, CLAUDE, COMMAND, DEEPSEEK, GEMINI, GROK, LLAMA, MISTRAL, QWEN, SONAR, SceneModel,
};
use self::parts::use_scene_play::use_scene_play;
use crate::components::brand_tile::{BrandTile, BrandTileSize};

const FIRST_ROW_SECONDS: u32 = 46;

/// Each row runs a little slower than the one above it, so the rows drift
/// apart instead of moving as one block.
const ROW_SLOWDOWN_SECONDS: u32 = 8;

const CHIP_GAP_PX: u32 = 10;

/// Each row lays its chips out this many times, so the loop has no seam.
const COPY_COUNT: usize = 4;

/// Holds every row while the reel has the pointer, the keyboard focus, or
/// is off screen.
const HELD: &str = "group-hover/reel:*:[animation-play-state:paused] group-focus-visible/reel:*:[animation-play-state:paused] group-data-[held=true]/reel:*:[animation-play-state:paused]";

const REEL_CLASS: &str = "group/reel focus-visible:ring-ring focus-visible:ring-offset-background flex w-full max-w-[34rem] flex-col gap-1 rounded-xl outline-none focus-visible:ring-2 focus-visible:ring-offset-2";

const ROW_CLASS: &str =
    "group/marquee flex overflow-hidden mask-x-from-85% motion-reduce:mask-none";

const TRACK_CLASS: &str = "flex w-max motion-safe:animate-marquee motion-reduce:w-full";

const REVERSE_CLASS: &str = "[animation-direction:reverse]!";

const PAUSE_CLASS: &str = "group-hover/marquee:[animation-play-state:paused] group-focus-within/marquee:[animation-play-state:paused]";

const COPY_CLASS: &str = "flex shrink-0 gap-(--marquee-gap) items-center pr-(--marquee-gap)";

const REPEATED_COPY_CLASS: &str = "motion-reduce:hidden";

/// Under reduced motion the first copy wraps into a still, centred row.
const FIRST_COPY_CLASS: &str =
    "motion-reduce:w-full motion-reduce:flex-wrap motion-reduce:justify-center motion-reduce:pr-0";

const CHIP_CLASS: &str = "bg-card hairline-ring ring-border flex h-9 shrink-0 items-center gap-2 rounded-full ps-1 pe-3.5 text-[13px] font-medium shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn duration_of(row_index: usize) -> u32 {
    let row = row_index as u32;
    let slowdown = row * ROW_SLOWDOWN_SECONDS;
    FIRST_ROW_SECONDS + slowdown
}

fn is_odd_row(row_index: usize) -> bool {
    row_index % 2 == 1
}

/// `class` when `is_set`, else nothing.
fn class_when(is_set: bool, class: &'static str) -> &'static str {
    if is_set {
        return class;
    }
    ""
}

fn copy_class_of(is_repeated: bool) -> String {
    let repeated = class_when(is_repeated, REPEATED_COPY_CLASS);
    let first = class_when(!is_repeated, FIRST_COPY_CLASS);
    cn(&[COPY_CLASS, repeated, first])
}

fn hidden_from_readers_of(is_repeated: bool) -> Option<&'static str> {
    if is_repeated {
        return Some("true");
    }
    None
}

#[component]
fn ModelChip(model: SceneModel) -> Element {
    rsx! {
        span { class: CHIP_CLASS,
            BrandTile {
                brand: model.brand,
                size: BrandTileSize::Lg,
                class: "rounded-full",
            }
            "{model.name}"
        }
    }
}

/// One row of chips that scrolls round without a seam: the second row and
/// every other one after it runs the other way.
#[component]
fn ModelRow(row: &'static [SceneModel], row_index: usize) -> Element {
    let duration = duration_of(row_index);
    let row_class = cn(&[ROW_CLASS, "py-1", HELD]);
    let is_reversed = is_odd_row(row_index);
    let reverse = class_when(is_reversed, REVERSE_CLASS);
    let track_class = cn(&[TRACK_CLASS, reverse, PAUSE_CLASS]);
    rsx! {
        div {
            style: "--marquee-gap:{CHIP_GAP_PX}px;--marquee-duration:{duration}s",
            class: row_class,
            div { class: track_class,
                for index in 0..COPY_COUNT {
                    div {
                        key: "{index}",
                        aria_hidden: hidden_from_readers_of(index > 0),
                        inert: index > 0,
                        class: copy_class_of(index > 0),
                        for model in row.iter() {
                            ModelChip { key: "{model.id}", model: *model }
                        }
                    }
                }
            }
        }
    }
}

/// Rows of model chips that scroll at their own pace, every other row the
/// other way. The reel holds under the pointer, with the keyboard focus,
/// off screen and in a hidden tab, and under reduced motion each row
/// wraps into a still line.
#[component]
fn ModelReel(
    rows: &'static [&'static [SceneModel]],
    /// What a screen reader calls the reel.
    #[props(default = "Models")]
    label: &'static str,
    #[props(into)] class: Option<String>,
) -> Element {
    let play = use_scene_play();
    let is_held = !play.is_playing;
    let caller_class = class.unwrap_or_default();
    let reel_class = cn(&[REEL_CLASS, &caller_class]);
    rsx! {
        div {
            role: "group",
            aria_label: "{label}, a moving list that holds still while it has the focus",
            tabindex: "0",
            "data-held": is_held.to_string(),
            class: reel_class,
            "data-ndekoui-scene-play": play.mark(),
            onmounted: move |event| play.on_mounted(event),
            for (row_index, row) in rows.iter().enumerate() {
                ModelRow { key: "{row_index}", row: *row, row_index }
            }
        }
    }
}

const FIRST_ROW: [SceneModel; 5] = [CLAUDE, CHATGPT, GEMINI, MISTRAL, DEEPSEEK];

const SECOND_ROW: [SceneModel; 5] = [LLAMA, GROK, QWEN, COMMAND, SONAR];

const ROWS: [&[SceneModel]; 2] = [&FIRST_ROW, &SECOND_ROW];

/// Two rows of model chips drifting past each other.
#[component]
pub fn Illustration02() -> Element {
    rsx! {
        ModelReel { rows: &ROWS }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
