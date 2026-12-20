use dioxus::prelude::*;
use ndekoui_dioxus::aria_interactions::use_focus_ring;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon};

use self::parts::geometry::{
    ScenePoint, degrees_of, nearest_angle_of, place_of, rounded, span_between,
};
use self::parts::use_scene_animations::use_scene_animations;
use self::parts::use_scene_play::use_scene_play;
use crate::components::brand_logos::BrandSlug;
use crate::components::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::brand_tile::{BrandTile, BrandTileSize};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Swap;
use crate::components::company_mark::CompanyMark;
use crate::components::live_region::LiveRegion;

/// Which way data runs along a beam: `In` sends data to the product,
/// `Out` receives data from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeamFlow {
    In,
    Out,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BeamTool {
    pub id: &'static str,
    pub name: &'static str,
    pub brand: BrandSlug,
    pub flow: BeamFlow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LightShape {
    Along,
    Clockwise,
    Counterclockwise,
}

/// The light that runs along a beam. `origin` is where its transform
/// starts from: the centre of its arc, or the start of its line.
#[derive(Clone, Debug, PartialEq)]
struct Light {
    origin: ScenePoint,
    from: String,
    to: String,
    rest: String,
    shape: LightShape,
}

/// A tool, where it stands, and its beam as a path of the stage drawing,
/// 300 by 200.
#[derive(Clone, Debug, PartialEq)]
struct Beam {
    tool: BeamTool,
    point: ScenePoint,
    path: String,
    light: Light,
}

const STAGE_ASPECT: f64 = 3.0 / 2.0;

const VIEW_WIDTH: f64 = 300.0;

const VIEW_HEIGHT: f64 = 200.0;

const VIEW_BOX: &str = "0 0 300 200";

const HUB: ScenePoint = ScenePoint { x: 0.5, y: 0.5 };

const SOURCE_COLUMN: f64 = 0.1;

const TARGET_COLUMN: f64 = 0.9;

/// A tool nearly level with the product gets a straight beam: the arc
/// through both would be almost flat.
const LEVEL_WITHIN: f64 = 0.02;

const FLOW_MS: usize = 2600;

const FLOW_STAGGER_MS: usize = 430;

const LIGHT_CLASS: &str =
    "from-primary/0 to-primary absolute -translate-x-1/2 -translate-y-1/2 rounded-full";

const PATH_CLASS: &str = "stroke-foreground/12 transition-opacity duration-200 ease-(--ease-out-strong) data-[dimmed=true]:opacity-30";

const LIGHT_TRACK_CLASS: &str = "pointer-events-none absolute inset-0 transition-opacity duration-200 ease-(--ease-out-strong) data-[dimmed=true]:opacity-15";

const TOOL_CLASS: &str = "focus-visible:ring-ring focus-visible:ring-offset-background absolute flex -translate-x-1/2 -translate-y-1/2 cursor-pointer rounded-lg transition-[opacity,scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-2 focus-visible:ring-offset-2 active:scale-[0.97] data-[dimmed=true]:opacity-50";

fn shape_class_of(shape: LightShape) -> &'static str {
    match shape {
        LightShape::Along => "h-0.5 w-5 bg-linear-to-r",
        LightShape::Clockwise => "h-5 w-0.5 bg-linear-to-b",
        LightShape::Counterclockwise => "h-5 w-0.5 bg-linear-to-t",
    }
}

fn row_of(index: usize, count: usize) -> f64 {
    let middle = index as f64 + 0.5;
    middle / count as f64
}

fn view_point_of(point: ScenePoint) -> String {
    let x = rounded(point.x * VIEW_WIDTH);
    let y = rounded(point.y * VIEW_HEIGHT);
    format!("{x} {y}")
}

/// The source and the target of a beam.
fn ends_of(tool: &BeamTool, point: ScenePoint) -> (ScenePoint, ScenePoint) {
    if tool.flow == BeamFlow::In {
        return (point, HUB);
    }
    (HUB, point)
}

