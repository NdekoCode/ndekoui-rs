use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::parts::aim::{Aim, AimOptions, use_aim, use_hue_on};
use super::parts::demo_band::DemoBand;
use super::parts::hue::{DEFAULT_HUE, use_hue_cycle};
use super::parts::math::{clamp, towards};
use crate::components::ui::button::Button;

const DEFAULT_BANDS: f64 = 6.0;

const MIN_BANDS: f64 = 5.0;

const MAX_BANDS: f64 = 7.0;

const DEFAULT_SURFACE: &str = "var(--background)";

const HOST_CLASS: &str = "[container-type:size] pointer-events-none absolute inset-0 overflow-hidden transition-colors duration-500";

/// The bands are ellipses of one shape, each a larger copy of the one
/// inside it. A size is a share of the box: the innermost band sits behind
/// a headline, the outermost one covers the box.
const INNER_SCALE: f64 = 0.3;

const OUTER_SCALE: f64 = 1.45;

const HEIGHT_SHARE: f64 = 1.7;

/// The innermost band has no neighbour inside it: its ramp starts this far
/// out, in per cent.
const FIRST_RAMP_START: f64 = 45.0;

/// A band is an opaque tint of the hue on the surface under the piece, so
/// a band covers what lies under it and the colour starts again at its
/// edge. Over that tint, a ramp deepens it towards the outer edge.
const BAND_TINT: &str =
    "color-mix(in oklab, currentColor var(--glass-light), var(--glass-surface))";

const BAND_DEPTH: &str = "color-mix(in oklab, currentColor var(--glass-depth), transparent)";

/// How much hue a band holds at its inner and outer edge, drawn stronger on
/// a dark surface.
const TINTS: &str =
    "[--glass-depth:13%] [--glass-light:4%] dark:[--glass-depth:20%] dark:[--glass-light:6%]";

/// How far the innermost band travels when the aim reaches an edge of the
/// box, in hundredths of the box for each hundredth of aim. The outer
/// bands travel less, so the set leans like a stepped lens.
const FOLLOW_ACROSS: f64 = 0.12;

const FOLLOW_DOWN: f64 = 0.2;

const OUTER_FOLLOW: f64 = 0.45;

const GLIDE: &str = "translate var(--glass-ms) var(--glass-ease)";

const WALK_EASE: &str = "cubic-bezier(0.45, 0, 0.55, 1)";

const FOLLOW_EASE: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

/// The centre moves, then rests: a step is longer than the glide that
/// makes it.
const WALK_STEP_MS: u64 = 4400;

const WALK_GLIDE_MS: f64 = 2600.0;

const FOLLOW_MS: f64 = 700.0;

/// The round the centre walks while no pointer leads it. The first one is
/// where it rests.
const WAYPOINTS: [Aim; 5] = [
    Aim { x: 0.5, y: 0.5 },
    Aim { x: 0.7, y: 0.36 },
    Aim { x: 0.4, y: 0.66 },
    Aim { x: 0.62, y: 0.62 },
    Aim { x: 0.3, y: 0.42 },
];

fn ease_of(is_following: bool) -> &'static str {
    if is_following {
        return FOLLOW_EASE;
    }
    WALK_EASE
}

/// The aim, counted from the middle of the box in hundredths of it.
fn offset_of(share: f64) -> f64 {
    let from_middle = share - 0.5;
    from_middle * 100.0
}

fn move_centre(host: &HtmlElement, aim: Aim, duration_ms: f64, is_following: bool) {
    let across = offset_of(aim.x);
    let down = offset_of(aim.y);
    let style = host.style();
    let duration = format!("{duration_ms}ms");
    let _ = style.set_property("--glass-ms", &duration);
    let ease = ease_of(is_following);
    let _ = style.set_property("--glass-ease", ease);
    let across = across.to_string();
    let _ = style.set_property("--glass-x", &across);
    let down = down.to_string();
    let _ = style.set_property("--glass-y", &down);
}

/// Where the ramp of a band starts, in per cent of its radius: at the edge
/// of the band inside it.
fn ramp_start_of(scale: f64, step: f64, is_innermost: bool) -> f64 {
    if is_innermost {
        return FIRST_RAMP_START;
    }
    let inside = scale - step;
    let share = inside / scale;
    share * 100.0
}

