use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::parts::models::{
    CHATGPT, CLAUDE, COMMAND, DEEPSEEK, GEMINI, GROK, LLAMA, MISTRAL, QWEN, SONAR, SceneModel,
};
use super::parts::use_scene_play::use_scene_play;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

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
fn ModelChip(model: SceneModel) -> impl IntoView {
    view! {
        <span class=CHIP_CLASS>
            <BrandTile brand=model.brand size=BrandTileSize::Lg class="rounded-full" />
            {model.name}
        </span>
    }
}

/// One row of chips that scrolls round without a seam: the second row and
/// every other one after it runs the other way.
#[component]
fn ModelRow(row: &'static [SceneModel], row_index: usize) -> impl IntoView {
    let duration = duration_of(row_index);
    let style = format!("--marquee-gap:{CHIP_GAP_PX}px;--marquee-duration:{duration}s");
    let row_class = cn(&[ROW_CLASS, "py-1", HELD]);
    let is_reversed = is_odd_row(row_index);
    let reverse = class_when(is_reversed, REVERSE_CLASS);
    let track_class = cn(&[TRACK_CLASS, reverse, PAUSE_CLASS]);
    let copies = (0..COPY_COUNT)
        .map(|index| {
            let is_repeated = index > 0;
            let chips = row
                .iter()
                .map(|model| view! { <ModelChip model=*model /> })
                .collect_view();
            view! {
                <div
                    aria-hidden=hidden_from_readers_of(is_repeated)
                    inert=is_repeated
                    class=copy_class_of(is_repeated)
                >
                    {chips}
                </div>
            }
        })
        .collect_view();
    view! {
        <div style=style class=row_class>
            <div class=track_class>{copies}</div>
        </div>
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
    #[prop(default = "Models")]
    label: &'static str,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let play = use_scene_play::<Div>();
    let is_playing = play.is_playing;
    let is_held = move || {
        let held = !is_playing.get();
        held.to_string()
    };
    let reel_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[REEL_CLASS, &caller_class])
    };
    let row_views = rows
        .iter()
        .enumerate()
        .map(|(row_index, row)| view! { <ModelRow row=row row_index=row_index /> })
        .collect_view();
    view! {
        <div
            node_ref=play.node_ref
            role="group"
            aria-label=format!("{label}, a moving list that holds still while it has the focus")
            tabindex="0"
            data-held=is_held
            class=reel_class
        >
            {row_views}
        </div>
    }
}

const FIRST_ROW: [SceneModel; 5] = [CLAUDE, CHATGPT, GEMINI, MISTRAL, DEEPSEEK];

const SECOND_ROW: [SceneModel; 5] = [LLAMA, GROK, QWEN, COMMAND, SONAR];

const ROWS: [&[SceneModel]; 2] = [&FIRST_ROW, &SECOND_ROW];

/// Two rows of model chips drifting past each other.
#[component]
pub fn Illustration02() -> impl IntoView {
    view! { <ModelReel rows=&ROWS /> }
}
