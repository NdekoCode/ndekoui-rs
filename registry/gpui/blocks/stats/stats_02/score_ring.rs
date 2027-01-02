use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::number_text;

const VIEW: i32 = 120;

const CENTRE: i32 = VIEW / 2;

const RADIUS: i32 = 52;

const STROKE_WIDTH: i32 = 8;

const CIRCUMFERENCE: f64 = 2.0 * std::f64::consts::PI * RADIUS as f64;

fn open_length_of(score: i32, max: i32) -> f64 {
    let ratio = f64::from(score) / f64::from(max);
    let at_least_none = f64::from(0).max(ratio);
    let share = f64::from(1).min(at_least_none);
    let open = f64::from(1) - share;
    CIRCUMFERENCE * open
}

fn eased_of(should_reduce_motion: bool) -> Look {
    if should_reduce_motion {
        return Look::new().no_transition();
    }
    Look::new().transition(Moves::SIZE, 1100, Curve::OutStrong)
}

pub struct ScoreRing {
    key: Key,
    score: i32,
    max: i32,
    should_reduce_motion: bool,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(ScoreRing);
ndekoui_gpui::default_new!(ScoreRing);

#[allow(dead_code)]
impl ScoreRing {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            score: 0,
            max: 0,
            should_reduce_motion: false,
            look: None,
            children: Vec::new(),
        }
    }

    pub fn score(mut self, score: i32) -> Self {
        self.score = score;
        self
    }

    pub fn max(mut self, max: i32) -> Self {
        self.max = max;
        self
    }

    pub fn should_reduce_motion(mut self, should_reduce_motion: bool) -> Self {
        self.should_reduce_motion = should_reduce_motion;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for ScoreRing {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ScoreRing {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            score,
            max,
            should_reduce_motion,
            look,
            children,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        let look = cn([
            Look::new()
                .relative()
                .flex()
                .size_32()
                .flex_shrink_0()
                .items_center()
                .justify_center(),
            caller_looks,
        ]);
        let view_box = format!("0 0 {VIEW} {VIEW}");
        let stroke_dasharray = number_text(CIRCUMFERENCE);
        let stroke_dashoffset = number_text(open_length_of(score, max));
        let look_2 = cn([
            Look::new().stroke(theme().primary),
            eased_of(should_reduce_motion),
        ]);
        div()
            .look(look)
            .child(
                paint::vector_in(&view_box)
                    .look(Look::new().absolute().inset_0().size_full().rotate(-90.0))
                    .data("aria-hidden", true)
                    .shape(
                        paint::circle(CENTRE as f32, CENTRE as f32, RADIUS as f32)
                            .look(Look::new().stroke(theme().foreground.opacity(0.1)))
                            .attribute("fill", "none")
                            .attribute("stroke-width", STROKE_WIDTH),
                    )
                    .shape(
                        paint::circle(CENTRE as f32, CENTRE as f32, RADIUS as f32)
                            .look(look_2)
                            .attribute("fill", "none")
                            .attribute("stroke-width", STROKE_WIDTH)
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-dasharray", stroke_dasharray)
                            .attribute("stroke-dashoffset", stroke_dashoffset),
                    ),
            )
            .children(children)
    }
}
