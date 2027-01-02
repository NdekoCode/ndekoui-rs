use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

struct Spot {
    x: f32,
    y: f32,
}

const MAP_WIDTH: f32 = 240.0;

const MAP_HEIGHT: f32 = 152.0;

const LEFT_PANEL: &str = "24,34 88,22 88,126 24,138";
const MIDDLE_PANEL: &str = "88,22 152,34 152,138 88,126";
const RIGHT_PANEL: &str = "152,34 216,22 216,126 152,138";

const CONTOURS: [&str; 5] = [
    "M28 62C44 54 62 60 86 48",
    "M28 84C46 78 60 86 86 74",
    "M92 104C110 96 128 108 150 100",
    "M156 110C174 100 190 106 214 94",
    "M156 82C176 74 194 80 214 70",
];

const WALKED: &str = "M44 112C56 98 66 100 74 88S82 72 86 68";

const LOST: &str = "M86 68C100 60 112 76 126 70S146 52 160 56S186 66 194 50";

const BREAK_POINT: Spot = Spot { x: 86.0, y: 68.0 };

const END_POINT: Spot = Spot { x: 194.0, y: 50.0 };

const PIN: &str = "M0 0C-2-4-6-7-6-11A6 6 0 1 1 6-11C6-7 2-4 0 0Z";

const PIN_WIDTH: f32 = 12.0;

const PIN_HEIGHT: f32 = 17.0;

/// The box of the pin, whose tip is at 0,0.
const PIN_VIEW_BOX: &str = "-6 -17 12 17";

const EASE_IN_OUT: Curve = Curve::Bezier(0.42, 0.0, 0.58, 1.0);

const FADE_MS: u64 = 200;

const PIN_ARRIVE_DELAY_MS: u64 = 500;

fn opacity_of(is_shown: bool) -> f32 {
    if is_shown {
        return 1.0;
    }
    0.0
}

fn trail_look_of(is_found: bool, should_reduce_motion: bool) -> Look {
    let opacity = opacity_of(is_found);
    let hidden_share = 1.0 - opacity;
    let look = Look::new()
        .opacity(opacity)
        .stroke_dash(&[1.0, 2.0])
        .stroke_offset(hidden_share);
    if should_reduce_motion {
        return look
            .stroke_offset(0.0)
            .transition(Moves::OPACITY, FADE_MS, EASE_IN_OUT);
    }
    let draws = Moves::OPACITY | Moves::SIZE;
    if is_found {
        return look.transition(draws, 700, Curve::OutStrong);
    }
    look.transition(draws, 150, EASE_IN_OUT)
}

fn break_look_of(is_found: bool) -> Look {
    Look::new()
        .opacity(opacity_of(!is_found))
        .transition(Moves::OPACITY, FADE_MS, EASE_IN_OUT)
}

fn pin_look_of(is_found: bool, should_reduce_motion: bool) -> Look {
    let look = Look::new().opacity(opacity_of(is_found)).origin(0.5, 1.0);
    if should_reduce_motion {
        return look.transition(Moves::OPACITY, FADE_MS, EASE_IN_OUT);
    }
    let moves = Moves::OPACITY | Moves::MOVE;
    if is_found {
        return look
            .scale(1.0)
            .transition(moves, 300, Curve::OutStrong)
            .transition_delay(PIN_ARRIVE_DELAY_MS);
    }
    look.scale(0.8).transition(moves, 120, EASE_IN_OUT)
}

/// The pin stands over the map, its tip on the end of the trail.
fn pin_place_look() -> Look {
    Look::new()
        .absolute()
        .left(relative((END_POINT.x - PIN_WIDTH / 2.0) / MAP_WIDTH))
        .top(relative((END_POINT.y - PIN_HEIGHT) / MAP_HEIGHT))
        .w(relative(PIN_WIDTH / MAP_WIDTH))
        .h(relative(PIN_HEIGHT / MAP_HEIGHT))
}

pub struct TrailMap {
    key: Key,
    is_found: bool,
}