/// A straight beam: the light slides from the source to the target.
/// Lengths are in hundredths of the stage width.
fn line_light_of(source: ScenePoint, target: ScenePoint) -> Light {
    let span = span_between(source, target, STAGE_ASPECT);
    let length = span.length_percent;
    let half = rounded(length / 2.0);
    let angle = span.angle_deg;
    let turned = format!("rotate({angle}deg)");
    Light {
        origin: source,
        from: format!("{turned} translateX(0cqw)"),
        to: format!("{turned} translateX({length}cqw)"),
        rest: format!("{turned} translateX({half}cqw)"),
        shape: LightShape::Along,
    }
}

fn shape_of_turn(from_deg: f64, to_deg: f64) -> LightShape {
    if to_deg > from_deg {
        return LightShape::Clockwise;
    }
    LightShape::Counterclockwise
}

fn sweep_of(from_deg: f64, to_deg: f64) -> u8 {
    if to_deg > from_deg {
        return 1;
    }
    0
}

/// The two ends of an arc light's turn, in the direction data runs.
fn turn_of(flow: BeamFlow, tool_deg: f64, hub_deg: f64) -> (f64, f64) {
    let tool_end = rounded(tool_deg);
    let hub_end = rounded(hub_deg);
    if flow == BeamFlow::Out {
        return (hub_end, tool_end);
    }
    (tool_end, hub_end)
}

/// A curved beam is an arc of the circle that passes through the tool and
/// touches the level line of the product, so every beam runs into the
/// product from its side. The light is turned around the centre of that
/// circle, which moves it along the arc with a transform alone.
fn arc_beam_of(tool: BeamTool, point: ScenePoint) -> Beam {
    let across = point.x - HUB.x;
    let down = (point.y - HUB.y) / STAGE_ASPECT;
    let side = down.signum();
    let reach = across * across + down * down;
    let radius = reach / (2.0 * down.abs());
    let hub_down = HUB.y / STAGE_ASPECT;
    let centre_down = hub_down + radius * side;
    let centre = ScenePoint {
        x: HUB.x,
        y: centre_down * STAGE_ASPECT,
    };
    let hub_deg = -90.0 * side;
    let tool_angle = (down - radius * side).atan2(across);
    let raw_tool_deg = degrees_of(tool_angle);
    let tool_deg = nearest_angle_of(raw_tool_deg, hub_deg);
    let radius_in_hundredths = rounded(radius * 100.0);
    let out = format!("translateX({radius_in_hundredths}cqw)");
    let view_radius = rounded(radius * VIEW_WIDTH);
    let sweep = sweep_of(tool_deg, hub_deg);
    let start = view_point_of(point);
    let end = view_point_of(HUB);
    let path = format!("M {start} A {view_radius} {view_radius} 0 0 {sweep} {end}");
    let (from_deg, to_deg) = turn_of(tool.flow, tool_deg, hub_deg);
    let rest_deg = rounded((from_deg + to_deg) / 2.0);
    Beam {
        tool,
        point,
        path,
        light: Light {
            origin: centre,
            from: format!("rotate({from_deg}deg) {out}"),
            to: format!("rotate({to_deg}deg) {out}"),
            rest: format!("rotate({rest_deg}deg) {out}"),
            shape: shape_of_turn(from_deg, to_deg),
        },
    }
}

fn line_beam_of(tool: BeamTool, point: ScenePoint) -> Beam {
    let (source, target) = ends_of(&tool, point);
    let start = view_point_of(point);
    let end = view_point_of(HUB);
    Beam {
        tool,
        point,
        path: format!("M {start} L {end}"),
        light: line_light_of(source, target),
    }
}