fn band_style_of(index: usize, count: usize) -> String {
    let last = count - 1;
    let share = index as f64 / last as f64;
    let span = OUTER_SCALE - INNER_SCALE;
    let step = span / last as f64;
    let scale = towards(INNER_SCALE, OUTER_SCALE, share);
    let follow = towards(1.0, OUTER_FOLLOW, share);
    let follow_across = follow * FOLLOW_ACROSS;
    let follow_down = follow * FOLLOW_DOWN;
    let width = scale * 100.0;
    let height = width * HEIGHT_SHARE;
    let is_innermost = index == 0;
    let ramp_start = ramp_start_of(scale, step, is_innermost);
    format!(
        "width:{width}%;height:{height}%;background-color:{BAND_TINT};background-image:radial-gradient(closest-side, transparent {ramp_start}%, {BAND_DEPTH});translate:calc(var(--glass-x) * {follow_across}cqw) calc(var(--glass-y) * {follow_down}cqh);transition:{GLIDE}"
    )
}

/// From the outermost band to the innermost, which is the order they are
/// painted in.
fn bands_of(count: usize) -> Vec<usize> {
    (0..count).rev().collect()
}

fn count_of(bands: f64) -> usize {
    let whole = bands.round();
    let count = clamp(whole, MIN_BANDS, MAX_BANDS);
    count as usize
}

/// Concentric bands of glass behind a band, with a button that steps the
/// hue.
#[component]
pub fn Background11() -> impl IntoView {
    let cycle = use_hue_cycle();
    let hue = Signal::derive(move || cycle.hue().to_string());
    view! {
        <DemoBand
            title="One hue that starts again at every edge"
            background=move || view! { <GlassBands hue=hue /> }
        >
            <Button on_click=move |_| cycle.next_hue()>"Change hue"</Button>
        </DemoBand>
    }
}

/// Concentric bands of one hue. Each holds its own short ramp, light at its
/// inner edge and a little deeper at its outer edge, so the colour starts
/// again at every curved edge and the set reads as glass. The centre eases
/// towards the pointer and the inner bands travel further than the outer
/// ones. It is all CSS: a band moves by a transform, on a transition. It
/// fills its parent, which must be positioned. Under reduced motion the
/// bands rest, centred.
#[component]
fn GlassBands(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`.
    #[prop(into, default = Signal::stored(DEFAULT_HUE.to_string()))]
    hue: Signal<String>,
    /// How many bands, from 5 to 7.
    #[prop(default = DEFAULT_BANDS)]
    bands: f64,
    /// The colour under the piece, which each band tints.
    #[prop(default = DEFAULT_SURFACE)]
    surface: &'static str,
    /// The centre follows the pointer. Without it, the centre only walks
    /// its round.
    #[prop(default = true)]
    interactive: bool,
) -> impl IntoView {
    let host = NodeRef::<Div>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_on = Signal::derive(move || !should_reduce_motion.get());
    let options = AimOptions {
        waypoints: &WAYPOINTS,
        step_ms: WALK_STEP_MS,
        glide_ms: WALK_GLIDE_MS,
        follow_ms: FOLLOW_MS,
        is_interactive: interactive,
        on_aim: move_centre,
    };
    use_aim(host, options, is_on);
    use_hue_on(host, hue);
    let count = count_of(bands);
    let first_hue = hue.get_untracked();
    let host_style = format!(
        "color:{first_hue};--glass-x:0;--glass-y:0;--glass-ms:0ms;--glass-ease:{WALK_EASE};--glass-surface:{surface}"
    );
    let host_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[HOST_CLASS, TINTS, &caller_class])
    };
    let bands = bands_of(count)
        .into_iter()
        .map(|index| {
            view! {
                <div
                    style=band_style_of(index, count)
                    class="absolute inset-0 m-auto rounded-full"
                />
            }
        })
        .collect_view();
    view! {
        <div node_ref=host aria-hidden="true" style=host_style class=host_class>
            {bands}
        </div>
    }
}
