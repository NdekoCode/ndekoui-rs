use ndekoui_gpui::frames::use_page_scroll;
use ndekoui_gpui::motion::{ScrollContainer, SpringOptions, use_spring_value};
use ndekoui_gpui::prelude::*;

const DEFAULT_STIFFNESS: f64 = 200.0;

const DEFAULT_DAMPING: f64 = 50.0;

const DEFAULT_REST_DELTA: f64 = 0.001;

fn spring_of(options: SpringOptions) -> SpringOptions {
    SpringOptions {
        stiffness: options.stiffness.or(Some(DEFAULT_STIFFNESS)),
        damping: options.damping.or(Some(DEFAULT_DAMPING)),
        rest_delta: options.rest_delta.or(Some(DEFAULT_REST_DELTA)),
        ..options
    }
}

pub struct ScrollProgress {
    key: Key,
    look: Look,
    spring_options: SpringOptions,
    container_ref: Option<ScrollContainer>,
}

component!(ScrollProgress);
ndekoui_gpui::default_new!(ScrollProgress);

impl ScrollProgress {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            spring_options: SpringOptions::NONE,
            container_ref: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn spring_options(mut self, spring_options: SpringOptions) -> Self {
        self.spring_options = spring_options;
        self
    }

    pub fn container_ref(mut self, container: ScrollContainer) -> Self {
        self.container_ref = Some(container);
        self
    }
}

impl RenderOnce for ScrollProgress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let container = use_page_scroll(window, cx, self.container_ref);
        let progress = use_spring_value(
            window,
            cx,
            container.y_progress(),
            spring_of(self.spring_options),
            should_reduce_motion,
        );
        let look = Look::new().left_0().right_0().top_0().h_1();
        let filled = Look::new().origin(0.0, 0.5).scale_x(progress.get() as f32);
        div().look(cn([look, self.look, filled]))
    }
}
