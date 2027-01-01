use ndekoui_gpui::frames::{BoxProbe, use_box, use_running_time};
use ndekoui_gpui::paint::Side;
use ndekoui_gpui::prelude::*;

const HORIZONTAL_DURATION: f64 = 40.0;

const VERTICAL_DURATION: f64 = 60.0;

const FADED_SHARE: f32 = 0.15;

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

#[allow(dead_code, reason = "an app runs its content one way or the other")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarqueeDirection {
    #[default]
    Horizontal,
    Vertical,
}

impl MarqueeDirection {
    fn default_duration(self) -> f64 {
        match self {
            Self::Horizontal => HORIZONTAL_DURATION,
            Self::Vertical => VERTICAL_DURATION,
        }
    }

    fn axis_look(self) -> Look {
        match self {
            Self::Horizontal => Look::new().flex(),
            Self::Vertical => Look::new().flex().flex_col(),
        }
    }

    fn track_place(self, offset: Pixels) -> Look {
        match self {
            Self::Horizontal => Look::new().relative().left(offset),
            Self::Vertical => Look::new().relative().top(offset),
        }
    }

    fn copy_look(self, gap: Pixels) -> Look {
        match self {
            Self::Horizontal => Look::new().items_center().pr(gap),
            Self::Vertical => Look::new().pb(gap),
        }
    }

    fn fade_look(self) -> Look {
        let clear = relative(0.0);
        let full = relative(FADED_SHARE);
        match self {
            Self::Horizontal => {
                Look::new()
                    .mask_fade(Side::Left, clear, full)
                    .mask_fade(Side::Right, clear, full)
            }
            Self::Vertical => {
                Look::new()
                    .mask_fade(Side::Top, clear, full)
                    .mask_fade(Side::Bottom, clear, full)
            }
        }
    }

    fn length_of(self, track: &BoxProbe) -> Pixels {
        let Some(bounds) = track.get() else {
            return px(0.0);
        };
        match self {
            Self::Horizontal => bounds.size.width,
            Self::Vertical => bounds.size.height,
        }
    }
}

/// How far the track stands from its start: half of its length in one turn, then again.
fn offset_of(track_length: Pixels, turns: f64, is_reversed: bool) -> Pixels {
    let mut share = turns.fract() as f32;
    if is_reversed {
        share = 1.0 - share;
    }
    -(track_length * 0.5 * share)
}

/// The content is drawn several times, so it is a function: `.content(|| div().child("One").into_any_element())`.
/// Its elements stand in a row (or a column), `gap` apart.
pub struct Marquee {
    key: Key,
    direction: MarqueeDirection,
    reverse: bool,
    pause_on_hover: bool,
    gap: f64,
    duration: Option<f64>,
    repeat: usize,
    fade: bool,
    look: Look,
    content: Option<Callback<(), Vec<AnyElement>>>,
}

component!(Marquee);
ndekoui_gpui::default_new!(Marquee);

impl Marquee {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            direction: MarqueeDirection::default(),
            reverse: false,
            pause_on_hover: true,
            gap: 16.0,
            duration: None,
            repeat: 2,
            fade: true,
            look: Look::new(),
            content: None,
        }
    }

    pub fn direction(mut self, direction: MarqueeDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    pub fn pause_on_hover(mut self, pause_on_hover: bool) -> Self {
        self.pause_on_hover = pause_on_hover;
        self
    }

    pub fn gap(mut self, gap: f64) -> Self {
        self.gap = gap;
        self
    }

    pub fn duration(mut self, duration: f64) -> Self {
        self.duration = Some(duration);
        self
    }

    pub fn repeat(mut self, repeat: usize) -> Self {
        self.repeat = repeat;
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

    pub fn content(mut self, content: impl Fn() -> Vec<AnyElement> + 'static) -> Self {
        self.content = Some(Callback::new(move |()| content()));
        self
    }

    fn copy(&self, index: usize) -> impl IntoElement + use<> {
        let gap = px(self.gap as f32);
        let axis_look = self.direction.axis_look().flex_none().gap(gap);
        let copy_look = self.direction.copy_look(gap);
        let content = self.content.as_ref().map(|content| content.call(()));
        div()
            .id(index)
            .look(cn([axis_look, copy_look]))
            .children(content.unwrap_or_default())
    }

    /// Without motion, one copy stands still. On the horizontal axis it wraps in the middle.
    fn still_copy(&self) -> impl IntoElement + use<> {
        let gap = px(self.gap as f32);
        let content = self.content.as_ref().map(|content| content.call(()));
        let mut look = self.direction.axis_look().gap(gap);
        let is_horizontal = self.direction == MarqueeDirection::Horizontal;
        if is_horizontal {
            look = look.w_full().flex_wrap().items_center().justify_center();
        }
        div().look(look).children(content.unwrap_or_default())
    }
}

impl RenderOnce for Marquee {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let is_hovered = use_signal(window, cx, || false);
        let fresh_focus = cx.focus_handle();
        let focus = use_hook(window, cx, || fresh_focus);
        let is_looked_at = is_hovered.get() || focus.contains_focused(window, cx);
        let is_paused = self.pause_on_hover && is_looked_at;
        let is_running = !should_reduce_motion && !is_paused;
        let elapsed = use_running_time(window, cx, is_running);
        let track = use_box(window, cx);
        let direction = self.direction;
        let is_faded = self.fade && !should_reduce_motion;
        let mut fade_look = Look::new();
        if is_faded {
            fade_look = direction.fade_look();
        }
        let look = Look::new().overflow_hidden();
        let root = div()
            .id("marquee")
            .track_focus(&focus)
            .on_hover(move |is_over, _, _| is_hovered.set(*is_over))
            .look(cn([
                direction.axis_look(),
                look,
                fade_look,
                self.look.clone(),
            ]));
        if should_reduce_motion {
            return root.child(self.still_copy());
        }
        let duration = self.duration.unwrap_or(direction.default_duration());
        let turns = elapsed / (duration * MILLISECONDS_PER_SECOND);
        let offset = offset_of(direction.length_of(&track), turns, self.reverse);
        let mut copies = Vec::new();
        for index in 0..self.repeat * 2 {
            copies.push(self.copy(index));
        }
        let track_look = cn([direction.axis_look(), direction.track_place(offset)]);
        let moving = div()
            .look(track_look)
            .flex_none()
            .children(copies)
            .child(track.probe());
        root.child(moving)
    }
}
