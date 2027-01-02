use ndekoui_gpui::prelude::*;

const TILT_SCALE: f64 = 0.9;

fn mix(from: f64, to: f64, progress: f64) -> f64 {
    let span = to - from;
    from + span * progress
}

fn tilt_style_of(should_reduce_motion: bool, progress: f64) -> Look {
    if should_reduce_motion {
        return Look::new();
    }
    let is_flat = progress >= 1.0;
    if is_flat {
        return Look::new();
    }
    let scale = mix(TILT_SCALE, 1.0, progress);
    Look::new().scale(scale as f32)
}

pub struct TiltFrame {
    key: Key,
    progress: Signal<f64>,
    children: Vec<AnyElement>,
}

component!(TiltFrame);

#[allow(dead_code)]
impl TiltFrame {
    #[track_caller]
    pub fn new(progress: Signal<f64>) -> Self {
        Self {
            key: Key::here(),
            progress,
            children: Vec::new(),
        }
    }
}

impl ParentElement for TiltFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for TiltFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            progress, children, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let style = tilt_style_of(should_reduce_motion(), progress());
        div().look(Look::new()).child(
            div()
                .look(cn([style, Look::new().origin(0.5, 0.0)]))
                .children(children),
        )
    }
}
