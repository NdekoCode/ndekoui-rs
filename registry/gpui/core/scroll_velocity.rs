use ndekoui_gpui::frames::{ScrollRunPlan, use_box, use_page_scroll, use_scroll_run};
use ndekoui_gpui::motion::{Carry, InViewOptions, ScrollContainer, use_in_view_within};
use ndekoui_gpui::paint::Side;
use ndekoui_gpui::prelude::*;

#[allow(dead_code, reason = "an app runs its rows one way or the other")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollVelocityDirection {
    #[default]
    Left,
    Right,
}

const FIRST_COPY_COUNT: usize = 3;

const MOST_COPIES: usize = 24;

const FADE_SHARE: f32 = 0.15;

#[derive(Clone, Copy)]
struct ScrollVelocityContext {
    container_ref: Option<ScrollContainer>,
    reverse_on_scroll_up: bool,
}

fn sign_of(direction: ScrollVelocityDirection) -> f64 {
    match direction {
        ScrollVelocityDirection::Left => -1.0,
        ScrollVelocityDirection::Right => 1.0,
    }
}

/// Enough copies to cover the row, and one more on each side.
fn copy_count_of(row_width: f64, copy_width: f64) -> usize {
    let is_measured = copy_width > 0.0;
    if !is_measured {
        return FIRST_COPY_COUNT;
    }
    let covering = (row_width / copy_width).ceil();
    let count = covering as usize + 2;
    count.min(MOST_COPIES)
}

pub struct ScrollVelocity {
    key: Key,
    container_ref: Option<ScrollContainer>,
    reverse_on_scroll_up: bool,
    fade: bool,
    look: Look,
    children: Vec<AnyElement>,
}

component!(ScrollVelocity);
ndekoui_gpui::default_new!(ScrollVelocity);

impl ScrollVelocity {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            container_ref: None,
            reverse_on_scroll_up: true,
            fade: true,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn container_ref(mut self, container: ScrollContainer) -> Self {
        self.container_ref = Some(container);
        self
    }

    pub fn reverse_on_scroll_up(mut self, reverse_on_scroll_up: bool) -> Self {
        self.reverse_on_scroll_up = reverse_on_scroll_up;
        self
    }

    /// GPUI cannot slant a box: the rows stay upright either way.
    pub fn lean(self, _lean: bool) -> Self {
        self
    }

    pub fn fade(mut self, fade: bool) -> Self {
        self.fade = fade;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for ScrollVelocity {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ScrollVelocity {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let context = ScrollVelocityContext {
            container_ref: self.container_ref,
            reverse_on_scroll_up: self.reverse_on_scroll_up,
        };
        let mut look = Look::new().flex().flex_col().overflow_hidden();
        if self.fade {
            look = look
                .mask_fade(Side::Left, relative(0.0), relative(FADE_SHARE))
                .mask_fade(Side::Right, relative(0.0), relative(FADE_SHARE));
        }
        let rows = div().look(cn([look, self.look])).children(self.children);
        provide(context, rows)
    }
}

pub struct ScrollVelocityRow {
    key: Key,
    speed: f64,
    direction: ScrollVelocityDirection,
    gap: f64,
    look: Look,
    content: Option<Callback<(), Vec<AnyElement>>>,
}

component!(ScrollVelocityRow);
ndekoui_gpui::default_new!(ScrollVelocityRow);

impl ScrollVelocityRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            speed: 40.0,
            direction: ScrollVelocityDirection::default(),
            gap: 32.0,
            look: Look::new(),
            content: None,
        }
    }

    pub fn speed(mut self, speed: f64) -> Self {
        self.speed = speed;
        self
    }

    pub fn direction(mut self, direction: ScrollVelocityDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn gap(mut self, gap: f64) -> Self {
        self.gap = gap;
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

impl RenderOnce for ScrollVelocityRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let context = use_context::<ScrollVelocityContext>(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let container = use_page_scroll(window, cx, context.container_ref);
        let view = use_in_view_within(window, cx, InViewOptions::default());
        let row_box = use_box(window, cx);
        let copy_box = use_box(window, cx);
        let row_width = row_box.get().map(|row| f64::from(row.size.width));
        let copy_width = copy_box.get().map(|copy| f64::from(copy.size.width));
        let row_width = row_width.unwrap_or(0.0);
        let copy_width = copy_width.unwrap_or(0.0);
        let plan = ScrollRunPlan {
            container,
            speed: self.speed,
            sign: sign_of(self.direction),
            reverses: context.reverse_on_scroll_up,
            is_running: view.is_in_view() && !should_reduce_motion,
            length: copy_width,
        };
        let offset = use_scroll_run(window, cx, plan);
        let mut copies = Vec::new();
        for index in 0..copy_count_of(row_width, copy_width) {
            let content = self.content.as_ref().map(|content| content.call(()));
            let is_first = index == 0;
            let copy = div()
                .relative()
                .flex()
                .flex_shrink_0()
                .items_center()
                .pr(px(self.gap as f32))
                .children(content.unwrap_or_default())
                .when(is_first, |copy| copy.child(copy_box.probe()));
            copies.push(copy);
        }
        let shift = offset - copy_width;
        let track = div()
            .relative()
            .left(px(shift as f32))
            .flex()
            .flex_none()
            .whitespace_nowrap()
            .children(copies);
        let look = Look::new().relative().flex().overflow_hidden();
        div()
            .look(cn([look, self.look]))
            .child(track)
            .child(row_box.probe())
            .carried(view)
    }
}
