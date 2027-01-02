use ndekoui_gpui::css::css_color;
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use super::data::{Direction, ShapeKind};

const SQUARE_CORNER: f32 = 0.12;

fn frame_look() -> Look {
    Look::new()
        .container()
        .relative()
        .block()
        .aspect_ratio(4.0 / 3.0)
        .w_full()
        .overflow_hidden()
}

fn background_of(color: &str) -> Look {
    Look::new().bg(css_color(color))
}

/// The side is a share of the drawing's width.
fn outline_of(kind: ShapeKind, side: f32) -> Look {
    match kind {
        ShapeKind::Circle => Look::new().rounded_full(),
        ShapeKind::Square => {
            Look::new().using(move |look, vars| look.rounded(vars.cqw(side * SQUARE_CORNER)))
        }
        ShapeKind::Arch => Look::new().rounded_t_full(),
        ShapeKind::Triangle => Look::new(),
    }
}

fn triangle_of(color: &str) -> impl IntoElement {
    paint::vector(100.0, 100.0)
        .stretched()
        .look(Look::new().block().size_full())
        .shape(
            paint::points("polygon", "50,0 100,100 0,100").look(Look::new().fill(css_color(color))),
        )
}

struct Shape {
    key: Key,
    kind: ShapeKind,
    color: &'static str,
    side: f32,
    look: Look,
}

component!(Shape);

impl Shape {
    #[track_caller]
    pub fn new(kind: ShapeKind) -> Self {
        Self {
            key: Key::here(),
            kind,
            color: "",
            side: 0.0,
            look: Look::new(),
        }
    }

    pub fn color(mut self, color: &'static str) -> Self {
        self.color = color;
        self
    }

    pub fn side(mut self, side: f32) -> Self {
        self.side = side;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Shape {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            kind,
            color,
            side,
            look,
            ..
        } = self;

        let is_triangle = kind == ShapeKind::Triangle;
        let frame = Look::new()
            .absolute()
            .using(move |look, vars| look.size(vars.cqw(side)));
        let shape = div()
            .look(cn([frame, outline_of(kind, side), look]))
            .data("aria-hidden", true);
        if is_triangle {
            return shape.child(triangle_of(color));
        }
        shape.look(background_of(color))
    }
}

pub struct DirectionArt {
    key: Key,
    direction: &'static Direction,
}

component!(DirectionArt);

#[allow(dead_code)]
impl DirectionArt {
    #[track_caller]
    pub fn new(direction: &'static Direction) -> Self {
        Self {
            key: Key::here(),
            direction,
        }
    }
}

impl RenderOnce for DirectionArt {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { direction, .. } = self;

        let [paper, ink, accent, soft] = &direction.swatches;
        let paper_style = background_of(paper.color);
        let ink_style = Look::new().text_color(css_color(ink.color));
        let type_look = cn([
            Look::new()
                .absolute()
                .using(|look, vars| {
                    look.left(vars.cqw(8.0))
                        .top(vars.cqw(6.0))
                        .text_size(vars.cqw(30.0))
                })
                .line_height(relative(1.0))
                .font_weight(FontWeight::SEMIBOLD),
            direction.display.look(),
        ]);
        div()
            .look(cn([paper_style, frame_look()]))
            .data("aria-hidden", true)
            .child(div().look(cn([ink_style, type_look])).child("Aa"))
            .child(
                Shape::new(direction.shapes[0])
                    .look(
                        Look::new()
                            .using(|look, vars| look.right(vars.cqw(24.0)).top(vars.cqw(10.0))),
                    )
                    .side(22.0)
                    .color(accent.color),
            )
            .child(
                Shape::new(direction.shapes[1])
                    .look(
                        Look::new()
                            .using(|look, vars| look.right(vars.cqw(7.0)).top(vars.cqw(22.0))),
                    )
                    .side(16.0)
                    .color(soft.color),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .absolute()
                            .using(|look, vars| {
                                look.left(vars.cqw(8.0))
                                    .right(vars.cqw(8.0))
                                    .bottom(vars.cqw(8.0))
                            })
                            .flex()
                            .using(|look, vars| look.h(vars.cqw(11.0)).gap(vars.cqw(2.0))),
                    )
                    .children(direction.swatches.iter().map(|swatch| {
                        div().id(swatch.name).look(cn([
                            background_of(swatch.color),
                            Look::new()
                                .ring(theme().hairline, black().opacity(0.1))
                                .flex_1()
                                .using(|look, vars| look.rounded(vars.cqw(2.0))),
                        ]))
                    })),
            )
    }
}

