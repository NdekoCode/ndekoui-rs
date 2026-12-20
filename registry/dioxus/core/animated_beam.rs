use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_dioxus::motion::use_running_script;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

/// The beam in its container's box, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct BeamGeometry {
    width: f64,
    height: f64,
    start: Point,
    end: Point,
}

/// The length of the light, as a share of the beam.
const HEAD_LENGTH: f64 = 0.35;

/// The easing of the travel, then of the rest after it, as SVG writes them.
const TRAVEL_SPLINES: &str = "0.77 0 0.175 1;0 0 1 1";

const BEAM_CLASS: &str = "pointer-events-none absolute inset-0 size-full";

/// Measures the container and both elements each time one of them changes
/// its size, and says when the container comes on screen and leaves it.
const MEASURE: &str = r#"
function find(mark) {
  return document.querySelector(`[data-ndekoui-beam="${mark}"]`);
}
const container = find(__CONTAINER__);
const from = find(__FROM__);
const to = find(__TO__);
if (!container || !from || !to) {
  return;
}
function centreOf(node, origin) {
  const rect = node.getBoundingClientRect();
  const x = rect.left - origin.left + rect.width / 2;
  const y = rect.top - origin.top + rect.height / 2;
  return [x, y];
}
function measure() {
  const origin = container.getBoundingClientRect();
  const start = centreOf(from, origin);
  const end = centreOf(to, origin);
  dioxus.send([null, [origin.width, origin.height, ...start, ...end]]);
}
const sizes = new ResizeObserver(measure);
sizes.observe(container);
sizes.observe(from);
sizes.observe(to);
onClose(() => sizes.disconnect());
const screen = new IntersectionObserver((entries) => {
  dioxus.send([entries.at(-1).isIntersecting, null]);
});
screen.observe(container);
onClose(() => screen.disconnect());
"#;

/// Whether the container is on screen, or the size of the container then
/// the centre of both elements in it.
type Report = (Option<bool>, Option<(f64, f64, f64, f64, f64, f64)>);

/// The number of the next element beams find.
static NEXT_ANCHOR: AtomicU64 = AtomicU64::new(0);

fn next_anchor_number() -> u64 {
    NEXT_ANCHOR.fetch_add(1, Ordering::Relaxed)
}

/// An element beams find in the page: their container, or one they start
/// from or go to. A `BeamNode` takes it as `node_ref`; on an element of
/// your own, write `"data-ndekoui-beam": anchor.mark()` and hand its
/// `onmounted` event to `on_mounted`.
#[derive(Clone, Copy, PartialEq)]
pub struct BeamAnchor {
    number: u64,
    is_mounted: Signal<bool>,
}

impl BeamAnchor {
    /// The value of the element's `data-ndekoui-beam` attribute. It comes
    /// once the element has mounted, so the server render matches React's.
    pub fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let mark = self.number.to_string();
        Some(mark)
    }

    /// Give it the element's `onmounted` event.
    pub fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }
}

/// An anchor for one element.
pub fn use_beam_anchor() -> BeamAnchor {
    let number = use_hook(next_anchor_number);
    let is_mounted = use_signal(|| false);
    BeamAnchor { number, is_mounted }
}

/// The script, once all three elements are in the page.
fn script_of(container: BeamAnchor, from: BeamAnchor, to: BeamAnchor) -> Option<String> {
    let container_mark = container.mark()?;
    let from_mark = from.mark()?;
    let to_mark = to.mark()?;
    let source = MEASURE.replace("__CONTAINER__", &container_mark);
    let source = source.replace("__FROM__", &from_mark);
    let source = source.replace("__TO__", &to_mark);
    Some(source)
}

fn shifted_of(point: Point, offset: Point) -> Point {
    Point {
        x: point.x + offset.x,
        y: point.y + offset.y,
    }
}

/// The curve from `start` to `end`, bent `curvature` pixels to its side.
fn curved_path_of(start: Point, end: Point, curvature: f64) -> String {
    let delta_x = end.x - start.x;
    let delta_y = end.y - start.y;
    let distance = delta_x.hypot(delta_y);
    let length = distance.max(1.0);
    let bend_x = -delta_y / length * curvature;
    let bend_y = delta_x / length * curvature;
    let control_x = (start.x + end.x) / 2.0 + bend_x;
    let control_y = (start.y + end.y) / 2.0 + bend_y;
    let from = format!("M {},{}", start.x, start.y);
    let to = format!("Q {control_x},{control_y} {},{}", end.x, end.y);
    format!("{from} {to}")
}

