use ndekoui_gpui::look::{Animation, Keyframes, Pose};
use ndekoui_gpui::prelude::*;

/// The band crosses from before the bar to after it.
const SWEEP: Keyframes = Keyframes {
    ms: 1100,
    is_endless: true,
    curve: Curve::Linear,
    pose: sweep_pose_of,
};

fn sweep_pose_of(time: f32) -> Pose {
    Pose {
        x_share: time * 3.0 - 1.0,
        ..Pose::REST
    }
}

fn landing_look_of(should_reduce_motion: bool) -> Look {
    let look = Look::new();
    if should_reduce_motion {
        return look
            .transition(Moves::OPACITY, 200, Curve::OutStrong)
            .starting(|look| look.opacity(0.0));
    }
    look.origin(0.0, 0.5)
        .transition(Moves::OPACITY | Moves::MOVE, 280, Curve::OutStrong)
        .starting(|look| look.opacity(0.0).scale(1.04))
}

fn bar_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.07))
        .relative()
        .block()
        .h_3()
        .overflow_hidden()
        .rounded_full()
}

fn band_look() -> Look {
    Look::new()
        .gradient(
            90.0,
            &[
                (theme().foreground.opacity(0.0), 0.0),
                (theme().foreground.opacity(0.1), 0.5),
                (theme().foreground.opacity(0.0), 1.0),
            ],
        )
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .w_1_2()
}

pub struct ShimmerBar {
    key: Key,
    is_active: bool,
    look: Look,
}

component!(ShimmerBar);
ndekoui_gpui::default_new!(ShimmerBar);

#[allow(dead_code)]
impl ShimmerBar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_active: false,
            look: Look::new(),
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ShimmerBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_active, look, ..
        } = self;

        let sweeps = is_active && !prefers_reduced_motion(cx);
        let looks = cn([bar_look(), look]);
        div().look(looks).data("aria-hidden", true).child(
            div().look(band_look()).when(sweeps, |band| {
                band.look(Look::new().animate(Animation::Custom(SWEEP)))
            }),
        )
    }
}

pub struct LandedValue {
    key: Key,
    is_landing: bool,
    children: Vec<AnyElement>,
}

component!(LandedValue);
ndekoui_gpui::default_new!(LandedValue);

#[allow(dead_code)]
impl LandedValue {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_landing: false,
            children: Vec::new(),
        }
    }

    pub fn is_landing(mut self, is_landing: bool) -> Self {
        self.is_landing = is_landing;
        self
    }
}

impl ParentElement for LandedValue {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for LandedValue {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_landing,
            children,
            ..
        } = self;

        let look = match is_landing {
            true => landing_look_of(prefers_reduced_motion(cx)),
            false => Look::new(),
        };
        div().look(look).children(children)
    }
}
