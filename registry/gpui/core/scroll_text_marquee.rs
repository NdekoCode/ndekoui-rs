use gpui::FontWeight;
use ndekoui_gpui::frames::{ScrollRunPlan, use_box, use_page_scroll, use_scroll_run};
use ndekoui_gpui::motion::{Carry, InViewOptions, ScrollContainer, use_in_view_within};
use ndekoui_gpui::prelude::*;

#[allow(dead_code, reason = "an app runs its text one way or the other")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollTextMarqueeDirection {
    #[default]
    Left,
    Right,
}

const COPY_GAP: f32 = 0.4;

fn sign_of(direction: ScrollTextMarqueeDirection) -> f64 {
    match direction {
        ScrollTextMarqueeDirection::Left => -1.0,
        ScrollTextMarqueeDirection::Right => 1.0,
    }
}

pub struct ScrollTextMarquee {
    key: Key,
    speed: f64,
    direction: ScrollTextMarqueeDirection,
    bidirectional: bool,
    repeat: usize,
    container_ref: Option<ScrollContainer>,
    look: Look,
    content: Option<Callback<(), Vec<AnyElement>>>,
}

component!(ScrollTextMarquee);
ndekoui_gpui::default_new!(ScrollTextMarquee);

impl ScrollTextMarquee {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            speed: 60.0,
            direction: ScrollTextMarqueeDirection::default(),
            bidirectional: false,
            repeat: 4,
            container_ref: None,
            look: Look::new(),
            content: None,
        }
    }

    pub fn speed(mut self, speed: f64) -> Self {
        self.speed = speed;
        self
    }

    pub fn direction(mut self, direction: ScrollTextMarqueeDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn bidirectional(mut self, bidirectional: bool) -> Self {
        self.bidirectional = bidirectional;
        self
    }

    pub fn repeat(mut self, repeat: usize) -> Self {
        self.repeat = repeat;
        self
    }

    pub fn container_ref(mut self, container: ScrollContainer) -> Self {
        self.container_ref = Some(container);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    /// What runs. It is built once for each copy.
    pub fn content(mut self, content: impl Fn() -> Vec<AnyElement> + 'static) -> Self {
        self.content = Some(Callback::new(move |()| content()));
        self
    }
}

impl RenderOnce for ScrollTextMarquee {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let container = use_page_scroll(window, cx, self.container_ref);
        let view = use_in_view_within(window, cx, InViewOptions::default());
        let first_copy = use_box(window, cx);
        let copy_width = first_copy.get().map(|copy| f64::from(copy.size.width));
        let plan = ScrollRunPlan {
            container,
            speed: self.speed,
            sign: sign_of(self.direction),
            reverses: self.bidirectional,
            is_running: view.is_in_view() && !should_reduce_motion,
            length: copy_width.unwrap_or(0.0),
        };
        let offset = use_scroll_run(window, cx, plan);
        let mut copies = Vec::new();
        for index in 0..self.repeat {
            let content = self.content.as_ref().map(|content| content.call(()));
            let is_first = index == 0;
            let look = Look::new()
                .relative()
                .flex()
                .flex_shrink_0()
                .using(|look, vars| look.pr(vars.em(COPY_GAP)));
            let copy = div()
                .look(look)
                .children(content.unwrap_or_default())
                .when(is_first, |copy| copy.child(first_copy.probe()));
            copies.push(copy);
        }
        let track = div()
            .relative()
            .left(px(offset as f32))
            .flex()
            .flex_none()
            .children(copies);
        let look = Look::new()
            .flex()
            .overflow_hidden()
            .text_size(px(48.0))
            .line_height(relative(1.25))
            .font_weight(FontWeight::SEMIBOLD)
            .whitespace_nowrap()
            .sm(|look| look.text_size(px(72.0)));
        div().look(cn([look, self.look])).child(track).carried(view)
    }
}
