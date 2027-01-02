use ndekoui_gpui::effect::start_timeout;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

use crate::components::lib::motion_presets::EASE_IN_OUT_STRONG;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part {
    Top,
    Bottom,
}

const FLIP_MS: u64 = 420;

fn digit_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().border)
        .text_color(theme().foreground)
        .relative()
        .block()
        .h(rems(3.5))
        .w_9()
        .rounded(theme().radius_lg)
        .text_3xl()
        .line_height(rems(2.25))
        .font_weight(FontWeight::SEMIBOLD)
        .tabular()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .at_container(px(384.0), |look| {
            look.h_16()
                .w_11()
                .text_size(rems(2.25))
                .line_height(rems(2.5))
        })
}

/// The leaf falls from the top half to the bottom one: it narrows to the hinge, then opens under it.
fn leaf_look_at(progress: f64) -> Look {
    let angle = progress * std::f64::consts::PI;
    let height = angle.cos();
    let leaf = Look::new().absolute().left_0().right_0().z(10).h_1_2();
    if height > 0.0 {
        return leaf.top_0().origin(0.5, 1.0).scale_y(height as f32);
    }
    leaf.bottom_0().origin(0.5, 0.0).scale_y(-height as f32)
}

fn glyph_shift_of(part: Part) -> Look {
    if part == Part::Top {
        return Look::new().top_0();
    }
    Look::new().top_neg_full()
}

fn half_place_of(part: Part) -> Look {
    if part == Part::Top {
        return Look::new().top_0().rounded_t(theme().radius_lg);
    }
    Look::new().bottom_0().rounded_b(theme().radius_lg)
}

fn lower_digit_of(is_flipping: bool, previous: Option<u32>, current: u32) -> u32 {
    let Some(previous) = previous else {
        return current;
    };
    if is_flipping {
        return previous;
    }
    current
}

fn flip_from_of(is_flipping: bool, previous: Option<u32>) -> Option<u32> {
    if !is_flipping {
        return None;
    }
    previous
}

struct Face {
    key: Key,
    digit: u32,
    part: Part,
    look: Look,
}

component!(Face);

impl Face {
    #[track_caller]
    pub fn new(part: Part) -> Self {
        Self {
            key: Key::here(),
            digit: 0,
            part,
            look: Look::new(),
        }
    }

    pub fn digit(mut self, digit: u32) -> Self {
        self.digit = digit;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Face {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            digit, part, look, ..
        } = self;

        let looks = cn([
            Look::new()
                .bg(theme().card)
                .absolute()
                .inset_0()
                .overflow_hidden(),
            look,
        ]);
        let glyph_look = cn([
            Look::new()
                .absolute()
                .left_0()
                .right_0()
                .flex()
                .h(relative(2.0))
                .items_center()
                .justify_center(),
            glyph_shift_of(part),
        ]);
        div()
            .look(looks)
            .child(div().look(glyph_look).child(digit.to_string()))
    }
}

struct StaticHalf {
    key: Key,
    digit: u32,
    part: Part,
}

component!(StaticHalf);

impl StaticHalf {
    #[track_caller]
    pub fn new(part: Part) -> Self {
        Self {
            key: Key::here(),
            digit: 0,
            part,
        }
    }

    pub fn digit(mut self, digit: u32) -> Self {
        self.digit = digit;
        self
    }
}

impl RenderOnce for StaticHalf {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { digit, part, .. } = self;

        let looks = cn([
            Look::new()
                .absolute()
                .left_0()
                .right_0()
                .h_1_2()
                .overflow_hidden(),
            half_place_of(part),
        ]);
        div().look(looks).child(Face::new(part).digit(digit))
    }
}

struct Flip {
    key: Key,
    from: u32,
    to: u32,
    on_land: EventHandler<()>,
}

component!(Flip);

impl Flip {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            from: 0,
            to: 0,
            on_land: Callback::new(|_| {}),
        }
    }

    pub fn from(mut self, from: u32) -> Self {
        self.from = from;
        self
    }

    pub fn to(mut self, to: u32) -> Self {
        self.to = to;
        self
    }

    pub fn on_land(mut self, on_land: impl Fn(()) + 'static) -> Self {
        self.on_land = Callback::new(on_land);
        self
    }
}

impl RenderOnce for Flip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            from, to, on_land, ..
        } = self;

        let started_at = use_hook(window, cx, now_ms);
        let elapsed = (now_ms() - started_at) / FLIP_MS as f64;
        if elapsed < 1.0 {
            window.request_animation_frame();
        }
        use_effect(window, cx, move || {
            let on_land = on_land.clone();
            start_timeout(move || on_land.call(()), FLIP_MS);
        });
        let progress = EASE_IN_OUT_STRONG.ease(elapsed.min(1.0));
        let is_falling = progress < 0.5;
        let mut face = Face::new(Part::Bottom)
            .look(Look::new().rounded_b(theme().radius_lg))
            .digit(to);
        if is_falling {
            face = Face::new(Part::Top)
                .look(Look::new().rounded_t(theme().radius_lg))
                .digit(from);
        }
        div().look(leaf_look_at(progress)).child(face)
    }
}

pub struct FlapDigit {
    key: Key,
    value: u32,
}

component!(FlapDigit);
ndekoui_gpui::default_new!(FlapDigit);

#[allow(dead_code)]
impl FlapDigit {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: 0,
        }
    }

    pub fn value(mut self, value: u32) -> Self {
        self.value = value;
        self
    }
}

impl RenderOnce for FlapDigit {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { value, .. } = self;

        let current = use_signal(window, cx, || value);
        let previous = use_signal(window, cx, || None::<u32>);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        use_reactive_effect(window, cx, (value,), move |(value,)| {
            let shown = *current.peek();
            let has_changed = value != shown;
            if !has_changed {
                return;
            }
            previous.set(Some(shown));
            current.set(value);
        });
        let is_still = should_reduce_motion();
        let from = previous();
        let to = current();
        let has_previous = from.is_some();
        let is_flipping = has_previous && !is_still;
        let lower_digit = lower_digit_of(is_flipping, from, to);
        let flip_from = flip_from_of(is_flipping, from);
        div()
            .look(digit_look())
            .child(StaticHalf::new(Part::Top).digit(to))
            .child(StaticHalf::new(Part::Bottom).digit(lower_digit))
            .when_some(flip_from, |parent, from| {
                parent.child(
                    Flip::new()
                        .key(format!("{from}-{to}"))
                        .from(from)
                        .to(to)
                        .on_land(move |_| previous.set(None)),
                )
            })
            .child(
                div().look(
                    Look::new()
                        .bg(theme().border)
                        .absolute()
                        .left_0()
                        .right_0()
                        .top_1_2()
                        .z(20)
                        .h(theme().hairline),
                ),
            )
    }
}
