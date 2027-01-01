#![allow(dead_code, reason = "a screen uses only some of the parts")]

use gpui::{
    Bounds, KeyDownEvent, LineCap, LineJoin, PathBuilder, PathStyle, Pixels, Point, Role,
    StrokeOptions, canvas, point,
};
use ndekoui_gpui::component;
use ndekoui_gpui::component::Key;
use ndekoui_gpui::icons::{EraserIcon, UndoIcon};
use ndekoui_gpui::keyboard::web_key;
use ndekoui_gpui::pointer_area::{PointerSpot, PointerStep, use_pointer_area};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::state::use_callback;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const PAD_WIDTH: f64 = 1000.0;

const PAD_HEIGHT: f64 = 400.0;

const VIEW_BOX: &str = "0 0 1000 400";

const NEAREST: f64 = 4.0;

const DEFAULT_WEIGHT: f64 = 2.5;

fn frame() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .w_full()
        .overflow_hidden()
        .rounded(theme.radius_lg)
        .bg(theme.card)
        .ring(theme.hairline, theme.foreground.opacity(0.15))
        .shadow_css(&[BoxShadow {
            color: black().opacity(0.05),
            offset: point(px(0.0), px(1.0)),
            blur_radius: px(2.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .transition(Moves::SHADOW, 150, Curve::Default)
        .focus_within(|look| look.ring(px(3.0), theme.ring.opacity(0.25)))
        .when_data("invalid", |look| {
            look.ring_color(theme.destructive.opacity(0.5))
        })
        .when_data("disabled", |look| look.opacity(0.6))
}

fn surface() -> Look {
    Look::new()
        .relative()
        .aspect_ratio((PAD_WIDTH / PAD_HEIGHT) as f32)
        .w_full()
        .cursor_crosshair()
        .select_none()
}

fn line() -> Look {
    let theme = theme();
    Look::new()
        .absolute()
        .left(relative(0.08))
        .right(relative(0.08))
        .bottom(relative(0.24))
        .h(theme.hairline)
        .bg(theme.foreground.opacity(0.2))
}

fn hint() -> Look {
    Look::new()
        .absolute()
        .left_0()
        .right_0()
        .bottom(relative(0.3))
        .px(px(16.0))
        .text_center()
        .text_size(px(13.0))
        .text_color(theme().muted_foreground)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .when_data("hidden", |look| look.opacity(0.0))
}

fn tools() -> Look {
    Look::new()
        .absolute()
        .top(px(6.0))
        .right(px(6.0))
        .flex()
        .gap(px(4.0))
        .transition(Moves::OPACITY, 150, Curve::Default)
        .when_data("hidden", |look| look.opacity(0.0).pointer_events_none())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrokePoint {
    pub x: f64,
    pub y: f64,
}

pub type Stroke = Vec<StrokePoint>;

fn point_in(x: f64, y: f64, width: f64, height: f64) -> StrokePoint {
    let across = x / width * PAD_WIDTH;
    let down = y / height * PAD_HEIGHT;
    StrokePoint {
        x: across.clamp(0.0, PAD_WIDTH),
        y: down.clamp(0.0, PAD_HEIGHT),
    }
}

fn is_far_enough(stroke: &[StrokePoint], next: StrokePoint) -> bool {
    let Some(last) = stroke.last() else {
        return true;
    };
    let across = next.x - last.x;
    let down = next.y - last.y;
    across.hypot(down) >= NEAREST
}

fn middle_of(first: StrokePoint, second: StrokePoint) -> StrokePoint {
    StrokePoint {
        x: (first.x + second.x) / 2.0,
        y: (first.y + second.y) / 2.0,
    }
}

pub fn stroke_path(stroke: &[StrokePoint]) -> String {
    let Some(first) = stroke.first() else {
        return String::new();
    };
    let mut path = format!("M{:.1} {:.1}", first.x, first.y);
    let is_dot = stroke.len() == 1;
    if is_dot {
        path.push_str("l0.1 0");
        return path;
    }
    for pair in stroke.windows(2).skip(1) {
        let bend = pair[0];
        let end = middle_of(bend, pair[1]);
        let curve = format!("Q{:.1} {:.1} {:.1} {:.1}", bend.x, bend.y, end.x, end.y);
        path.push_str(&curve);
    }
    if let Some(last) = stroke.last() {
        let end = format!("L{:.1} {:.1}", last.x, last.y);
        path.push_str(&end);
    }
    path
}

pub fn signature_svg(strokes: &[Stroke], ink: &str) -> String {
    let paths: String = strokes
        .iter()
        .map(|stroke| format!("<path d=\"{}\"/>", stroke_path(stroke)))
        .collect();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{VIEW_BOX}\" fill=\"none\" stroke=\"{ink}\" stroke-width=\"6\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{paths}</svg>"
    )
}

fn undo_label_of(count: usize) -> &'static str {
    if count == 1 {
        return "Undo the only stroke";
    }
    "Undo the last stroke"
}

/// Where the drawing stands in its box: as large as it fits, in the middle.
#[derive(Clone, Copy)]
struct Sheet {
    origin: Point<Pixels>,
    scale: f64,
}

impl Sheet {
    fn of(bounds: Bounds<Pixels>) -> Self {
        let width = f64::from(bounds.size.width);
        let height = f64::from(bounds.size.height);
        let across = width / PAD_WIDTH;
        let down = height / PAD_HEIGHT;
        let scale = across.min(down);
        let left = (width - PAD_WIDTH * scale) / 2.0;
        let top = (height - PAD_HEIGHT * scale) / 2.0;
        let corner = point(px(left as f32), px(top as f32));
        Self {
            origin: bounds.origin + corner,
            scale,
        }
    }

    fn place(self, at: StrokePoint) -> Point<Pixels> {
        let across = at.x * self.scale;
        let down = at.y * self.scale;
        self.origin + point(px(across as f32), px(down as f32))
    }
}

fn pen_of(weight: f64) -> PathBuilder {
    let options = StrokeOptions {
        line_width: weight as f32,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..StrokeOptions::default()
    };
    PathBuilder::default().with_style(PathStyle::Stroke(options))
}

/// The same curves as `stroke_path`, in the window.
fn paint_stroke(stroke: &[StrokePoint], weight: f64, sheet: Sheet, window: &mut Window) {
    let Some(first) = stroke.first() else {
        return;
    };
    let mut pen = pen_of(weight);
    let start = sheet.place(*first);
    pen.move_to(start);
    let is_dot = stroke.len() == 1;
    if is_dot {
        pen.line_to(start + point(px(0.1), px(0.0)));
    }
    for pair in stroke.windows(2).skip(1) {
        let bend = pair[0];
        let end = middle_of(bend, pair[1]);
        pen.curve_to(sheet.place(end), sheet.place(bend));
    }
    if let Some(last) = stroke.last().filter(|_| !is_dot) {
        pen.line_to(sheet.place(*last));
    }
    let ink = window.text_style().color;
    if let Ok(path) = pen.build() {
        window.paint_path(path, ink);
    }
}

pub struct SignatureInk {
    key: Key,
    strokes: Vec<Stroke>,
    weight: f64,
    look: Look,
}

component!(SignatureInk);
ndekoui_gpui::default_new!(SignatureInk);

impl SignatureInk {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            strokes: Vec::new(),
            weight: DEFAULT_WEIGHT,
            look: Look::new(),
        }
    }

    pub fn strokes(mut self, strokes: Vec<Stroke>) -> Self {
        self.strokes = strokes;
        self
    }

    pub fn weight(mut self, weight: f64) -> Self {
        self.weight = weight;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SignatureInk {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let ink = Look::new()
            .aspect_ratio((PAD_WIDTH / PAD_HEIGHT) as f32)
            .text_color(theme().foreground);
        let strokes = self.strokes;
        let weight = self.weight;
        let drawing = canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                let sheet = Sheet::of(bounds);
                for stroke in &strokes {
                    paint_stroke(stroke, weight, sheet, window);
                }
            },
        );
        div().look(cn([ink, self.look])).child(drawing.size_full())
    }
}