component!(TrailMap);
ndekoui_gpui::default_new!(TrailMap);

#[allow(dead_code)]
impl TrailMap {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_found: false,
        }
    }

    pub fn is_found(mut self, is_found: bool) -> Self {
        self.is_found = is_found;
        self
    }
}

impl RenderOnce for TrailMap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_found, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduces_motion = should_reduce_motion();
        let trail_look = trail_look_of(is_found, reduces_motion);
        let break_look = break_look_of(is_found);
        let pin_look = pin_look_of(is_found, reduces_motion);
        paint::vector(MAP_WIDTH, MAP_HEIGHT)
            .look(
                Look::new()
                    .w_full()
                    .max_w(rems(17.0))
                    .aspect_ratio(MAP_WIDTH / MAP_HEIGHT)
                    .overflow_visible(),
            )
            .data("aria-hidden", true)
            .shape(
                paint::ellipse(120.0, 144.0, 96.0, 5.0)
                    .look(Look::new().fill(theme().foreground.opacity(0.05))),
            )
            .shape(
                paint::points("polygon", LEFT_PANEL)
                    .look(cn([
                        Look::new().stroke_width(px(1.0)),
                        Look::new().fill(theme().card).stroke(theme().border),
                    ]))
                    .attribute("vector-effect", "non-scaling-stroke"),
            )
            .shape(
                paint::points("polygon", MIDDLE_PANEL)
                    .look(cn([
                        Look::new().stroke_width(px(1.0)),
                        Look::new().fill(theme().card).stroke(theme().border),
                    ]))
                    .attribute("vector-effect", "non-scaling-stroke"),
            )
            .shape(
                paint::points("polygon", MIDDLE_PANEL)
                    .look(Look::new().fill(theme().foreground.opacity(0.045))),
            )
            .shape(
                paint::points("polygon", RIGHT_PANEL)
                    .look(cn([
                        Look::new().stroke_width(px(1.0)),
                        Look::new().fill(theme().card).stroke(theme().border),
                    ]))
                    .attribute("vector-effect", "non-scaling-stroke"),
            )
            .shapes(CONTOURS.into_iter().map(|contour| {
                paint::path(contour)
                    .look(cn([
                        Look::new().stroke_width(px(1.0)),
                        Look::new().stroke(theme().foreground.opacity(0.1)),
                    ]))
                    .attribute("fill", "none")
                    .attribute("vector-effect", "non-scaling-stroke")
            }))
            .shape(
                paint::path(LOST)
                    .look(cn([
                        Look::new().stroke_dash(&[2.0, 5.0]),
                        Look::new().stroke_width(px(1.5)),
                        Look::new().stroke(theme().foreground.opacity(0.2)),
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round"),
            )
            .shape(
                paint::path(WALKED)
                    .look(cn([
                        Look::new().stroke_width(px(2.5)),
                        Look::new().stroke(theme().primary),
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round"),
            )
            .shape(
                paint::path(LOST)
                    .look(cn([
                        Look::new().stroke_width(px(2.5)),
                        Look::new().stroke(theme().primary),
                        trail_look,
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("pathLength", "1"),
            )
            .shape(
                paint::circle(BREAK_POINT.x, BREAK_POINT.y, 3.5).look(cn([
                    Look::new().stroke_width(px(1.5)),
                    Look::new()
                        .fill(theme().background)
                        .stroke(theme().foreground.opacity(0.4)),
                    break_look,
                ])),
            )
            .shape(paint::circle(44.0, 112.0, 5.0).look(Look::new().fill(theme().primary)))
            .shape(
                paint::circle(44.0, 112.0, 2.0).look(Look::new().fill(theme().primary_foreground)),
            )
            .child(
                paint::vector_in(PIN_VIEW_BOX)
                    .look(cn([pin_place_look(), pin_look]))
                    .shape(paint::path(PIN).look(Look::new().fill(theme().primary)))
                    .shape(
                        paint::circle(0.0, -11.0, 2.2)
                            .look(Look::new().fill(theme().primary_foreground)),
                    ),
            )
    }
}
