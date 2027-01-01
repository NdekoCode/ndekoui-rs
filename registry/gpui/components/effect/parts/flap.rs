use ndekoui_gpui::letters::{LetterMove, LetterPart, Letters};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

pub const FLAP_PLACEHOLDER: &str = "--";

/// The top leaf falls, then the bottom one lands: each takes half of the fold.
const LEAF_MS: f64 = 170.0;

const FALL_CURVE: Curve = Curve::Bezier(0.4, 0.0, 1.0, 1.0);

const LAND_CURVE: Curve = Curve::OutStrong;

const QUARTER_TURN: f32 = 90.0;

/// The light left on a leaf that is seen from the side.
const SIDE_LIGHT: f32 = 0.82;

#[derive(Clone, Copy, PartialEq)]
enum HalfSide {
    Top,
    Bottom,
}

#[derive(Clone, PartialEq)]
struct Fold {
    from: String,
    to: String,
    started_at: f64,
}

/// A leaf as it turns around the middle of the card.
#[derive(Clone, Copy)]
struct Lean {
    /// The height left to it, from 0 to 1.
    height: f32,
    light: f32,
}

const FLAT: Lean = Lean {
    height: 1.0,
    light: 1.0,
};

/// `share` goes from 0, flat on the card, to 1, seen from the side.
fn lean_of(share: f32) -> Lean {
    let angle = (share * QUARTER_TURN).to_radians();
    Lean {
        height: angle.cos(),
        light: 1.0 - (1.0 - SIDE_LIGHT) * share,
    }
}

fn lit(color: Hsla, light: f32) -> Hsla {
    Hsla {
        l: color.l * light,
        ..color
    }
}

fn plate_of(side: HalfSide, light: f32) -> Look {
    let theme = theme();
    let radius = theme.radius_xl;
    if side == HalfSide::Top {
        return Look::new()
            .bottom_0()
            .rounded_t(radius)
            .bg(lit(theme.card, light));
    }
    let mut paper = theme.muted;
    if theme.is_dark {
        paper = theme.background;
    }
    Look::new().top_0().rounded_b(radius).bg(lit(paper, light))
}

/// One half of the card: the digits are whole, and only their part on this side is seen.
fn half(digits: String, side: HalfSide, lean: Lean) -> impl IntoElement {
    let ink = lit(theme().foreground, lean.light);
    let whole = vec![0..digits.len()];
    let draw = move |part: LetterPart| LetterMove {
        scale_y: lean.height,
        color: Some(ink),
        pivot: Some(part.bounds.center()),
        ..LetterMove::REST
    };
    let place = Look::new()
        .absolute()
        .left_0()
        .right_0()
        .h(relative(0.5))
        .overflow_hidden();
    let glyphs = Look::new()
        .absolute()
        .left_0()
        .right_0()
        .h(relative(2.0))
        .flex()
        .items_center()
        .justify_center();
    let (place, glyphs) = match side {
        HalfSide::Top => (place.top_0(), glyphs.top_0()),
        HalfSide::Bottom => (place.bottom_0(), glyphs.bottom_0()),
    };
    let plate = Look::new()
        .absolute()
        .left_0()
        .right_0()
        .h(relative(lean.height));
    div()
        .look(place)
        .child(div().look(cn([plate, plate_of(side, lean.light)])))
        .child(div().look(glyphs).child(Letters::new(digits, whole, draw)))
}

/// The fold under way, and the milliseconds since it started.
#[track_caller]
fn use_fold(window: &mut Window, cx: &mut App, value: &str) -> Option<(Fold, f64)> {
    let settled = use_hook(window, cx, || CopyValue::new(value.to_string()));
    let fold = use_hook(window, cx, || CopyValue::new(None::<Fold>));
    let is_still = prefers_reduced_motion(cx);
    let now = now_ms();
    let current = settled.with(Clone::clone);
    let has_changed = current != value;
    if has_changed {
        let had_reading = current != FLAP_PLACEHOLDER;
        let can_fold = had_reading && !is_still;
        settled.set(value.to_string());
        let started = can_fold.then(|| Fold {
            from: current,
            to: value.to_string(),
            started_at: now,
        });
        fold.set(started);
    }
    let playing = fold.with(Clone::clone)?;
    let elapsed = now - playing.started_at;
    let is_over = elapsed >= LEAF_MS * 2.0;
    if is_over || is_still {
        fold.set(None);
        return None;
    }
    window.request_animation_frame();
    Some((playing, elapsed))
}

/// The leaf that moves now.
fn leaf_of(fold: Fold, elapsed: f64) -> impl IntoElement {
    let is_falling = elapsed < LEAF_MS;
    if is_falling {
        let share = FALL_CURVE.ease((elapsed / LEAF_MS) as f32);
        return half(fold.from, HalfSide::Top, lean_of(share));
    }
    let landing = elapsed - LEAF_MS;
    let share = LAND_CURVE.ease((landing / LEAF_MS) as f32);
    half(fold.to, HalfSide::Bottom, lean_of(1.0 - share))
}

/// A card of a split-flap board. Its size follows the size of the text around it.
pub struct Flap {
    key: Key,
    value: String,
}

component!(Flap);

impl Flap {
    #[track_caller]
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            key: Key::here(),
            value: value.into(),
        }
    }
}

impl RenderOnce for Flap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let value = self.value;
        let fold = use_fold(window, cx, &value);
        let mut lower = value.clone();
        if let Some((fold, _)) = &fold {
            lower = fold.from.clone();
        }
        let card = Look::new()
            .ring(theme().hairline, theme().border)
            .text_color(theme().foreground)
            .relative()
            .rounded(theme().radius_xl)
            .line_height(relative(1.0))
            .font_weight(FontWeight::SEMIBOLD)
            .tabular()
            .shadow_css(&[
                BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))
            ])
            .using(|look, vars| look.w(vars.em(1.5)).h(vars.em(1.8)));
        let hinge = Look::new()
            .bg(theme().foreground.opacity(0.1))
            .absolute()
            .left_0()
            .right_0()
            .top(relative(0.5))
            .h(theme().hairline)
            .translate_y(relative(-0.5));
        div()
            .look(card)
            .child(half(value, HalfSide::Top, FLAT))
            .child(half(lower, HalfSide::Bottom, FLAT))
            .children(fold.map(|(fold, elapsed)| leaf_of(fold, elapsed)))
            .child(div().look(hinge))
    }
}
