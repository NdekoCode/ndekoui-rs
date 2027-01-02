use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::paint::{Shape, circle, path, rect, vector};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::Stage;

use super::data::HERO;
use super::use_gaze::{EyesScene, VIEW_SIDE};

const STROKE_WIDTH: f32 = 1.75;

/// The lines keep their width at any size of the drawing.
fn face_shapes(stroke_width: f32) -> Vec<Shape> {
    let line = theme().foreground.opacity(0.7);
    let outline = Look::new()
        .fill_none()
        .stroke(line)
        .stroke_width(px(stroke_width));
    let plate = outline.clone().fill(theme().card);
    let visor = outline.clone().fill(theme().muted);
    let light = outline
        .clone()
        .fill(theme().primary)
        .stroke(theme().primary);
    let shapes = [
        path("M48 20V12").look(outline.clone()),
        circle(48.0, 9.0, 3.5).look(light),
        rect(7.0, 41.0, 7.0, 18.0, 3.5).look(plate.clone()),
        rect(82.0, 41.0, 7.0, 18.0, 3.5).look(plate.clone()),
        rect(14.0, 20.0, 68.0, 58.0, 20.0).look(plate),
        rect(24.0, 36.0, 48.0, 24.0, 12.0).look(visor),
        path("M41 68q7 4.5 14 0").look(outline),
    ];
    let rounded = shapes.map(|shape| {
        shape
            .attribute("stroke-linecap", "round")
            .attribute("stroke-linejoin", "round")
    });
    rounded.into()
}

pub struct AgentFace {
    key: Key,
}

component!(AgentFace);
ndekoui_gpui::default_new!(AgentFace);

impl AgentFace {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentFace {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let eyes = use_hook(window, cx, || CopyValue::new(EyesScene::new()));
        let drawn = use_box(window, cx);
        let view_side = VIEW_SIDE as f32;
        let side = drawn
            .get()
            .map_or(view_side, |bounds| f32::from(bounds.size.width));
        let stroke_width = STROKE_WIDTH * view_side / side.max(1.0);
        let tile = Look::new()
            .bg(theme().foreground.opacity(0.04))
            .size_32()
            .rounded(theme().radius_2xl)
            .p_4()
            .at_container(px(768.0), |look| look.size_40());
        let face = vector(view_side, view_side)
            .look(Look::new().size_full())
            .data("aria-hidden", true)
            .shapes(face_shapes(stroke_width))
            .child(Stage::new(eyes).follows_window())
            .child(drawn.probe());
        let name = div()
            .look(
                Look::new()
                    .text_size(px(13.0))
                    .font_weight(FontWeight::MEDIUM),
            )
            .child(HERO.agent_name);
        let role = div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(HERO.agent_role);
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_shrink_0()
                    .flex_col()
                    .items_start()
                    .gap_3(),
            )
            .child(div().look(tile).child(face))
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .child(name)
                    .child(role),
            )
    }
}