fn beam_of(tool: BeamTool, point: ScenePoint) -> Beam {
    let down = (point.y - HUB.y) / STAGE_ASPECT;
    let is_level = down.abs() < LEVEL_WITHIN;
    if is_level {
        return line_beam_of(tool, point);
    }
    arc_beam_of(tool, point)
}

fn column_beams_of(tools: &[BeamTool], flow: BeamFlow, column: f64) -> Vec<Beam> {
    let side: Vec<&BeamTool> = tools.iter().filter(|tool| tool.flow == flow).collect();
    let count = side.len();
    side.into_iter()
        .enumerate()
        .map(|(index, tool)| {
            let point = ScenePoint {
                x: column,
                y: row_of(index, count),
            };
            beam_of(*tool, point)
        })
        .collect()
}

/// Tools that send stand in a column on the left, tools that receive on
/// the right.
fn beams_of(tools: &[BeamTool]) -> Vec<Beam> {
    let mut beams = column_beams_of(tools, BeamFlow::In, SOURCE_COLUMN);
    let targets = column_beams_of(tools, BeamFlow::Out, TARGET_COLUMN);
    beams.extend(targets);
    beams
}

/// A light leaves from under its source and fades as it reaches its
/// target. Written as JSON keyframes.
fn light_keyframes_of(light: &Light) -> String {
    let from = &light.from;
    let to = &light.to;
    format!(
        r#"[{{"offset":0,"transform":"{from}","opacity":0}},{{"offset":0.15,"opacity":1}},{{"offset":0.8,"opacity":1}},{{"offset":1,"transform":"{to}","opacity":0}}]"#
    )
}

/// Each light starts part of the way into its round, so they never leave
/// together.
fn light_timing_of(index: usize) -> String {
    let stagger = index * FLOW_STAGGER_MS;
    let lead = stagger % FLOW_MS;
    format!(r#"{{"duration":{FLOW_MS},"delay":-{lead}}}"#)
}

fn flow_name_of(flow: BeamFlow) -> &'static str {
    match flow {
        BeamFlow::In => "in",
        BeamFlow::Out => "out",
    }
}

fn structure_key_of(beams: &[Beam]) -> String {
    let ids: Vec<String> = beams
        .iter()
        .map(|beam| {
            let id = beam.tool.id;
            let flow = flow_name_of(beam.tool.flow);
            format!("{id}:{flow}")
        })
        .collect();
    ids.join("|")
}

fn flow_word_of(flow: BeamFlow, product_name: &str) -> String {
    if flow == BeamFlow::In {
        return format!("sends data to {product_name}");
    }
    format!("receives data from {product_name}")
}

fn tool_label_of(tool: &BeamTool, product_name: &str) -> String {
    let flow_word = flow_word_of(tool.flow, product_name);
    let name = tool.name;
    format!("{name}, {flow_word}")
}

fn is_dimmed(focused_id: Option<&str>, tool_id: &str) -> bool {
    let Some(focused_id) = focused_id else {
        return false;
    };
    focused_id != tool_id
}

fn toggled_pin(pinned_id: Option<&'static str>, tool_id: &'static str) -> Option<&'static str> {
    if pinned_id == Some(tool_id) {
        return None;
    }
    Some(tool_id)
}

fn pause_word_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "The flow is paused";
    }
    "The flow runs again"
}

fn pause_label_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Resume flow";
    }
    "Pause flow"
}

fn pause_key_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "resume";
    }
    "pause"
}

/// Lights each beam forever: a JavaScript function of the stage.
const ANIMATE_LIGHTS: &str = r#"(stage) => {
  const plans = __PLANS__;
  const animations = [];
  stage.querySelectorAll("[data-beam-light]").forEach((element, index) => {
    const plan = plans[index];
    if (plan) {
      const [keyframes, timing] = plan;
      animations.push(element.animate(keyframes, { ...timing, iterations: Infinity }));
    }
  });
  return animations;
}"#;

