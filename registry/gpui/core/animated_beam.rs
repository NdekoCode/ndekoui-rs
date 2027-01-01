use gpui::{Bounds, PathBuilder, Pixels, Point, canvas, point};
use ndekoui_gpui::effect::start_timeout;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

const MS_PER_SECOND: f64 = 1000.0;

/// How far behind its head the light has faded out, as a share of the beam.
const HEAD_LENGTH: f32 = 0.35;

/// Where the light is the brightest, from its tail to its head.
const BRIGHTEST: f32 = 0.75;

const TRACK_WIDTH: f32 = 1.5;

const LIGHT_WIDTH: f32 = 2.0;

const TRACK_OPACITY: f32 = 0.12;

/// The light is cut in pieces this long, each one with its own strength.
const PIECE: f32 = 4.0;

type Place = Point<Pixels>;

/// The box of a piece that a beam starts from, ends on, or is drawn in.
#[derive(Clone, Copy, PartialEq)]
pub struct BeamAnchor {
    bounds: CopyValue<Option<Bounds<Pixels>>>,
    turn: Signal<u32>,
}

impl BeamAnchor {
    /// Goes in the piece, as one of its children.
    pub fn probe(&self) -> impl IntoElement + use<> {
        let anchor = *self;
        let watcher = canvas(move |bounds, _, _| anchor.follow(bounds), |_, (), _, _| {});
        watcher.absolute().inset_0()
    }

    /// The first box asks for the draw that shows the beam.
    fn follow(self, bounds: Bounds<Pixels>) {
        let is_same = *self.bounds.peek() == Some(bounds);
        if is_same {
            return;
        }
        self.bounds.set(Some(bounds));
        self.turn.with_mut(|turn| *turn += 1);
    }

    fn center(self) -> Option<Place> {
        let bounds = *self.bounds.peek();
        bounds.map(|bounds| bounds.center())
    }
}

#[track_caller]
pub fn use_beam_anchor(window: &mut Window, cx: &mut App) -> BeamAnchor {
    let turn = use_signal(window, cx, || 0_u32);
    use_hook(window, cx, || BeamAnchor {
        bounds: CopyValue::new(None),
        turn,
    })
}

#[derive(Clone, Copy)]
struct Curved {
    start: Place,
    control: Place,
    end: Place,
}

impl Curved {
    fn new(start: Place, end: Place, curvature: f32) -> Self {
        let across = f32::from(end.x - start.x);
        let down = f32::from(end.y - start.y);
        let length = across.hypot(down).max(1.0);
        let bend = point(
            px(-down / length * curvature),
            px(across / length * curvature),
        );
        let middle = point((start.x + end.x) / 2.0, (start.y + end.y) / 2.0);
        Self {
            start,
            control: middle + bend,
            end,
        }
    }

    fn length(&self) -> f32 {
        let first = self.control - self.start;
        let second = self.end - self.control;
        let first = f32::from(first.x).hypot(f32::from(first.y));
        let second = f32::from(second.x).hypot(f32::from(second.y));
        first + second
    }

    fn at(&self, share: f32) -> Place {
        let left = 1.0 - share;
        let start = left * left;
        let control = 2.0 * left * share;
        let end = share * share;
        let x = self.start.x * start + self.control.x * control + self.end.x * end;
        let y = self.start.y * start + self.control.y * control + self.end.y * end;
        point(x, y)
    }

    /// How far a point is on the straight line from one end to the other.
    fn share_of(&self, place: Place) -> f32 {
        let line = self.end - self.start;
        let from_start = place - self.start;
        let across = f32::from(line.x);
        let down = f32::from(line.y);
        let along = f32::from(from_start.x) * across + f32::from(from_start.y) * down;
        let length = across * across + down * down;
        along / length.max(1.0)
    }
}

#[derive(Clone, Copy)]
struct Timing {
    travel_ms: f64,
    delay_ms: f64,
    round_ms: f64,
    reverse: bool,
}

impl Timing {
    fn passed(&self, started_at: f64) -> f64 {
        let elapsed = now_ms() - started_at - self.delay_ms;
        if elapsed < 0.0 {
            return elapsed;
        }
        elapsed.rem_euclid(self.round_ms)
    }

