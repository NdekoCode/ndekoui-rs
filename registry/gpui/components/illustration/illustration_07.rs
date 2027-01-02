use gpui::{Bounds, Pixels, Point, Role, canvas, point};
use ndekoui_gpui::aria_interactions::use_focus_ring;
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::icons::{PauseIcon, PlayIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::lib::brand_logos::BrandSlug;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::live_region::LiveRegion;

use super::parts::canvas::{length_between, place_along, place_in, stroke_light};
use super::parts::geometry::{
    ScenePoint, degrees_of, nearest_angle_of, place_of, radians_of, rounded,
};
use super::parts::use_scene_play::use_scene_play;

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

/// The way of a light, in shares of the stage.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Light {
    Line {
        from: ScenePoint,
        to: ScenePoint,
    },
    Arc {
        centre: ScenePoint,
        /// In shares of the stage width.
        radius: f64,
        from_deg: f64,
        to_deg: f64,
    },
}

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

const LEVEL_WITHIN: f64 = 0.02;

const FLOW_MS: f64 = 2600.0;

const FLOW_STAGGER_MS: f64 = 430.0;

const LIGHT_LENGTH: f32 = 20.0;

const LIGHT_WIDTH: f32 = 2.0;

/// Where the light of a still scene waits on its way.
const REST_SHARE: f64 = 0.5;

const SHOWN_AT: f64 = 0.15;

const FADES_AT: f64 = 0.8;

fn path_look() -> Look {
    Look::new()
        .stroke(theme().foreground.opacity(0.12))
        .transition(Moves::OPACITY, 200, Curve::OutStrong)
        .when_data("dimmed=true", |look| look.opacity(0.3))
}

fn light_track_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .inset_0()
        .transition(Moves::OPACITY, 200, Curve::OutStrong)
        .when_data("dimmed=true", |look| look.opacity(0.15))
}

fn tool_look() -> Look {
    Look::new()
        .absolute()
        .flex()
        .translate(relative(-0.5), relative(-0.5))
        .cursor_pointer()
        .rounded(theme().radius_lg)
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::OutStrong)
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().background)
        })
        .active(|look| look.scale(0.97))
        .when_data("dimmed=true", |look| look.opacity(0.5))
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

fn ends_of(tool: &BeamTool, point: ScenePoint) -> (ScenePoint, ScenePoint) {
    if tool.flow == BeamFlow::In {
        return (point, HUB);
    }
    (HUB, point)
}

fn line_light_of(source: ScenePoint, target: ScenePoint) -> Light {
    Light::Line {
        from: source,
        to: target,
    }
}

fn sweep_of(from_deg: f64, to_deg: f64) -> u8 {
    if to_deg > from_deg {
        return 1;
    }
    0
}

fn turn_of(flow: BeamFlow, tool_deg: f64, hub_deg: f64) -> (f64, f64) {
    let tool_end = rounded(tool_deg);
    let hub_end = rounded(hub_deg);
    if flow == BeamFlow::Out {
        return (hub_end, tool_end);
    }
    (tool_end, hub_end)
}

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
    let view_radius = rounded(radius * VIEW_WIDTH);
    let sweep = sweep_of(tool_deg, hub_deg);
    let start = view_point_of(point);
    let end = view_point_of(HUB);
    let path = format!("M {start} A {view_radius} {view_radius} 0 0 {sweep} {end}");
    let (from_deg, to_deg) = turn_of(tool.flow, tool_deg, hub_deg);
    Beam {
        tool,
        point,
        path,
        light: Light::Arc {
            centre,
            radius,
            from_deg,
            to_deg,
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

fn beams_of(tools: &[BeamTool]) -> Vec<Beam> {
    let mut beams = column_beams_of(tools, BeamFlow::In, SOURCE_COLUMN);
    let targets = column_beams_of(tools, BeamFlow::Out, TARGET_COLUMN);
    beams.extend(targets);
    beams
}

/// The share of its way a light has done, each beam ahead of the one before it.
fn light_share_of(index: usize, elapsed_ms: f64) -> f64 {
    let lead = index as f64 * FLOW_STAGGER_MS;
    let share = (elapsed_ms + lead) / FLOW_MS;
    share.fract()
}

fn shown_share_of(index: usize, elapsed_ms: f64, is_still: bool) -> f64 {
    if is_still {
        return REST_SHARE;
    }
    light_share_of(index, elapsed_ms)
}

fn light_opacity_at(share: f64) -> f64 {
    let is_showing = share < SHOWN_AT;
    if is_showing {
        return share / SHOWN_AT;
    }
    let is_fading = share > FADES_AT;
    if is_fading {
        return (1.0 - share) / (1.0 - FADES_AT);
    }
    1.0
}

fn paint_line_light(
    from: ScenePoint,
    to: ScenePoint,
    share: f64,
    color: Hsla,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let start = place_in(bounds, from);
    let end = place_in(bounds, to);
    let middle = length_between(start, end) * share as f32;
    let tail = place_along(start, end, middle - LIGHT_LENGTH / 2.0);
    let head = place_along(start, end, middle + LIGHT_LENGTH / 2.0);
    stroke_light(tail, head, LIGHT_WIDTH, color, window);
}

fn place_on_arc(centre: Point<Pixels>, radius: f32, degrees: f64) -> Point<Pixels> {
    let angle = radians_of(degrees) as f32;
    let across = px(radius * angle.cos());
    let down = px(radius * angle.sin());
    point(centre.x + across, centre.y + down)
}

fn paint_light(light: Light, share: f64, color: Hsla, bounds: Bounds<Pixels>, window: &mut Window) {
    match light {
        Light::Line { from, to } => {
            paint_line_light(from, to, share, color, bounds, window);
        }
        Light::Arc {
            centre,
            radius,
            from_deg,
            to_deg,
        } => {
            let centre = place_in(bounds, centre);
            let radius = f32::from(bounds.size.width) * radius as f32;
            let middle_deg = from_deg + (to_deg - from_deg) * share;
            let half_turn = f64::from(LIGHT_LENGTH / 2.0 / radius);
            let half_deg = degrees_of(half_turn) * (to_deg - from_deg).signum();
            let tail = place_on_arc(centre, radius, middle_deg - half_deg);
            let head = place_on_arc(centre, radius, middle_deg + half_deg);
            stroke_light(tail, head, LIGHT_WIDTH, color, window);
        }
    }
}

fn light_canvas(light: Light, share: f64, opacity: f64) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let color = theme().primary.opacity(opacity as f32);
            paint_light(light, share, color, bounds, window);
        },
    )
    .size_full()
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