fn create_of(beams: &[Beam]) -> String {
    let plans: Vec<String> = beams
        .iter()
        .enumerate()
        .map(|(index, beam)| {
            let keyframes = light_keyframes_of(&beam.light);
            let timing = light_timing_of(index);
            format!("[{keyframes},{timing}]")
        })
        .collect();
    let plans = plans.join(",");
    let plans = format!("[{plans}]");
    ANIMATE_LIGHTS.replace("__PLANS__", &plans)
}

#[component]
fn ToolButton(
    tool: BeamTool,
    product_name: &'static str,
    place: String,
    is_pinned: bool,
    is_dimmed: bool,
    on_pin: EventHandler<()>,
    on_point: EventHandler<Option<&'static str>>,
) -> Element {
    let ring = use_focus_ring();
    let id = tool.id;
    let point_with_mouse = move |event: PointerEvent, pointed: Option<&'static str>| {
        let is_mouse = event.data().pointer_type() == "mouse";
        if is_mouse {
            on_point.call(pointed);
        }
    };
    rsx! {
        li {
            button {
                r#type: "button",
                aria_pressed: is_pinned.to_string(),
                aria_label: tool_label_of(&tool, product_name),
                "data-dimmed": is_dimmed.to_string(),
                style: "{place}",
                onclick: move |event| {
                    event.stop_propagation();
                    on_pin.call(());
                },
                onpointerenter: move |event| point_with_mouse(event, Some(id)),
                onpointerleave: move |event| point_with_mouse(event, None),
                // A tap also gives the focus on some phones: only a focus
                // from the keyboard counts as pointing at a tool.
                onfocus: move |_| {
                    ring.focus();
                    if ring.is_focus_visible() {
                        on_point.call(Some(id));
                    }
                },
                onblur: move |_| {
                    ring.blur();
                    on_point.call(None);
                },
                class: TOOL_CLASS,
                BrandTile { brand: tool.brand, size: BrandTileSize::Xl }
            }
        }
    }
}