    /// The tail and the head of the light at this moment, on the line between both ends.
    fn light(&self, passed: f64) -> (f32, f32) {
        let share = (passed / self.travel_ms).clamp(0.0, 1.0);
        let share = Curve::InOutStrong.ease(share as f32);
        let reach = 1.0 + HEAD_LENGTH;
        let tail = -HEAD_LENGTH + reach * share;
        (tail, reach * share)
    }
}

fn strength_of(share: f32, (tail, head): (f32, f32)) -> f32 {
    let along = (share - tail) / (head - tail);
    let is_outside = along <= 0.0 || along >= 1.0;
    if is_outside {
        return 0.0;
    }
    if along < BRIGHTEST {
        return along / BRIGHTEST;
    }
    (1.0 - along) / (1.0 - BRIGHTEST)
}

fn paint_track(curved: &Curved, color: Hsla, window: &mut Window) {
    let mut line = PathBuilder::stroke(px(TRACK_WIDTH));
    line.move_to(curved.start);
    line.curve_to(curved.end, curved.control);
    if let Ok(line) = line.build() {
        window.paint_path(line, color);
    }
}

fn paint_light(
    curved: &Curved,
    light: (f32, f32),
    reverse: bool,
    color: Hsla,
    window: &mut Window,
) {
    let pieces = (curved.length() / PIECE).ceil().max(1.0) as u32;
    for piece in 0..pieces {
        let from = piece as f32 / pieces as f32;
        let to = (piece + 1) as f32 / pieces as f32;
        let middle = curved.at((from + to) / 2.0);
        let mut share = curved.share_of(middle);
        if reverse {
            share = 1.0 - share;
        }
        let strength = strength_of(share, light);
        if strength <= 0.0 {
            continue;
        }
        let mut line = PathBuilder::stroke(px(LIGHT_WIDTH));
        line.move_to(curved.at(from));
        line.line_to(curved.at(to));
        if let Ok(line) = line.build() {
            window.paint_path(line, color.opacity(strength));
        }
    }
}

/// Nothing is drawn between two passes of the light: a timer asks for the next one.
fn wait_for(is_waiting: CopyValue<bool>, turn: Signal<u32>, left_ms: f64) {
    let was_waiting = is_waiting.get();
    if was_waiting {
        return;
    }
    is_waiting.set(true);
    let wake = move || {
        is_waiting.set(false);
        turn.with_mut(|turn| *turn += 1);
    };
    start_timeout(wake, left_ms.ceil() as u64);
}

pub struct AnimatedBeam {
    key: Key,
    container_ref: Option<BeamAnchor>,
    from_ref: Option<BeamAnchor>,
    to_ref: Option<BeamAnchor>,
    curvature: f64,
    reverse: bool,
    duration: f64,
    delay: f64,
    repeat_delay: f64,
    start_x_offset: f64,
    start_y_offset: f64,
    end_x_offset: f64,
    end_y_offset: f64,
    look: Look,
}

component!(AnimatedBeam);
ndekoui_gpui::default_new!(AnimatedBeam);

/// One builder for each number of the beam.
macro_rules! numbers {
    ($($name:ident),*) => {
        $(pub fn $name(mut self, $name: f64) -> Self {
            self.$name = $name;
            self
        })*
    };
}

impl AnimatedBeam {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            container_ref: None,
            from_ref: None,
            to_ref: None,
            curvature: 0.0,
            reverse: false,
            duration: 3.0,
            delay: 0.0,
            repeat_delay: 1.0,
            start_x_offset: 0.0,
            start_y_offset: 0.0,
            end_x_offset: 0.0,
            end_y_offset: 0.0,
            look: Look::new(),
        }
    }

    pub fn container_ref(mut self, container_ref: BeamAnchor) -> Self {
        self.container_ref = Some(container_ref);
        self
    }

    pub fn from_ref(mut self, from_ref: BeamAnchor) -> Self {
        self.from_ref = Some(from_ref);
        self
    }

    pub fn to_ref(mut self, to_ref: BeamAnchor) -> Self {
        self.to_ref = Some(to_ref);
        self
    }

    numbers!(
        curvature,
        duration,
        delay,
        repeat_delay,
        start_x_offset,
        start_y_offset,
        end_x_offset,
        end_y_offset
    );

    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