struct ToolButton {
    key: Key,
    tool: BeamTool,
    product_name: &'static str,
    place: Look,
    is_pinned: bool,
    is_dimmed: bool,
    on_pin: EventHandler<()>,
    on_point: EventHandler<Option<&'static str>>,
}

component!(ToolButton);

impl ToolButton {
    #[track_caller]
    pub fn new(tool: BeamTool) -> Self {
        Self {
            key: Key::here(),
            tool,
            product_name: "",
            place: Look::new(),
            is_pinned: false,
            is_dimmed: false,
            on_pin: Callback::new(|_| {}),
            on_point: Callback::new(|_| {}),
        }
    }

    pub fn product_name(mut self, product_name: &'static str) -> Self {
        self.product_name = product_name;
        self
    }

    pub fn place(mut self, place: Look) -> Self {
        self.place = place;
        self
    }

    pub fn is_pinned(mut self, is_pinned: bool) -> Self {
        self.is_pinned = is_pinned;
        self
    }

    pub fn is_dimmed(mut self, is_dimmed: bool) -> Self {
        self.is_dimmed = is_dimmed;
        self
    }

    pub fn on_pin(mut self, on_pin: impl Fn(()) + 'static) -> Self {
        self.on_pin = Callback::new(on_pin);
        self
    }

    pub fn on_point(mut self, on_point: impl Fn(Option<&'static str>) + 'static) -> Self {
        self.on_point = Callback::new(on_point);
        self
    }
}

impl RenderOnce for ToolButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            tool,
            product_name,
            place,
            is_pinned,
            is_dimmed,
            on_pin,
            on_point,
            ..
        } = self;

        let ring = use_focus_ring(window, cx);
        let id = tool.id;
        let point_with_mouse = {
            let on_point = on_point.clone();
            move |event: PointerEvent, pointed: Option<&'static str>| {
                let is_mouse = event.pointer_type() == "mouse";
                if is_mouse {
                    on_point.call(pointed);
                }
            }
        };
        div().look(Look::new().absolute().inset_0()).child(
            html::button()
                .look(cn([place, tool_look()]))
                .aria_pressed(is_pinned)
                .aria_label(tool_label_of(&tool, product_name))
                .data("dimmed=true", is_dimmed)
                .on_click(move |_| {
                    stop_propagation();
                    on_pin.call(());
                })
                .on_pointer_enter({
                    let point_with_mouse = point_with_mouse.clone();
                    move |event| point_with_mouse(event, Some(id))
                })
                .on_pointer_leave(move |event| point_with_mouse(event, None))
                .on_focus({
                    let on_point = on_point.clone();
                    let ring = ring.clone();
                    move |_| {
                        ring.focus();
                        if ring.is_focus_visible() {
                            on_point.call(Some(id));
                        }
                    }
                })
                .on_blur(move |_| {
                    ring.blur();
                    on_point.call(None);
                })
                .child(BrandTile::new().brand(tool.brand).size(BrandTileSize::Xl)),
        )
    }
}

struct ToolBeam {
    key: Key,
    product_name: &'static str,
    tools: &'static [BeamTool],
    look: Option<Look>,
}

component!(ToolBeam);

#[allow(dead_code)]
impl ToolBeam {
    #[track_caller]
    pub fn new(tools: &'static [BeamTool]) -> Self {
        Self {
            key: Key::here(),
            product_name: "",
            tools,
            look: None,
        }
    }