struct ResultFrame {
    key: Key,
    direction: &'static Direction,
    children: Vec<AnyElement>,
}

component!(ResultFrame);

impl ResultFrame {
    #[track_caller]
    pub fn new(direction: &'static Direction) -> Self {
        Self {
            key: Key::here(),
            direction,
            children: Vec::new(),
        }
    }
}

impl ParentElement for ResultFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ResultFrame {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            direction,
            children,
            ..
        } = self;

        let [paper, ..] = &direction.swatches;
        let style = background_of(paper.color);
        div()
            .look(cn([style, frame_look()]))
            .data("aria-hidden", true)
            .children(children)
    }
}

struct SplitResult {
    key: Key,
    direction: &'static Direction,
}

component!(SplitResult);

impl SplitResult {
    #[track_caller]
    pub fn new(direction: &'static Direction) -> Self {
        Self {
            key: Key::here(),
            direction,
        }
    }
}

impl RenderOnce for SplitResult {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { direction, .. } = self;

        let [_, _, accent, soft] = &direction.swatches;
        ResultFrame::new(direction)
            .child(
                div().look(cn([
                    background_of(accent.color),
                    Look::new()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_0()
                        .w(relative(0.46)),
                ])),
            )
            .child(
                Shape::new(direction.shapes[0])
                    .look(
                        Look::new()
                            .using(|look, vars| look.right(vars.cqw(10.0)).top(vars.cqw(22.0))),
                    )
                    .side(28.0)
                    .color(soft.color),
            )
    }
}

struct TypeResult {
    key: Key,
    direction: &'static Direction,
}

component!(TypeResult);

impl TypeResult {
    #[track_caller]
    pub fn new(direction: &'static Direction) -> Self {
        Self {
            key: Key::here(),
            direction,
        }
    }
}

impl RenderOnce for TypeResult {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { direction, .. } = self;

        let [_, ink, accent, _] = &direction.swatches;
        let ink_style = Look::new().text_color(css_color(ink.color));
        let type_look = cn([
            Look::new()
                .absolute()
                .using(|look, vars| {
                    look.left(vars.cqw(10.0))
                        .top(vars.cqw(12.0))
                        .text_size(vars.cqw(40.0))
                })
                .line_height(relative(1.0))
                .font_weight(FontWeight::SEMIBOLD),
            direction.display.look(),
        ]);
        ResultFrame::new(direction)
            .child(div().look(cn([ink_style, type_look])).child("Ab"))
            .child(
                div().look(cn([
                    background_of(accent.color),
                    Look::new()
                        .absolute()
                        .using(|look, vars| {
                            look.left(vars.cqw(10.0))
                                .right(vars.cqw(10.0))
                                .bottom(vars.cqw(12.0))
                                .h(vars.cqw(5.0))
                        })
                        .rounded_full(),
                ])),
            )
    }
}

struct PosterResult {
    key: Key,
    direction: &'static Direction,
}

component!(PosterResult);

impl PosterResult {
    #[track_caller]
    pub fn new(direction: &'static Direction) -> Self {
        Self {
            key: Key::here(),
            direction,
        }
    }
}

impl RenderOnce for PosterResult {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { direction, .. } = self;

        let [_, ink, accent, soft] = &direction.swatches;
        ResultFrame::new(direction)
            .child(
                div().look(cn([
                    background_of(accent.color),
                    Look::new()
                        .absolute()
                        .using(|look, vars| {
                            look.left(vars.cqw(14.0))
                                .right(vars.cqw(14.0))
                                .top(vars.cqw(10.0))
                                .bottom_0()
                        })
                        .rounded_t_full(),
                ])),
            )
            .child(
                div().look(cn([
                    background_of(soft.color),
                    Look::new()
                        .absolute()
                        .using(|look, vars| {
                            look.left(vars.cqw(26.0))
                                .top(vars.cqw(34.0))
                                .size(vars.cqw(22.0))
                        })
                        .rounded_full(),
                ])),
            )
            .child(
                div().look(cn([
                    background_of(ink.color),
                    Look::new()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .using(|look, vars| look.h(vars.cqw(10.0))),
                ])),
            )
    }
}

struct GridResult {
    key: Key,
    direction: &'static Direction,
}

component!(GridResult);

impl GridResult {
    #[track_caller]
    pub fn new(direction: &'static Direction) -> Self {
        Self {
            key: Key::here(),
            direction,
        }
    }
}