pub struct SignaturePad {
    key: Key,
    strokes: Vec<Stroke>,
    on_strokes_change: Option<EventHandler<Vec<Stroke>>>,
    label: SharedString,
    hint: SharedString,
    weight: f64,
    disabled: bool,
    invalid: bool,
    look: Look,
}

component!(SignaturePad);
ndekoui_gpui::default_new!(SignaturePad);

impl SignaturePad {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            strokes: Vec::new(),
            on_strokes_change: None,
            label: "Signature".into(),
            hint: "Draw your signature above the line".into(),
            weight: DEFAULT_WEIGHT,
            disabled: false,
            invalid: false,
            look: Look::new(),
        }
    }

    pub fn strokes(mut self, strokes: Vec<Stroke>) -> Self {
        self.strokes = strokes;
        self
    }

    pub fn on_strokes_change(mut self, on_strokes_change: impl Fn(Vec<Stroke>) + 'static) -> Self {
        self.on_strokes_change = Some(EventHandler::new(on_strokes_change));
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = hint.into();
        self
    }

    pub fn weight(mut self, weight: f64) -> Self {
        self.weight = weight;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SignaturePad {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let area = use_pointer_area(window, cx);
        let held = use_signal(window, cx, Vec::<StrokePoint>::new);
        let is_drawing = use_signal(window, cx, || false);
        let on_strokes_change = self.on_strokes_change;
        let change = use_callback(window, cx, move |next: Vec<Stroke>| {
            if let Some(on_strokes_change) = &on_strokes_change {
                on_strokes_change.call(next);
            }
        });
        let count = self.strokes.len();
        let has_drawing = is_drawing.get();
        let is_empty = count == 0 && !has_drawing;
        let is_disabled = self.disabled;

        let drawn = self.strokes.clone();
        let change_drawn = change.clone();
        let finish = move || {
            if !is_drawing.get() {
                return;
            }
            is_drawing.set(false);
            let mut next = drawn.clone();
            next.push(held.get());
            held.set(Vec::new());
            change_drawn.call(next);
        };
        let follow = move |step: PointerStep, spot: PointerSpot| {
            let point = point_in(spot.x(), spot.y(), spot.width(), spot.height());
            match step {
                PointerStep::Press => {
                    held.set(vec![point]);
                    is_drawing.set(true);
                }
                PointerStep::Drag => {
                    let is_new = is_far_enough(&held.get(), point);
                    if is_new {
                        held.with_mut(|stroke| stroke.push(point));
                    }
                }
                PointerStep::Release => finish(),
                PointerStep::Hover | PointerStep::Leave => {}
            }
        };

        let kept = self.strokes.clone();
        let change_kept = change.clone();
        let undo = move || {
            let mut next = kept.clone();
            next.pop();
            change_kept.call(next);
        };
        let undo_with_keys = undo.clone();
        let press_key = move |event: &KeyDownEvent, _: &mut Window, cx: &mut App| {
            let modifiers = event.keystroke.modifiers;
            let has_command = modifiers.control || modifiers.platform;
            let is_undo = has_command && web_key(&event.keystroke) == "z";
            if is_undo {
                cx.stop_propagation();
                undo_with_keys();
            }
        };

        let mut shown = self.strokes;
        if has_drawing {
            shown.push(held.get());
        }
        let ink = SignatureInk::new()
            .strokes(shown)
            .weight(self.weight)
            .look(Look::new().absolute().inset_0().size_full());
        let hint_view = div()
            .look(hint())
            .data("hidden", !is_empty)
            .child(self.hint);
        let follower = (!is_disabled).then(|| area.layer(follow));
        let surface_view = div()
            .look(surface())
            .child(div().look(line()))
            .child(hint_view)
            .child(ink)
            .children(follower);

        let is_locked = is_disabled || count == 0;
        let undo_button = Button::new()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .disabled(is_locked)
            .aria_label(undo_label_of(count))
            .on_click(move |_| undo())
            .child(UndoIcon::new());
        let clear_button = Button::new()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .disabled(is_locked)
            .aria_label("Clear the signature")
            .on_click(move |_| change.call(Vec::new()))
            .child(EraserIcon::new());
        let tools_view = div()
            .look(tools())
            .data("hidden", count == 0)
            .child(undo_button)
            .child(clear_button);
        div()
            .id("signature-pad")
            .role(Role::Group)
            .aria_label(self.label)
            .on_key_down(press_key)
            .look(cn([frame(), self.look]))
            .data("disabled", is_disabled)
            .data("invalid", self.invalid)
            .child(surface_view)
            .child(tools_view)
    }
}
