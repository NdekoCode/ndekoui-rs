use gpui::Role;
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::format_tokens;

use super::data::{CONTEXT_LIMIT_TOKENS, TILES};
use super::tile::Tile;

const RING_LENGTH: i32 = 100;

pub struct ContextTile {
    key: Key,
    percent: i32,
}

component!(ContextTile);
ndekoui_gpui::default_new!(ContextTile);

#[allow(dead_code)]
impl ContextTile {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            percent: 0,
        }
    }

    pub fn percent(mut self, percent: i32) -> Self {
        self.percent = percent;
        self
    }
}

impl RenderOnce for ContextTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { percent, .. } = self;

        let offset = RING_LENGTH - percent;
        let used_tokens = f64::from(percent) / 100.0 * f64::from(CONTEXT_LIMIT_TOKENS);
        let used = format_tokens(used_tokens);
        let limit = format_tokens(f64::from(CONTEXT_LIMIT_TOKENS));
        let copy = &TILES.context;
        let percent_value = f64::from(percent);
        Tile::new(copy)
            .stage_look_name(Look::new().items_center().gap_3())
            .child(
                div()
                    .look(Look::new().relative().size(rems(7.0)))
                    .role(Role::Image)
                    .aria_label(format!("Context window {percent} percent full"))
                    .child(
                        paint::vector(100.0, 100.0)
                            .look(Look::new().size_full())
                            .data("aria-hidden", true)
                            .shape(
                                paint::circle(50.0, 50.0, 44.0)
                                    .look(cn([
                                        Look::new().stroke_width(px(8.0)),
                                        Look::new().stroke(theme().foreground.opacity(0.1)),
                                    ]))
                                    .attribute("fill", "none"),
                            )
                            .shape(
                                paint::circle(50.0, 50.0, 44.0)
                                    .look(cn([
                                        Look::new().stroke_width(px(8.0)),
                                        Look::new()
                                            .stroke(theme().primary)
                                            .transition(Moves::SIZE, 700, Curve::OutStrong)
                                            .motion_reduce(|look| look.no_transition()),
                                    ]))
                                    .attribute("fill", "none")
                                    .attribute("stroke-linecap", "round")
                                    .attribute("pathLength", RING_LENGTH)
                                    .attribute("stroke-dasharray", RING_LENGTH)
                                    .attribute("stroke-dashoffset", offset)
                                    .attribute("transform", "rotate(-90 50 50)"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .absolute()
                                    .inset_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .data("aria-hidden", true)
                            .child(MotionNumber::new().value(percent_value).suffix("%")),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(format!("{used} of {limit} tokens")),
            )
    }
}
