use gpui::{PinchEvent, ScrollDelta, ScrollEvent};
use ndekoui_gpui::frames::{BoxProbe, use_box};
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::state::spawn;
use ndekoui_gpui::time::Frames;

use super::canvas_frame::{
    Measure, Overlay, OverlayName, box_with_card, flow_size_of, home_view_of, insets_of,
    reveal_shift_of,
};
use super::layout::{Box, FlowLayout, Point};
use super::viewport::{
    Rect, Size, View, ViewStore, clamped_to, fit_of, stepped_zoom, use_view_store, zoomed_around,
};

const DRAG_SLACK_PX: f64 = 4.0;

const WHEEL_ZOOM_RATE: f64 = 0.0015;

const LINE_PIXELS: f64 = 16.0;

const NO_SIZE: Size = Size {
    width: 0.0,
    height: 0.0,
};

#[derive(Clone, Copy)]
struct Drag {
    start: Point,
    view: View,
    has_moved: bool,
}

/// What is drawn over the canvas, and the boxes it was last seen in.
#[derive(Clone, Copy, PartialEq)]
struct Overlays {
    top: BoxProbe,
    card: BoxProbe,
    bottom: BoxProbe,
    map: BoxProbe,
    has_top: CopyValue<bool>,
    has_card: CopyValue<bool>,
}

/// The view of the canvas: how it moves, what it follows and what it keeps in sight.
#[derive(Clone, Copy, PartialEq)]
pub struct Viewport {
    pub store: ViewStore,
    frame: BoxProbe,
    overlays: Overlays,
    approval: BoxProbe,
    is_ready: Signal<bool>,
    layout: CopyValue<FlowLayout>,
    is_at_home: CopyValue<bool>,
    follows_run: CopyValue<bool>,
    drag: CopyValue<Option<Drag>>,
    should_reduce_motion: Signal<bool>,
    on_background_press: CopyValue<Callback<()>>,
    on_wheel_zoom: CopyValue<Callback<()>>,
}

fn size_of(probe: BoxProbe) -> Size {
    let Some(bounds) = probe.get() else {
        return NO_SIZE;
    };
    Size {
        width: f64::from(bounds.size.width),
        height: f64::from(bounds.size.height),
    }
}

fn point_of(event: &PointerEvent) -> Point {
    let place = event.client_coordinates();
    Point {
        x: place.x,
        y: place.y,
    }
}

impl Viewport {
    /// The view was placed once: the canvas may be shown.
    pub fn is_ready(self) -> bool {
        self.is_ready.get()
    }

    pub fn frame_probe(self) -> BoxProbe {
        self.frame
    }

    pub fn approval_probe(self) -> BoxProbe {
        self.approval
    }

    pub fn overlay_probe(self, name: OverlayName) -> BoxProbe {
        match name {
            OverlayName::Top => self.overlays.top,
            OverlayName::Card => self.overlays.card,
            OverlayName::Bottom => self.overlays.bottom,
            OverlayName::Map => self.overlays.map,
        }
    }

    /// The bar on top takes the place of the map on a narrow screen. The card shows with a run.
    pub fn note_overlays(self, has_top: bool, has_card: bool) {
        self.overlays.has_top.set(has_top);
        self.overlays.has_card.set(has_card);
    }

    pub fn frame_size(self) -> Size {
        size_of(self.frame)
    }

    fn overlay_of(self, name: OverlayName) -> Option<Overlay> {
        let frame = self.frame.get()?;
        let bounds = self.overlay_probe(name).get()?;
        let place = bounds.origin - frame.origin;
        let left = f64::from(place.x);
        let top = f64::from(place.y);
        let rect = Rect {
            left,
            top,
            right: left + f64::from(bounds.size.width),
            bottom: top + f64::from(bounds.size.height),
        };
        Some(Overlay { name, rect })
    }