impl RenderOnce for GridResult {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { direction, .. } = self;

        let [_, ink, accent, soft] = &direction.swatches;
        let colors = [accent.color, ink.color, soft.color, accent.color];
        ResultFrame::new(direction).child(
            div()
                .look(
                    Look::new()
                        .absolute()
                        .using(|look, vars| look.inset(vars.cqw(10.0)))
                        .grid()
                        .grid_cols(2)
                        .using(|look, vars| look.gap(vars.cqw(3.0))),
                )
                .children(colors.iter().enumerate().map(|(index, color)| {
                    div().id(index).look(cn([
                        background_of(color),
                        Look::new().using(|look, vars| look.rounded(vars.cqw(4.0))),
                    ]))
                })),
        )
    }
}

struct BarsResult {
    key: Key,
    direction: &'static Direction,
}

component!(BarsResult);

impl BarsResult {
    #[track_caller]
    pub fn new(direction: &'static Direction) -> Self {
        Self {
            key: Key::here(),
            direction,
        }
    }
}

impl RenderOnce for BarsResult {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { direction, .. } = self;

        let [_, ink, accent, soft] = &direction.swatches;
        ResultFrame::new(direction).child(
            div()
                .look(
                    Look::new()
                        .absolute()
                        .using(|look, vars| {
                            look.left(vars.cqw(10.0))
                                .right(vars.cqw(10.0))
                                .bottom(vars.cqw(10.0))
                        })
                        .flex()
                        .using(|look, vars| look.h(vars.cqw(50.0)))
                        .items_end()
                        .using(|look, vars| look.gap(vars.cqw(3.0))),
                )
                .child(
                    div().look(cn([
                        background_of(soft.color),
                        Look::new()
                            .h_2_5()
                            .flex_1()
                            .using(|look, vars| look.rounded(vars.cqw(2.0))),
                    ])),
                )
                .child(
                    div().look(cn([
                        background_of(accent.color),
                        Look::new()
                            .h_full()
                            .flex_1()
                            .using(|look, vars| look.rounded(vars.cqw(2.0))),
                    ])),
                )
                .child(
                    div().look(cn([
                        background_of(ink.color),
                        Look::new()
                            .h(relative(0.65))
                            .flex_1()
                            .using(|look, vars| look.rounded(vars.cqw(2.0))),
                    ])),
                ),
        )
    }
}

struct RingResult {
    key: Key,
    direction: &'static Direction,
}

component!(RingResult);

impl RingResult {
    #[track_caller]
    pub fn new(direction: &'static Direction) -> Self {
        Self {
            key: Key::here(),
            direction,
        }
    }
}

impl RenderOnce for RingResult {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { direction, .. } = self;

        let [_, ink, accent, _] = &direction.swatches;
        let ring_style = Look::new().border_color(css_color(accent.color));
        ResultFrame::new(direction)
            .child(
                div().look(cn([
                    ring_style,
                    Look::new()
                        .absolute()
                        .using(|look, vars| {
                            look.left(vars.cqw(28.0))
                                .top(vars.cqw(10.0))
                                .size(vars.cqw(44.0))
                        })
                        .rounded_full()
                        .using(|look, vars| look.border(vars.cqw(7.0))),
                ])),
            )
            .child(
                div().look(cn([
                    background_of(ink.color),
                    Look::new()
                        .absolute()
                        .using(|look, vars| {
                            look.left(vars.cqw(50.0))
                                .top(vars.cqw(32.0))
                                .size(vars.cqw(10.0))
                        })
                        .rounded_full(),
                ])),
            )
    }
}

const RESULT_ARTS: usize = 6;

pub struct ResultDrawing {
    key: Key,
    direction: &'static Direction,
    index: usize,
}

component!(ResultDrawing);

#[allow(dead_code)]
impl ResultDrawing {
    #[track_caller]
    pub fn new(direction: &'static Direction) -> Self {
        Self {
            key: Key::here(),
            direction,
            index: 0,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for ResultDrawing {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            direction, index, ..
        } = self;

        let art = index % RESULT_ARTS;
        match art {
            0 => SplitResult::new(direction).into_any_element(),
            1 => TypeResult::new(direction).into_any_element(),
            2 => PosterResult::new(direction).into_any_element(),
            3 => GridResult::new(direction).into_any_element(),
            4 => BarsResult::new(direction).into_any_element(),
            _ => RingResult::new(direction).into_any_element(),
        }
    }
}
