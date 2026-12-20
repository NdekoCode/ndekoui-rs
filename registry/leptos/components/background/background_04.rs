use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::parts::aim::{Aim, AimOptions, use_aim, use_hue_on};
use super::parts::demo_band::DemoBand;
use super::parts::hue::{DEFAULT_HUE, use_hue_cycle};
use crate::components::ui::button::Button;

const DEFAULT_PITCH: f64 = 20.0;

const DEFAULT_RADIUS: f64 = 180.0;

const HOST_CLASS: &str = "[container-type:size] pointer-events-none absolute inset-0 overflow-hidden transition-colors duration-500";

const QUIET_DOT: &str = "radial-gradient(circle at center, color-mix(in oklab, var(--foreground) 22%, transparent) 1px, transparent 1.5px)";

/// A lit dot is the hue, and a little larger than the quiet dot it covers.
const LIT_DOT: &str = "radial-gradient(circle at center, currentColor 1.75px, transparent 2.25px)";

/// The light: the lit dots show in full at its heart and not at all at its
/// edge.
const LIGHT_MASK: &str = "radial-gradient(closest-side, black, rgb(0 0 0 / 0.85) 30%, rgb(0 0 0 / 0.4) 62%, transparent)";

/// The light is a masked window that a transform carries across the box,
/// and the lit dots inside it are carried back by the opposite transform,
/// so they stay on the grid. Both follow two numbers, the place of the
/// light in hundredths of the box, so moving the light repaints nothing.
const LIGHT_SHIFT: &str = "calc(var(--spot-x) * 1cqw) calc(var(--spot-y) * 1cqh)";

const DOTS_SHIFT: &str = "calc(var(--spot-x) * -1cqw) calc(var(--spot-y) * -1cqh)";

const GLIDE: &str = "translate var(--spot-ms) var(--spot-ease)";

const WALK_EASE: &str = "cubic-bezier(0.45, 0, 0.55, 1)";

const FOLLOW_EASE: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

/// Milliseconds from one waypoint to the next. The glide lasts as long, so
/// the light never stops.
const WALK_STEP_MS: u64 = 3200;

/// The glide to a waypoint lasts a whole step.
const WALK_GLIDE_MS: f64 = 3200.0;

const FOLLOW_MS: f64 = 220.0;

/// The round the light walks while no pointer leads it. The first one is
/// where it rests.
const WAYPOINTS: [Aim; 5] = [
    Aim { x: 0.5, y: 0.4 },
    Aim { x: 0.72, y: 0.32 },
    Aim { x: 0.64, y: 0.66 },
    Aim { x: 0.34, y: 0.62 },
    Aim { x: 0.26, y: 0.34 },
];

const REST_ACROSS: f64 = 50.0;

const REST_DOWN: f64 = 40.0;

fn ease_of(is_following: bool) -> &'static str {
    if is_following {
        return FOLLOW_EASE;
    }
    WALK_EASE
}

fn move_light(host: &HtmlElement, aim: Aim, duration_ms: f64, is_following: bool) {
    let across = aim.x * 100.0;
    let down = aim.y * 100.0;
    let style = host.style();
    let duration = format!("{duration_ms}ms");
    let _ = style.set_property("--spot-ms", &duration);
    let ease = ease_of(is_following);
    let _ = style.set_property("--spot-ease", ease);
    let across = across.to_string();
    let _ = style.set_property("--spot-x", &across);
    let down = down.to_string();
    let _ = style.set_property("--spot-y", &down);
}

fn grid_of(dot: &str, pitch: f64) -> String {
    format!("background-image:{dot};background-size:{pitch}px {pitch}px")
}

fn light_of(radius: f64) -> String {
    let side = radius * 2.0;
    format!(
        "width:{side}px;height:{side}px;margin-left:-{radius}px;margin-top:-{radius}px;translate:{LIGHT_SHIFT};transition:{GLIDE};mask-image:{LIGHT_MASK};-webkit-mask-image:{LIGHT_MASK}"
    )
}

fn lit_dots_of(radius: f64, pitch: f64) -> String {
    let grid = grid_of(LIT_DOT, pitch);
    format!(
        "{grid};left:{radius}px;top:{radius}px;width:100cqw;height:100cqh;translate:{DOTS_SHIFT};transition:{GLIDE}"
    )
}

/// A dot grid where a soft light follows the pointer, with a button that
/// steps the hue.
#[component]
pub fn Background04() -> impl IntoView {
    let cycle = use_hue_cycle();
    let hue = Signal::derive(move || cycle.hue().to_string());
    view! {
        <DemoBand
            title="Dots that light up under the pointer"
            background=move || view! { <DotSpotlight hue=hue /> }
        >
            <Button on_click=move |_| cycle.next_hue()>"Change hue"</Button>
        </DemoBand>
    }
}

/// A quiet grid of dots and a soft light that lifts the dots under it into
/// the hue. The light follows the pointer, and walks a slow round while no
/// pointer leads it. It is all CSS: the light moves by a transform, on a
/// transition, and no frame is computed. It fills its parent, which must
/// be positioned. Under reduced motion the light rests in place.
#[component]
fn DotSpotlight(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`.
    /// The dots under the light wear it.
    #[prop(into, default = Signal::stored(DEFAULT_HUE.to_string()))]
    hue: Signal<String>,
    /// The distance between two dots, in pixels.
    #[prop(default = DEFAULT_PITCH)]
    size: f64,
    /// The reach of the light, in pixels.
    #[prop(default = DEFAULT_RADIUS)]
    radius: f64,
    /// The light follows the pointer. Without it, the light only walks its
    /// round.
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
        on_aim: move_light,
    };
    use_aim(host, options, is_on);
    use_hue_on(host, hue);
    let first_hue = hue.get_untracked();
    let host_style = format!(
        "color:{first_hue};--spot-x:{REST_ACROSS};--spot-y:{REST_DOWN};--spot-ms:0ms;--spot-ease:{WALK_EASE}"
    );
    let host_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[HOST_CLASS, &caller_class])
    };
    view! {
        <div node_ref=host aria-hidden="true" style=host_style class=host_class>
            <div style=grid_of(QUIET_DOT, size) class="absolute inset-0" />
            <div style=light_of(radius) class="absolute top-0 left-0">
                <div style=lit_dots_of(radius, size) class="absolute" />
            </div>
        </div>
    }
}
