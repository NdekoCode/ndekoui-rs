use gpui::ScrollWheelEvent;
use ndekoui_gpui::frames::use_page_scroll;
use ndekoui_gpui::motion::{ScrollContainer, use_scroll_container};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

const DEFAULT_LERP: f64 = 0.12;

const LEAST_LERP: f64 = 0.01;

const LINE_HEIGHT: Pixels = px(33.3);

const REFERENCE_FRAME_MS: f64 = 1000.0 / 60.0;

const SETTLED_DISTANCE: f64 = 0.5;

/// Further than this from the last place written, something else has scrolled.
const OWN_WRITE_TOLERANCE: f64 = 1.5;

#[derive(Clone, Copy, PartialEq)]
pub struct SmoothScrollOptions {
    pub container: Option<ScrollContainer>,
    pub lerp: f64,
    pub enabled: bool,
}

#[derive(Clone, Copy, PartialEq)]
struct Glide {
    current: f64,
    target: f64,
    last_at: Option<f64>,
}

fn last_position_of(container: ScrollContainer) -> f64 {
    let room = container.handle().max_offset().y;
    f64::from(room)
}

/// The wheel of a scroll box, which goes to its target little by little. The element inside the box takes
/// `.on_scroll_wheel(move |event, window, cx| smooth.on_wheel(event, window, cx))`.
#[derive(Clone, Copy, PartialEq)]
pub struct SmoothScrolling {
    container: ScrollContainer,
    glide: CopyValue<Option<Glide>>,
    is_enabled: bool,
}

impl SmoothScrolling {
    pub fn on_wheel(&self, event: &ScrollWheelEvent, window: &mut Window, cx: &mut App) {
        let is_zoom = event.modifiers.control;
        let is_sideways = event.modifiers.shift;
        if !self.is_enabled || is_zoom || is_sideways {
            return;
        }
        let delta = event.delta.pixel_delta(LINE_HEIGHT);
        let is_mostly_sideways = delta.x.abs() > delta.y.abs();
        let is_empty = delta.y == px(0.0);
        if is_mostly_sideways || is_empty {
            return;
        }
        let down = -f64::from(delta.y);
        let last = last_position_of(self.container);
        let gliding = self.glide.get();
        let still = Glide {
            current: self.container.scroll_top(),
            target: self.container.scroll_top(),
            last_at: None,
        };
        let mut glide = gliding.unwrap_or(still);
        let pushes_past_top = down < 0.0 && glide.target <= 0.0;
        let pushes_past_bottom = down > 0.0 && glide.target >= last;
        let pushes_past_edge = pushes_past_top || pushes_past_bottom;
        if pushes_past_edge && gliding.is_none() {
            return;
        }
        cx.stop_propagation();
        let next = glide.target + down;
        glide.target = next.clamp(0.0, last);
        self.glide.set(Some(glide));
        window.refresh();
    }

    /// One step towards the target. The step does not depend on the pace of the screen.
    fn advance(&self, lerp: f64, window: &Window) {
        let Some(mut glide) = self.glide.get() else {
            return;
        };
        let drift = self.container.scroll_top() - glide.current;
        let has_scrolled_apart = drift.abs() > OWN_WRITE_TOLERANCE;
        if has_scrolled_apart || !self.is_enabled {
            self.glide.set(None);
            return;
        }
        let now = now_ms();
        let elapsed = glide.last_at.map_or(REFERENCE_FRAME_MS, |last| now - last);
        glide.last_at = Some(now);
        let kept_per_frame = 1.0 - lerp.clamp(LEAST_LERP, 1.0);
        let kept = kept_per_frame.powf(elapsed / REFERENCE_FRAME_MS);
        glide.target = glide.target.clamp(0.0, last_position_of(self.container));
        glide.current += (glide.target - glide.current) * (1.0 - kept);
        let remaining = (glide.target - glide.current).abs();
        let is_settled = remaining < SETTLED_DISTANCE;
        if is_settled {
            glide.current = glide.target;
        }
        self.container.scroll_to_top(glide.current);
        self.glide.set((!is_settled).then_some(glide));
        window.request_animation_frame();
    }
}

#[track_caller]
pub fn use_smooth_scroll(
    window: &mut Window,
    cx: &mut App,
    options: SmoothScrollOptions,
) -> SmoothScrolling {
    let should_reduce_motion = use_prefers_reduced_motion(cx);
    let container = use_page_scroll(window, cx, options.container);
    let glide = use_hook(window, cx, || CopyValue::new(None));
    let smooth = SmoothScrolling {
        container,
        glide,
        is_enabled: options.enabled && !should_reduce_motion,
    };
    smooth.advance(options.lerp, window);
    smooth
}

pub struct SmoothScroll {
    key: Key,
    root: bool,
    lerp: f64,
    enabled: bool,
    look: Look,
    children: Vec<AnyElement>,
}

component!(SmoothScroll);
ndekoui_gpui::default_new!(SmoothScroll);

impl SmoothScroll {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            root: false,
            lerp: DEFAULT_LERP,
            enabled: true,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    /// Smooths the scroll box of the page, handed with `provide`, and not a box of its own.
    pub fn root(mut self, root: bool) -> Self {
        self.root = root;
        self
    }

    pub fn lerp(mut self, lerp: f64) -> Self {
        self.lerp = lerp;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for SmoothScroll {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SmoothScroll {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let area = use_scroll_container(window, cx);
        let own_area = (!self.root).then_some(area);
        let options = SmoothScrollOptions {
            container: own_area,
            lerp: self.lerp,
            enabled: self.enabled,
        };
        let smooth = use_smooth_scroll(window, cx, options);
        let content = div()
            .min_h_full()
            .flex_none()
            .on_scroll_wheel(move |event, window, cx| smooth.on_wheel(event, window, cx));
        if self.root {
            let content = content.look(self.look).children(self.children);
            return content.into_any_element();
        }
        let look = Look::new().relative();
        let area_view = div()
            .id("smooth-scroll")
            .overflow_y_scroll()
            .track_scroll(&area.handle())
            .look(cn([look, self.look]))
            .child(content.children(self.children));
        provide(area, area_view).into_any_element()
    }
}
