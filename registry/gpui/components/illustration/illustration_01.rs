use gpui::{Bounds, Empty, Pixels, Role, canvas};
use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::motion::{CubicBezier, Transition, use_moving_value};
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::mesh_tile::MeshTile;

use super::parts::canvas::{place_in, stroke_light};
use super::parts::geometry::{ScenePoint, nearest_angle_of, radians_of};
use super::parts::models::{CHATGPT, CLAUDE, DEEPSEEK, GEMINI, MISTRAL, SceneModel};
use super::parts::use_scene_frames::{SceneFrame, use_scene_frames};
use super::parts::use_scene_play::use_scene_play;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Link {
    index: usize,
    angle: f64,
}

const FULL_TURN_DEG: f64 = 360.0;

const TOP_OF_ORBIT_DEG: f64 = -90.0;

const DEFAULT_ORBIT_SECONDS: u32 = 48;

const DEFAULT_HAND_OVER_MS: u64 = 3200;

const HAND_WIDTH: f32 = 2.0;

const HAND_GLIDE: Transition = Transition::tween(0.7, CubicBezier::new(0.77, 0.0, 0.175, 1.0));

const CENTER: ScenePoint = ScenePoint { x: 0.5, y: 0.5 };

fn frame_look() -> Look {
    Look::new().relative().aspect_square().w_full().max_w_80()
}

fn orbit_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().border)
        .absolute()
        .inset(relative(0.12))
        .rounded_full()
}

fn active_ring_look() -> Look {
    Look::new()
        .ring(px(1.5), theme().primary)
        .absolute()
        .inset_neg_1()
        .rounded(px(14.0))
        .opacity(0.0)
        .transition(Moves::OPACITY, 300, Curve::OutStrong)
        .when_data("active=true", |look| look.opacity(1.0))
}

fn agent_look() -> Look {
    Look::new()
        .absolute()
        .top_1_2()
        .left_1_2()
        .size_12()
        .translate(relative(-0.5), relative(-0.5))
        .rounded(px(14.0))
}

fn via_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .absolute()
        .top_1_2()
        .left_1_2()
        .mt_9()
        .flex()
        .h_6()
        .translate_x(relative(-0.5))
        .items_center()
        .gap_1()
        .rounded_full()
        .px_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .whitespace_nowrap()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn slot_angle_of(index: usize, count: usize) -> f64 {
    let step = FULL_TURN_DEG / count as f64;
    let turned = step * index as f64;
    TOP_OF_ORBIT_DEG + turned
}

fn point_on_orbit(degrees: f64) -> ScenePoint {
    let angle = radians_of(degrees);
    ScenePoint {
        x: 0.5 + angle.cos() * 0.5,
        y: 0.5 + angle.sin() * 0.5,
    }
}

fn slot_place_of(index: usize, count: usize, turn: f64) -> Look {
    let degrees = slot_angle_of(index, count) + turn;
    let point = point_on_orbit(degrees);
    let left = relative(point.x as f32);
    let top = relative(point.y as f32);
    Look::new().left(left).top(top)
}

fn orbit_turn_of(elapsed_ms: f64, orbit_seconds: u32) -> f64 {
    let orbit_ms = f64::from(orbit_seconds) * 1000.0;
    let share = (elapsed_ms / orbit_ms).fract();
    share * FULL_TURN_DEG
}

/// The light from the agent to the model in use.
fn hand_canvas(degrees: f64) -> impl IntoElement {
    let end = point_on_orbit(degrees);
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window, _| {
            let tail = place_in(bounds, CENTER);
            let head = place_in(bounds, end);
            stroke_light(tail, head, HAND_WIDTH, theme().primary, window);
        },
    )
    .absolute()
    .inset_0()
}

fn hand_overs_of(count: usize, hold_ms: u64) -> Vec<SceneFrame<usize>> {
    let frame_count = count.max(1);
    (0..frame_count)
        .map(|index| SceneFrame {
            state: index,
            hold_ms,
        })
        .collect()
}

fn label_of(agent_name: &str, models: &[SceneModel], active: &SceneModel) -> String {
    let names: Vec<&str> = models.iter().map(|model| model.name).collect();
    let list = names.join(", ");
    let using = active.name;
    format!("{agent_name} can hand a step to {list}. It is using {using}")
}