    fn measure(self) -> Measure {
        let top_or_map = match self.overlays.has_top.get() {
            true => OverlayName::Top,
            false => OverlayName::Map,
        };
        let mut names = vec![OverlayName::Bottom, top_or_map];
        if self.overlays.has_card.get() {
            names.push(OverlayName::Card);
        }
        let overlays = names.into_iter().filter_map(|name| self.overlay_of(name));
        Measure {
            height: self.frame_size().height,
            overlays: overlays.collect(),
        }
    }

    pub fn zoom_by(self, direction: i8) {
        let size = self.frame_size();
        let centre = Point {
            x: size.width / 2.0,
            y: size.height / 2.0,
        };
        let current = self.store.rest();
        let zoom = stepped_zoom(current.zoom, direction);
        let zoomed = zoomed_around(current, zoom, centre);
        let kept = self.kept_in_frame(zoomed);
        self.take_over();
        self.move_to(kept);
    }

    pub fn fit(self) {
        let insets = insets_of(&self.measure());
        let fitted = fit_of(self.frame_size(), self.flow_size(), insets);
        self.take_over();
        self.move_to(fitted);
    }

    pub fn go_home(self) {
        self.is_at_home.set(true);
        self.follows_run.set(true);
        self.settle_home();
    }

    pub fn show(self, view: View) {
        let kept = self.kept_in_frame(view);
        self.take_over();
        self.store.jump(kept);
    }

    pub fn pan_by(self, offset_x: f64, offset_y: f64) {
        let current = self.store.rest();
        self.show(View {
            x: current.x + offset_x,
            y: current.y + offset_y,
            zoom: current.zoom,
        });
    }

    pub fn reveal(self, area: Box) {
        let size = self.frame_size();
        if size.width == 0.0 {
            return;
        }
        let current = self.store.rest();
        let Some(shift) = reveal_shift_of(&self.measure(), size, current, &area) else {
            return;
        };
        let moved = View {
            x: current.x + shift.x,
            y: current.y + shift.y,
            zoom: current.zoom,
        };
        let kept = self.kept_in_frame(moved);
        self.is_at_home.set(false);
        self.move_to(kept);
    }

    /// Keeps the step at work in sight, with the card it may ask an approval with.
    pub fn follow(self, area: Box, has_card: bool) {
        let follows_run = self.follows_run.get();
        if !follows_run {
            return;
        }
        if !has_card {
            self.reveal(area);
            return;
        }
        spawn(async move {
            let mut frames = Frames::start();
            // The card is drawn in the first frame, and measured in the second.
            frames.next().await;
            frames.next().await;
            let card = size_of(self.approval);
            let view = self.store.rest();
            let both = box_with_card(&area, card, self.frame_size(), view);
            self.reveal(both);
        });
    }

    pub fn start_following(self) {
        self.follows_run.set(true);
    }

    fn take_over(self) {
        self.is_at_home.set(false);
        self.follows_run.set(false);
    }

    fn flow_size(self) -> Size {
        self.layout.with(flow_size_of)
    }

    fn kept_in_frame(self, view: View) -> View {
        clamped_to(view, self.frame_size(), self.flow_size())
    }

    fn move_to(self, view: View) {
        let should_reduce_motion = *self.should_reduce_motion.peek();
        if should_reduce_motion {
            self.store.jump(view);
            return;
        }
        self.store.glide(view);
    }

    fn home(self) -> View {
        let measure = self.measure();
        let size = self.frame_size();
        self.layout
            .with(|layout| home_view_of(&measure, size, layout))
    }

    fn settle_home(self) {
        let is_measured = self.frame_size().width > 0.0;
        let is_at_home = self.is_at_home.get();
        if is_measured && is_at_home {
            self.move_to(self.home());
        }
    }

    /// The frame took another size: the view follows at once.
    fn resize(self) {
        let is_at_home = self.is_at_home.get();
        let view = match is_at_home {
            true => self.home(),
            false => self.kept_in_frame(self.store.rest()),
        };
        self.store.jump(view);
        self.is_ready.set(true);
    }