    pub fn product_name(mut self, product_name: &'static str) -> Self {
        self.product_name = product_name;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for ToolBeam {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            product_name,
            tools,
            look,
            ..
        } = self;

        let play = use_scene_play(window, cx);
        let is_paused = use_signal(window, cx, || false);
        let pointed_id = use_signal(window, cx, || None::<&'static str>);
        let pinned_id = use_signal(window, cx, || None::<&'static str>);
        let announcement = use_signal(window, cx, String::new);
        let beams = use_hook(window, cx, || beams_of(tools));
        let paused = is_paused();
        let focused_id = pointed_id().or(pinned_id());
        let is_flowing = play.is_playing && !paused;
        let elapsed_ms = use_running_time(window, cx, is_flowing);
        let is_still = play.is_still;
        let toggle_pause = {
            let announcement = announcement.clone();
            move || {
                if is_still {
                    return;
                }
                let next = !is_paused();
                is_paused.set(next);
                announcement.set(pause_word_of(next).to_string());
            }
        };
        let pause_label = pause_label_of(paused);
        let caller_look = look.unwrap_or_default();
        let root_look = cn([
            Look::new()
                .flex()
                .w_full()
                .max_w(rems(28.0))
                .flex_col()
                .items_center()
                .gap_3(),
            caller_look,
        ]);
        div()
            .look(root_look)
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .container()
                            .relative()
                            .aspect_ratio(3.0 / 2.0)
                            .w_full()
                            .overflow_hidden(),
                    )
                    .role(Role::Group)
                    .aria_label(format!("{product_name} between the tools it connects"))
                    .on_click({
                        let toggle_pause = toggle_pause.clone();
                        move |_| toggle_pause()
                    })
                    .child(
                        paint::vector_in(VIEW_BOX)
                            .look(Look::new().absolute().inset_0().size_full())
                            .shapes(beams.iter().map(|beam| {
                                paint::path(&beam.path)
                                    .look(cn([Look::new().stroke_width(px(1.5)), path_look()]))
                                    .attribute("fill", "none")
                                    .attribute("vector-effect", "non-scaling-stroke")
                                    .attribute("stroke-linecap", "round")
                                    .data("dimmed=true", is_dimmed(focused_id, beam.tool.id))
                            })),
                    )
                    .children(beams.iter().enumerate().map(|(index, beam)| {
                        let id = beam.tool.id;
                        let share = shown_share_of(index, elapsed_ms, is_still);
                        let opacity = light_opacity_at(share);
                        div()
                            .id(id)
                            .look(light_track_look())
                            .data("dimmed=true", is_dimmed(focused_id, id))
                            .child(light_canvas(beam.light, share, opacity))
                    }))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .absolute()
                                    .top_1_2()
                                    .left_1_2()
                                    .translate(relative(-0.5), relative(-0.5)),
                            )
                            .child(
                                CompanyMark::new()
                                    .look(Look::new().size_12().rounded(px(14.0)))
                                    .seed(product_name)
                                    .title(product_name),
                            ),
                    )
                    .child(
                        html::tag()
                            .look(Look::new().absolute().inset_0())
                            .role(Role::List)
                            .aria_label("Tools")
                            .children(beams.iter().map(|beam| {
                                ToolButton::new(beam.tool)
                                    .key(beam.tool.id)
                                    .product_name(product_name)
                                    .place(place_of(beam.point))
                                    .is_pinned(pinned_id() == Some(beam.tool.id))
                                    .is_dimmed(is_dimmed(focused_id, beam.tool.id))
                                    .on_pin({
                                        let id = beam.tool.id;
                                        {
                                            let pinned_id = pinned_id.clone();
                                            move |()| pinned_id.set(toggled_pin(pinned_id(), id))
                                        }
                                    })
                                    .on_point({
                                        let pointed_id = pointed_id.clone();
                                        move |pointed| pointed_id.set(pointed)
                                    })
                            })),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_7().items_center())
                    .when(!is_still, |parent| {
                        parent.child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| toggle_pause())
                                .child(
                                    AnimatedSize::new()
                                        .axis(SizeAxis::Width)
                                        .r#as(AnimatedSizeAs::Span)
                                        .content_look(Look::new().flex().items_center())
                                        .child(Swap::new().swap_key(pause_key_of(paused)).content(
                                            move || {
                                                div()
                                                    .look(
                                                        Look::new().flex().items_center().gap_1p5(),
                                                    )
                                                    .when(paused, |parent| {
                                                        parent.child(PlayIcon::new())
                                                    })
                                                    .when(!paused, |parent| {
                                                        parent.child(PauseIcon::new())
                                                    })
                                                    .child(pause_label)
                                            },
                                        )),
                                ),
                        )
                    }),
            )
            .child(LiveRegion::new().message(announcement()))
            .child(play.probe())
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

pub struct Illustration07 {
    key: Key,
}

component!(Illustration07);
ndekoui_gpui::default_new!(Illustration07);

#[allow(dead_code)]
impl Illustration07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Illustration07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ToolBeam::new(&TOOLS).product_name("Meridian")
    }
}
