//! One giant line that runs with the scroll, as `app/_home/editor-marquee.tsx`
//! and `components/core/scroll-text-marquee.tsx` draw it: what an editor does
//! with the library, and the editors that do it. Scrolling speeds the line
//! up, and scrolling back turns it round.

use leptos::html::{Div, Span};
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::use_in_view;

use super::frames::use_frames;
use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};

/// How far the line runs at rest, in pixels per second.
const SPEED: f64 = 48.0;

/// At 1000px of scroll per second, the text runs this many times faster
/// than at rest.
const BOOST_PER_1000_PX: f64 = 4.0;

const SPRING_STIFFNESS: f64 = 400.0;

const SPRING_DAMPING: f64 = 50.0;

/// The longest step of the line, in seconds: a tab put in the background
/// stops the frames, and on its return the line resumes, it does not jump.
const LONGEST_STEP: f64 = 0.04;

/// The spring moves in small steps, so a slow frame never upsets it.
const SPRING_STEPS: u32 = 5;

const COPIES: usize = 3;

const TILE: &str = "relative mx-[0.12em] inline-flex size-[0.8em] items-center justify-center rounded-[0.22em] bg-[linear-gradient(to_bottom,color-mix(in_oklab,var(--tile)_82%,white),var(--tile))] align-[-0.08em] shadow-[inset_0_1px_0_rgb(255_255_255/0.25),inset_0_0_0_1px_rgb(255_255_255/0.08),0_0.08em_0.2em_rgb(0_0_0/0.35)]";

/// The line's place, and the page's scroll speed as a spring follows it.
#[derive(Clone, Copy)]
struct Run {
    offset: f64,
    /// -1 towards the left, 1 towards the right.
    direction: f64,
    scroll_y: f64,
    velocity: f64,
    velocity_change: f64,
}

impl Run {
    fn follow_scroll(&mut self, scroll_y: f64, seconds: f64, step: f64) {
        let scrolled = scroll_y - self.scroll_y;
        let target = scrolled / seconds;
        self.scroll_y = scroll_y;
        let spring_step = step / f64::from(SPRING_STEPS);
        for _ in 0..SPRING_STEPS {
            let pull = SPRING_STIFFNESS * (target - self.velocity);
            let drag = SPRING_DAMPING * self.velocity_change;
            self.velocity_change += (pull - drag) * spring_step;
            self.velocity += self.velocity_change * spring_step;
        }
    }

    fn advance(&mut self, scroll_y: f64, seconds: f64) {
        if seconds <= 0.0 {
            return;
        }
        let step = seconds.min(LONGEST_STEP);
        self.follow_scroll(scroll_y, seconds, step);
        let boost = self.velocity / 1000.0 * BOOST_PER_1000_PX;
        if boost < 0.0 {
            self.direction = 1.0;
        }
        if boost > 0.0 {
            self.direction = -1.0;
        }
        let multiplier = 1.0 + boost.abs();
        let distance = SPEED * step * multiplier;
        self.offset += self.direction * distance;
    }
}

/// The line starts again each time one copy has gone by.
fn transform_of(offset: f64, copy_width: f64) -> String {
    if copy_width <= 0.0 {
        return "translateX(0px)".to_string();
    }
    let shown = (offset + copy_width).rem_euclid(copy_width);
    let wrapped = shown - copy_width;
    format!("translateX({wrapped}px)")
}

fn scroll_y() -> f64 {
    window().scroll_y().unwrap_or_default()
}

/// An editor's mark on a tile in its own colour, set in the line of text
/// like an app icon among letters.
#[component]
fn EditorTile(
    mark: BrandSlug,
    /// How the tile sits in the line: a small turn and a nudge up or down.
    pose: &'static str,
) -> impl IntoView {
    let style = format!("--tile:{}", mark.brand().hex);
    let classes = cn(&[TILE, pose]);
    view! {
        <span style=style class=classes>
            <BrandLogo brand=mark class="size-[0.44em] text-white dark:text-white" />
        </span>
    }
}

#[component]
fn Phrase(text: &'static str) -> impl IntoView {
    view! { <span class="mx-[0.1em]">{text}</span> }
}

#[component]
fn Line() -> impl IntoView {
    view! {
        <Phrase text="Search it" />
        <EditorTile mark=BrandSlug::ClaudeCode pose="-rotate-6 -translate-y-[0.06em]" />
        <Phrase text="fetch it" />
        <EditorTile mark=BrandSlug::Cursor pose="rotate-3 translate-y-[0.05em]" />
        <Phrase text="install it" />
        <EditorTile mark=BrandSlug::Windsurf pose="-rotate-3" />
        <Phrase text="from your editor" />
        <EditorTile mark=BrandSlug::Zed pose="rotate-6 -translate-y-[0.05em]" />
        <EditorTile mark=BrandSlug::Gemini pose="-rotate-12 translate-y-[0.06em]" />
    }
}

#[component]
pub fn EditorMarquee() -> impl IntoView {
    let root = NodeRef::<Div>::new();
    let first_copy = NodeRef::<Span>::new();
    let is_in_view = use_in_view(root, 0.0);
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_moving = Signal::derive(move || {
        let is_still = should_reduce_motion.get();
        is_in_view.get() && !is_still
    });
    let run = StoredValue::new(Run {
        offset: 0.0,
        direction: -1.0,
        scroll_y: scroll_y(),
        velocity: 0.0,
        velocity_change: 0.0,
    });
    let transform = RwSignal::new(transform_of(0.0, 0.0));
    let move_line = Callback::new(move |frame_ms: f64| {
        let Some(copy) = first_copy.get_untracked() else {
            return;
        };
        let copy_width = copy.get_bounding_client_rect().width();
        let seconds = frame_ms / 1000.0;
        run.update_value(|run| run.advance(scroll_y(), seconds));
        let offset = run.with_value(|run| run.offset);
        transform.set(transform_of(offset, copy_width));
    });
    use_frames(is_moving, move_line);
    let repeats = (1..COPIES).map(|_| {
        view! {
            <span aria-hidden="true" class="shrink-0 pr-[0.4em]">
                <Line />
            </span>
        }
    });
    view! {
        <div
            node_ref=root
            class="flex overflow-hidden py-[0.12em] text-[4.5rem] leading-[1.2] font-semibold tracking-[-0.03em] whitespace-nowrap sm:text-[8rem] lg:text-[10.5rem]"
        >
            <div class="flex w-max" style:transform=move || transform.get()>
                <span node_ref=first_copy class="shrink-0 pr-[0.4em]">
                    <Line />
                </span>
                {repeats.collect_view()}
            </div>
        </div>
    }
}