/// Your product in the middle, the tools it connects around it: tools
/// that send data on the left, tools that receive it on the right. Lights
/// run along the beams in the direction data flows. Pointing at a tool or
/// pinning it dims the others; a press on the stage or the button pauses
/// the flow. It holds off screen and in a hidden tab, and rests under
/// reduced motion.
#[component]
fn ToolBeam(
    /// Your product, in the middle. Its mark is drawn from this name.
    product_name: &'static str,
    tools: &'static [BeamTool],
    #[props(into)] class: Option<String>,
) -> Element {
    let play = use_scene_play();
    let mut is_paused = use_signal(|| false);
    let mut pointed_id = use_signal(|| None::<&'static str>);
    let mut pinned_id = use_signal(|| None::<&'static str>);
    let mut announcement = use_signal(String::new);
    let beams = use_hook(|| beams_of(tools));
    let create = use_hook(|| create_of(&beams));
    let paused = is_paused();
    let focused_id = pointed_id().or(pinned_id());
    let is_flowing = play.is_playing && !paused;
    let reset_key = structure_key_of(&beams);
    use_scene_animations(&play, is_flowing, &create, &reset_key);
    let is_still = play.is_still;
    let mut toggle_pause = move || {
        if is_still {
            return;
        }
        let next = !is_paused();
        is_paused.set(next);
        announcement.set(pause_word_of(next).to_string());
    };
    let lights: Vec<(&str, String, String)> = beams
        .iter()
        .map(|beam| {
            let origin = place_of(beam.light.origin);
            let rest = &beam.light.rest;
            let style = format!("{origin};transform:{rest}");
            let shape_class = shape_class_of(beam.light.shape);
            let light_class = cn(&[LIGHT_CLASS, shape_class]);
            (beam.tool.id, style, light_class)
        })
        .collect();
    let pause_label = pause_label_of(paused);
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[
        "flex w-full max-w-[28rem] flex-col items-center gap-3",
        &caller_class,
    ]);
    rsx! {
        div {
            class: root_class,
            "data-ndekoui-scene-play": play.mark(),
            onmounted: move |event| play.on_mounted(event),
            div {
                role: "group",
                aria_label: "{product_name} between the tools it connects",
                onclick: move |_| toggle_pause(),
                class: "@container relative aspect-[3/2] w-full overflow-hidden",
                svg {
                    "aria-hidden": "true",
                    "viewBox": VIEW_BOX,
                    fill: "none",
                    class: "absolute inset-0 size-full",
                    for beam in beams.iter() {
                        path {
                            key: "{beam.tool.id}",
                            "d": "{beam.path}",
                            "data-dimmed": is_dimmed(focused_id, beam.tool.id).to_string(),
                            "vector-effect": "non-scaling-stroke",
                            "stroke-width": "1.5",
                            "stroke-linecap": "round",
                            class: PATH_CLASS,
                        }
                    }
                }
                for (id, style, light_class) in lights {
                    span {
                        key: "{id}",
                        aria_hidden: "true",
                        "data-dimmed": is_dimmed(focused_id, id).to_string(),
                        class: LIGHT_TRACK_CLASS,
                        span {
                            "data-beam-light": "",
                            style,
                            class: light_class,
                        }
                    }
                }
                span { class: "absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2",
                    CompanyMark {
                        seed: product_name,
                        title: product_name,
                        class: "size-12 rounded-[14px]",
                    }
                }
                ul { aria_label: "Tools",
                    for beam in beams.iter() {
                        ToolButton {
                            key: "{beam.tool.id}",
                            tool: beam.tool,
                            product_name,
                            place: place_of(beam.point),
                            is_pinned: pinned_id() == Some(beam.tool.id),
                            is_dimmed: is_dimmed(focused_id, beam.tool.id),
                            on_pin: {
                                let id = beam.tool.id;
                                move |()| pinned_id.set(toggled_pin(pinned_id(), id))
                            },
                            on_point: move |pointed| pointed_id.set(pointed),
                        }
                    }
                }
            }
            div { class: "flex h-7 items-center",
                if !is_still {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| toggle_pause(),
                        AnimatedSize {
                            axis: SizeAxis::Width,
                            r#as: AnimatedSizeAs::Span,
                            content_class: "flex items-center",
                            Swap { swap_key: pause_key_of(paused),
                                span { class: "flex items-center gap-1.5",
                                    if paused {
                                        PlayIcon {}
                                    }
                                    if !paused {
                                        PauseIcon {}
                                    }
                                    "{pause_label}"
                                }
                            }
                        }
                    }
                }
            }
            LiveRegion { message: announcement() }
        }
    }
}

const TOOLS: [BeamTool; 6] = [
    BeamTool {
        id: "stripe",
        name: "Stripe",
        brand: BrandSlug::Stripe,
        flow: BeamFlow::In,
    },
    BeamTool {
        id: "shopify",
        name: "Shopify",
        brand: BrandSlug::Shopify,
        flow: BeamFlow::In,
    },
    BeamTool {
        id: "hubspot",
        name: "HubSpot",
        brand: BrandSlug::HubSpot,
        flow: BeamFlow::In,
    },
    BeamTool {
        id: "notion",
        name: "Notion",
        brand: BrandSlug::Notion,
        flow: BeamFlow::Out,
    },
    BeamTool {
        id: "linear",
        name: "Linear",
        brand: BrandSlug::Linear,
        flow: BeamFlow::Out,
    },
    BeamTool {
        id: "gmail",
        name: "Gmail",
        brand: BrandSlug::Gmail,
        flow: BeamFlow::Out,
    },
];

/// A product between three tools that feed it and three it feeds.
#[component]
pub fn Illustration07() -> Element {
    rsx! {
        ToolBeam { product_name: "Meridian", tools: &TOOLS }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