    fn zoom_at(self, position: gpui::Point<Pixels>, factor: f64) {
        let Some(frame) = self.frame.get() else {
            return;
        };
        let place = position - frame.origin;
        let anchor = Point {
            x: f64::from(place.x),
            y: f64::from(place.y),
        };
        let current = self.store.rest();
        let zoomed = zoomed_around(current, current.zoom * factor, anchor);
        self.show(zoomed);
        self.on_wheel_zoom.with(|heard| heard.call(()));
    }

    /// The wheel enlarges the canvas with Ctrl or Cmd held. Alone, it is left to the page.
    pub fn take_wheel(self, event: &ScrollEvent) -> bool {
        let is_zoom = event.modifiers.control || event.modifiers.platform;
        if !is_zoom {
            return false;
        }
        let down = match event.delta {
            ScrollDelta::Pixels(delta) => f64::from(delta.y),
            ScrollDelta::Lines(delta) => f64::from(delta.y) * LINE_PIXELS,
        };
        let exponent = down * WHEEL_ZOOM_RATE;
        self.zoom_at(event.position, exponent.exp());
        true
    }

    pub fn take_pinch(self, event: &PinchEvent) {
        self.zoom_at(event.position, 1.0 + f64::from(event.delta));
    }

    pub fn start_pan(self, event: &PointerEvent) {
        self.drag.set(Some(Drag {
            start: point_of(event),
            view: self.store.rest(),
            has_moved: false,
        }));
    }

    pub fn pan(self, event: &PointerEvent) {
        let Some(current) = self.drag.get() else {
            return;
        };
        let place = point_of(event);
        let offset_x = place.x - current.start.x;
        let offset_y = place.y - current.start.y;
        let distance = offset_x.hypot(offset_y);
        let is_still = !current.has_moved && distance < DRAG_SLACK_PX;
        if is_still {
            return;
        }
        self.drag.set(Some(Drag {
            has_moved: true,
            ..current
        }));
        self.show(View {
            x: current.view.x + offset_x,
            y: current.view.y + offset_y,
            zoom: current.view.zoom,
        });
    }

    /// A press that did not move is a press on the background.
    pub fn end_pan(self) {
        let ended = self.drag.get();
        self.drag.set(None);
        let is_press = ended.is_some_and(|drag| !drag.has_moved);
        if is_press {
            self.on_background_press.with(|heard| heard.call(()));
        }
    }
}

#[track_caller]
pub fn use_viewport(
    window: &mut Window,
    cx: &mut App,
    layout: &FlowLayout,
    on_background_press: Callback<()>,
    on_wheel_zoom: Callback<()>,
) -> Viewport {
    let overlays = Overlays {
        top: use_box(window, cx),
        card: use_box(window, cx),
        bottom: use_box(window, cx),
        map: use_box(window, cx),
        has_top: use_hook(window, cx, || CopyValue::new(false)),
        has_card: use_hook(window, cx, || CopyValue::new(false)),
    };
    let viewport = Viewport {
        store: use_view_store(window, cx),
        frame: use_box(window, cx),
        overlays,
        approval: use_box(window, cx),
        is_ready: use_signal(window, cx, || false),
        layout: use_hook(window, cx, || CopyValue::new(layout.clone())),
        is_at_home: use_hook(window, cx, || CopyValue::new(true)),
        follows_run: use_hook(window, cx, || CopyValue::new(true)),
        drag: use_hook(window, cx, || CopyValue::new(None)),
        should_reduce_motion: use_prefers_reduced_motion(window, cx),
        on_background_press: use_hook(window, cx, || CopyValue::new(on_background_press)),
        on_wheel_zoom: use_hook(window, cx, || CopyValue::new(on_wheel_zoom)),
    };
    viewport.layout.set(layout.clone());

    let place = (layout.width, layout.height, layout.trunk_x);
    use_reactive_effect(window, cx, place, move |_| viewport.settle_home());
    let size = viewport.frame_size();
    use_reactive_effect(window, cx, size, move |size| {
        if size.width > 0.0 {
            viewport.resize();
        }
    });
    viewport
}

pub fn percent_of(view: View) -> i64 {
    let percent = view.zoom * 100.0;
    percent.round() as i64
}