fn point_along(start: Point, end: Point, progress: f64) -> Point {
    let step_x = (end.x - start.x) * progress;
    let step_y = (end.y - start.y) * progress;
    Point {
        x: start.x + step_x,
        y: start.y + step_y,
    }
}

/// Where each end of the light goes: its tail, then its head.
struct Travel {
    tail_from: Point,
    tail_to: Point,
    head_from: Point,
    head_to: Point,
}

fn travel_of(geometry: &BeamGeometry, reverse: bool) -> Travel {
    let mut start = geometry.start;
    let mut end = geometry.end;
    if reverse {
        std::mem::swap(&mut start, &mut end);
    }
    Travel {
        tail_from: point_along(start, end, -HEAD_LENGTH),
        tail_to: end,
        head_from: start,
        head_to: point_along(start, end, 1.0 + HEAD_LENGTH),
    }
}

/// How the light goes along the beam, as SVG times it: one round is the
/// travel, then the rest at its end.
#[derive(Clone, PartialEq)]
struct BeamTiming {
    round: String,
    begin: String,
    key_times: String,
}

fn timing_of(duration: f64, delay: f64, repeat_delay: f64) -> BeamTiming {
    let round = duration + repeat_delay;
    let travel_share = duration / round;
    BeamTiming {
        round: format!("{round}s"),
        begin: format!("{delay}s"),
        key_times: format!("0;{travel_share};1"),
    }
}

/// One coordinate of the light, from `from` to `to` in each round.
#[component]
fn Moving(attribute: &'static str, from: f64, to: f64, timing: BeamTiming) -> Element {
    let BeamTiming {
        round,
        begin,
        key_times,
    } = timing;

    rsx! {
        animate {
            "attributeName": attribute,
            "values": "{from};{to};{to}",
            "dur": round,
            "begin": begin,
            "keyTimes": key_times,
            "calcMode": "spline",
            "keySplines": TRAVEL_SPLINES,
            "repeatCount": "indefinite",
        }
    }
}