fn link_after(last: Link, active_index: usize, slot_count: usize) -> Link {
    let has_handed_over = last.index != active_index;
    if !has_handed_over {
        return last;
    }
    let target = slot_angle_of(active_index, slot_count);
    let angle = nearest_angle_of(target, last.angle);
    Link {
        index: active_index,
        angle,
    }
}

struct ModelOrbit {
    key: Key,
    agent_name: &'static str,
    models: &'static [SceneModel],
    hand_over_ms: u64,
    orbit_seconds: u32,
    look: Option<Look>,
}

component!(ModelOrbit);

#[allow(dead_code)]
impl ModelOrbit {
    #[track_caller]
    pub fn new(models: &'static [SceneModel]) -> Self {
        Self {
            key: Key::here(),
            agent_name: "",
            models,
            hand_over_ms: DEFAULT_HAND_OVER_MS,
            orbit_seconds: DEFAULT_ORBIT_SECONDS,
            look: None,
        }
    }

    pub fn agent_name(mut self, agent_name: &'static str) -> Self {
        self.agent_name = agent_name;
        self
    }

    pub fn hand_over_ms(mut self, hand_over_ms: u64) -> Self {
        self.hand_over_ms = hand_over_ms;
        self
    }

    pub fn orbit_seconds(mut self, orbit_seconds: u32) -> Self {
        self.orbit_seconds = orbit_seconds;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for ModelOrbit {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            agent_name,
            models,
            hand_over_ms,
            orbit_seconds,
            look,
            ..
        } = self;

        let play = use_scene_play(window, cx);
        let count = models.len();
        let slot_count = count.max(1);
        let hand_overs = use_hook(window, cx, || hand_overs_of(count, hand_over_ms));
        let active_index =
            use_scene_frames(window, cx, &hand_overs, play.is_playing, play.is_still);
        let link = use_hook(window, cx, || {
            CopyValue::new(Link {
                index: 0,
                angle: TOP_OF_ORBIT_DEG,
            })
        });
        let last = *link.peek();
        let current = link_after(last, active_index, slot_count);
        link.set(current);
        let Some(active) = models.get(active_index) else {
            return Empty.into_any_element();
        };
        let names: Vec<String> = models.iter().map(|model| model.name.to_string()).collect();
        let label = label_of(agent_name, models, active);
        let elapsed_ms = use_running_time(window, cx, play.is_playing);
        let turn = orbit_turn_of(elapsed_ms, orbit_seconds);
        let hand_angle = use_moving_value(window, cx, current.angle, &HAND_GLIDE, 0.0);
        let caller_look = look.unwrap_or_default();
        let own_frame_look = cn([frame_look(), caller_look]);
        div()
            .look(own_frame_look)
            .role(Role::Image)
            .aria_label(label)
            .child(
                div()
                    .look(orbit_look())
                    .child(hand_canvas(hand_angle + turn))
                    .children(models.iter().enumerate().map(|(index, model)| {
                        div()
                            .id(model.id)
                            .look(cn([
                                slot_place_of(index, count, turn),
                                Look::new()
                                    .absolute()
                                    .translate(relative(-0.5), relative(-0.5)),
                            ]))
                            .child(
                                div()
                                    .look(Look::new().relative().block())
                                    .child(
                                        div()
                                            .look(active_ring_look())
                                            .data("active=true", index == active_index),
                                    )
                                    .child(
                                        BrandTile::new()
                                            .brand(model.brand)
                                            .size(BrandTileSize::Xxl),
                                    ),
                            )
                    })),
            )
            .child(
                MeshTile::new()
                    .look(agent_look())
                    .seed(agent_name)
                    .color(theme().primary),
            )
            .child(
                div()
                    .look(via_look())
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("via"),
                    )
                    .child(
                        WordRoll::new()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .text(active.name)
                            .labels(names),
                    ),
            )
            .child(play.probe())
            .into_any_element()
    }
}

const MODELS: [SceneModel; 5] = [CLAUDE, CHATGPT, GEMINI, MISTRAL, DEEPSEEK];

pub struct Illustration01 {
    key: Key,
}

component!(Illustration01);
ndekoui_gpui::default_new!(Illustration01);

#[allow(dead_code)]
impl Illustration01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Illustration01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ModelOrbit::new(&MODELS).agent_name("Router")
    }
}