fn shift(x: f64, y: f64) -> Place {
    point(px(x as f32), px(y as f32))
}

impl RenderOnce for AnimatedBeam {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let started_at = use_hook(window, cx, now_ms);
        let is_waiting = use_hook(window, cx, || CopyValue::new(false));
        let is_still = use_prefers_reduced_motion(cx);
        let turn = use_signal(window, cx, || 0_u32);
        let container = self.container_ref;
        let from = self.from_ref;
        let to = self.to_ref;
        let start_shift = shift(self.start_x_offset, self.start_y_offset);
        let end_shift = shift(self.end_x_offset, self.end_y_offset);
        let curvature = self.curvature as f32;
        let timing = Timing {
            travel_ms: self.duration * MS_PER_SECOND,
            delay_ms: self.delay * MS_PER_SECOND,
            round_ms: (self.duration + self.repeat_delay) * MS_PER_SECOND,
            reverse: self.reverse,
        };
        let track_color = theme().foreground.opacity(TRACK_OPACITY);
        let light_color = theme().primary;
        let beam = canvas(
            |_, _, _| {},
            move |bounds, (), window, _cx| {
                let area = container.and_then(|container| *container.bounds.peek());
                let area = area.unwrap_or(bounds);
                let start = from.and_then(BeamAnchor::center);
                let end = to.and_then(BeamAnchor::center);
                let ends = start.zip(end);
                let Some((start, end)) = ends else {
                    return;
                };
                let curved = Curved::new(start + start_shift, end + end_shift, curvature);
                paint_track(&curved, track_color, window);
                let is_seen = window.content_mask().bounds.intersects(&area);
                if is_still || !is_seen {
                    return;
                }
                let passed = timing.passed(started_at);
                let is_travelling = passed < timing.travel_ms;
                if is_travelling {
                    let light = timing.light(passed);
                    paint_light(&curved, light, timing.reverse, light_color, window);
                    window.request_animation_frame();
                    return;
                }
                wait_for(is_waiting, turn, timing.round_ms - passed);
            },
        );
        let place = Look::new().absolute().inset_0().size_full();
        div().look(cn([place, self.look])).child(beam.size_full())
    }
}

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BeamNodeSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl BeamNodeSize {
    fn look(self) -> Look {
        let theme = theme();
        let look = Look::new();
        match self {
            Self::Sm => look
                .size_10()
                .rounded(theme.radius_lg)
                .svg_look(|svg| svg.size_4()),
            Self::Md => look
                .size_12()
                .rounded(theme.radius_xl)
                .svg_look(|svg| svg.size_5()),
            Self::Lg => look
                .size_16()
                .rounded(theme.radius_2xl)
                .svg_look(|svg| svg.size_6()),
        }
    }
}

#[allow(dead_code, reason = "an app uses only some of the materials")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BeamNodeMaterial {
    #[default]
    Tile,
    Keycap,
    Gem,
}

impl BeamNodeMaterial {
    fn look(self) -> Look {
        let theme = theme();
        let look = Look::new();
        match self {
            Self::Tile => look.bg(theme.muted).text_color(theme.muted_foreground),
            Self::Keycap => look.keycap_3d().text_color(theme.muted_foreground),
            Self::Gem => look.gem_plate(theme.primary),
        }
    }
}

pub struct BeamNode {
    key: Key,
    node_ref: Option<BeamAnchor>,
    material: BeamNodeMaterial,
    size: BeamNodeSize,
    look: Look,
    children: Vec<AnyElement>,
}

component!(BeamNode);
ndekoui_gpui::default_new!(BeamNode);

impl BeamNode {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            node_ref: None,
            material: BeamNodeMaterial::default(),
            size: BeamNodeSize::default(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn node_ref(mut self, node_ref: BeamAnchor) -> Self {
        self.node_ref = Some(node_ref);
        self
    }

    pub fn material(mut self, material: BeamNodeMaterial) -> Self {
        self.material = material;
        self
    }

    pub fn size(mut self, size: BeamNodeSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for BeamNode {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for BeamNode {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let node = Look::new()
            .relative()
            .z(10)
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center();
        let look = cn([node, self.material.look(), self.size.look(), self.look]);
        let probe = self.node_ref.map(|anchor| anchor.probe());
        div().look(look).children(probe).children(self.children)
    }
}