/// A line between two elements of a container, with a light that travels
/// along it. The container must be positioned. The beam follows the
/// elements as they move with the layout. Its light stops off screen, and
/// under reduced motion only the line stays.
#[component]
pub fn AnimatedBeam(
    /// The box the beam is drawn in, around both elements.
    container_ref: BeamAnchor,
    /// The element the beam starts from.
    from_ref: BeamAnchor,
    /// The element the beam goes to.
    to_ref: BeamAnchor,
    /// How far the beam bends to its side, in pixels.
    #[props(default)]
    curvature: f64,
    /// Sends the light the other way.
    #[props(default)]
    reverse: bool,
    /// One travel, in seconds.
    #[props(default = 3.0)]
    duration: f64,
    /// The wait before the first travel, in seconds.
    #[props(default)]
    delay: f64,
    /// The rest between two travels, in seconds.
    #[props(default = 1.0)]
    repeat_delay: f64,
    /// Moves the start sideways, in pixels from the element's centre.
    #[props(default)]
    start_x_offset: f64,
    /// Moves the start down, in pixels from the element's centre.
    #[props(default)]
    start_y_offset: f64,
    /// Moves the end sideways, in pixels from the element's centre.
    #[props(default)]
    end_x_offset: f64,
    /// Moves the end down, in pixels from the element's centre.
    #[props(default)]
    end_y_offset: f64,
    #[props(into)] class: Option<String>,
) -> Element {
    let id = use_id();
    let prefers_reduced_motion = use_prefers_reduced_motion();
    let mut is_in_view = use_signal(|| false);
    let mut measured = use_signal(|| None::<BeamGeometry>);
    let source = script_of(container_ref, from_ref, to_ref);
    use_running_script(source, move |(screen, sizes): Report| {
        if let Some(is_shown) = screen {
            is_in_view.set(is_shown);
        }
        let Some((width, height, start_x, start_y, end_x, end_y)) = sizes else {
            return;
        };
        let geometry = BeamGeometry {
            width,
            height,
            start: Point {
                x: start_x,
                y: start_y,
            },
            end: Point { x: end_x, y: end_y },
        };
        measured.set(Some(geometry));
    });
    let Some(geometry) = measured() else {
        return rsx! {};
    };
    let start_offset = Point {
        x: start_x_offset,
        y: start_y_offset,
    };
    let end_offset = Point {
        x: end_x_offset,
        y: end_y_offset,
    };
    let geometry = BeamGeometry {
        start: shifted_of(geometry.start, start_offset),
        end: shifted_of(geometry.end, end_offset),
        ..geometry
    };
    let BeamGeometry { width, height, .. } = geometry;
    let path = curved_path_of(geometry.start, geometry.end, curvature);
    let light_path = path.clone();
    let is_travelling = is_in_view() && !prefers_reduced_motion();
    let gradient_id = format!("beam-{id}");
    let Travel {
        tail_from,
        tail_to,
        head_from,
        head_to,
    } = travel_of(&geometry, reverse);
    let timing = timing_of(duration, delay, repeat_delay);
    let caller_class = class.unwrap_or_default();
    let beam_class = cn(&[BEAM_CLASS, &caller_class]);

    rsx! {
        svg {
            "aria-hidden": "true",
            class: beam_class,
            view_box: "0 0 {width} {height}",
            fill: "none",
            path {
                d: path,
                class: "stroke-foreground/12",
                stroke_width: "1.5",
                stroke_linecap: "round",
            }
            if is_travelling {
                path {
                    d: light_path,
                    stroke: "url(#{gradient_id})",
                    stroke_width: "2",
                    stroke_linecap: "round",
                }
                defs {
                    linearGradient {
                        id: gradient_id,
                        "gradientUnits": "userSpaceOnUse",
                        "x1": "{tail_from.x}",
                        "y1": "{tail_from.y}",
                        "x2": "{head_from.x}",
                        "y2": "{head_from.y}",
                        Moving { attribute: "x1", from: tail_from.x, to: tail_to.x, timing: timing.clone() }
                        Moving { attribute: "y1", from: tail_from.y, to: tail_to.y, timing: timing.clone() }
                        Moving { attribute: "x2", from: head_from.x, to: head_to.x, timing: timing.clone() }
                        Moving { attribute: "y2", from: head_from.y, to: head_to.y, timing }
                        stop {
                            "offset": "0",
                            style: "stop-color:var(--primary)",
                            "stop-opacity": "0",
                        }
                        stop { "offset": "0.75", style: "stop-color:var(--primary)" }
                        stop {
                            "offset": "1",
                            style: "stop-color:var(--primary)",
                            "stop-opacity": "0",
                        }
                    }
                }
            }
        }
    }
}

/// The size of a `BeamNode`.
#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BeamNodeSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl BeamNodeSize {
    fn classes(self) -> &'static str {
        match self {
            Self::Sm => "size-10 rounded-lg [&_svg]:size-4",
            Self::Md => "size-12 rounded-xl [&_svg]:size-5",
            Self::Lg => "size-16 rounded-2xl [&_svg]:size-6",
        }
    }
}

/// What a `BeamNode` is made of.
#[allow(dead_code, reason = "an app uses only some of the materials")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BeamNodeMaterial {
    #[default]
    Tile,
    Keycap,
    Gem,
}

impl BeamNodeMaterial {
    fn classes(self) -> &'static str {
        match self {
            Self::Tile => "bg-muted text-muted-foreground",
            Self::Keycap => "keycap-3d text-muted-foreground",
            Self::Gem => "gem-plate [--gem:var(--primary)]",
        }
    }
}

const NODE_CLASS: &str = "relative z-10 grid shrink-0 place-items-center";

/// A tile for an icon, for beams to start from and go to.
#[component]
pub fn BeamNode(
    /// The tile's anchor, which an `AnimatedBeam` finds it by.
    node_ref: Option<BeamAnchor>,
    /// What the tile is made of.
    #[props(default)]
    material: BeamNodeMaterial,
    #[props(default)] size: BeamNodeSize,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let caller_class = class.unwrap_or_default();
    let node_class = cn(&[
        NODE_CLASS,
        material.classes(),
        size.classes(),
        &caller_class,
    ]);
    let mark = node_ref.and_then(|anchor| anchor.mark());

    rsx! {
        div {
            class: node_class,
            "data-ndekoui-beam": mark,
            onmounted: move |event| {
                if let Some(anchor) = node_ref {
                    anchor.on_mounted(event);
                }
            },
            {children}
        }
    }
}
