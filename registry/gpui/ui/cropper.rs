use gpui::{
    ImageSource, ImgResourceLoader, KeyDownEvent, KeyUpEvent, PinchEvent, Pixels, Role,
    ScrollEvent, canvas, point,
};
use ndekoui_gpui::component;
use ndekoui_gpui::component::Key;
use ndekoui_gpui::cropper::{
    CENTRED, CropArea, CropGesture, CropStep, CropperLayout, is_arrow_key, zoom_text_of,
};
use ndekoui_gpui::keyboard::web_key;
use ndekoui_gpui::motion::{MeasuredSize, Point, use_measured_size};
use ndekoui_gpui::paint::{natural_size, source_of};
use ndekoui_gpui::pointer_area::{PointerSpot, PointerStep, use_pointer_area};
use ndekoui_gpui::prelude::*;

const DEFAULT_DESCRIPTION: &str = "Use mouse wheel or pinch gesture to zoom. Drag with mouse or touch, or use arrow keys to pan the image within the crop area.";

const CROPPER: &str = "cropper";

/// The wheel travel that `CropperLayout::wheel` reads as a zoom twice as large.
const WHEEL_FOR_DOUBLE: f64 = 200.0;

fn root() -> Look {
    let theme = theme();
    Look::new()
        .group(CROPPER)
        .relative()
        .flex()
        .w_full()
        .cursor_move()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded(theme.radius_xl)
        .bg(theme.foreground.opacity(0.04))
        .focus_visible(|look| look.ring(px(3.0), theme.ring.opacity(0.25)))
}

fn description() -> Look {
    Look::new().sr_only()
}

fn picture_look() -> Look {
    Look::new().size_full().object_fit(ObjectFit::Cover)
}

fn crop_area() -> Look {
    let veil = BoxShadow {
        color: black().opacity(0.35),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(9999.0),
        inset: false,
    };
    Look::new()
        .absolute()
        .border_2()
        .border_color(white())
        .shadow_css(&[veil])
        .group_focus_visible(CROPPER, |look| look.ring(px(3.0), white().opacity(0.5)))
}

fn pixels(length: f64) -> Pixels {
    px(length as f32)
}

/// The size of the image file. None while it loads, and when it cannot be read.
fn natural_size_of(
    image: &SharedString,
    window: &mut Window,
    cx: &mut App,
) -> Option<MeasuredSize> {
    if image.is_empty() {
        return None;
    }
    let ImageSource::Resource(resource) = source_of(image) else {
        return None;
    };
    let loaded = window.use_asset::<ImgResourceLoader>(&resource, cx)?;
    let file = loaded.ok()?;
    let (width, height) = natural_size(image, &file);
    let width = f64::from(width);
    let height = f64::from(height);
    let is_empty = width <= 0.0 || height <= 0.0;
    if is_empty {
        return None;
    }
    Some(MeasuredSize { width, height })
}

#[derive(Clone)]
struct CropperState {
    image: SharedString,
    layout: CropperLayout,
    offset: Signal<Point>,
    internal_zoom: Signal<f64>,
    held_zoom: Option<f64>,
    gesture: CopyValue<CropGesture>,
    on_crop_change: Option<EventHandler<Option<CropArea>>>,
    on_zoom_change: Option<EventHandler<f64>>,
}

impl CropperState {
    fn offset_now(&self) -> Point {
        *self.offset.peek()
    }

    fn zoom_now(&self) -> f64 {
        self.held_zoom.unwrap_or(*self.internal_zoom.peek())
    }

    fn reset_zoom(&self) {
        let min_zoom = self.layout.min_zoom;
        let is_controlled = self.held_zoom.is_some();
        let is_reset = *self.internal_zoom.peek() == min_zoom;
        if is_controlled || is_reset {
            return;
        }
        self.internal_zoom.set(min_zoom);
    }

    fn update_zoom(&self, next: f64) {
        if let Some(on_zoom_change) = &self.on_zoom_change {
            on_zoom_change.call(next);
            return;
        }
        let is_controlled = self.held_zoom.is_some();
        if is_controlled {
            return;
        }
        self.internal_zoom.set(next);
    }

    fn report_crop(&self, at: Point, current_zoom: f64) {
        let Some(on_crop_change) = &self.on_crop_change else {
            return;
        };
        let crop = self.layout.crop_of(at, current_zoom);
        on_crop_change.call(crop);
    }

    fn apply(&self, step: CropStep) {
        match step {
            CropStep::Pan(next) => self.offset.set(next),
            CropStep::Zoom { zoom, offset } => {
                self.update_zoom(zoom);
                self.offset.set(offset);
                self.report_crop(offset, zoom);
            }
            CropStep::End => self.report_crop(self.offset_now(), self.zoom_now()),
        }
    }

    fn apply_some(&self, step: Option<CropStep>) {
        if let Some(step) = step {
            self.apply(step);
        }
    }

    fn show_new_image(&self) {
        self.offset.set(CENTRED);
        self.reset_zoom();
    }

    fn settle(&self) {
        let current_zoom = self.zoom_now();
        if !self.layout.is_ready() {
            self.show_new_image();
            self.report_crop(CENTRED, current_zoom);
            return;
        }
        let at = self.offset_now();
        let restricted = self.layout.restrict(at, current_zoom);
        if restricted != at {
            self.offset.set(restricted);
        }
        self.report_crop(restricted, current_zoom);
    }

    /// From the middle of the cropper, as the maths of the crop count.
    fn receive(&self, step: PointerStep, spot: PointerSpot) {
        let point = Point {
            x: spot.x() - spot.width() / 2.0,
            y: spot.y() - spot.height() / 2.0,
        };
        match step {
            PointerStep::Press => {
                let at = self.offset_now();
                self.gesture.with_mut(|gesture| gesture.press(point, at));
            }
            PointerStep::Drag => {
                let gesture = self.gesture.get();
                let step = gesture.drag(point, self.zoom_now(), &self.layout);
                self.apply_some(step);
            }
            PointerStep::Release => {
                let step = self.gesture.with_mut(CropGesture::release);
                self.apply(step);
            }
            PointerStep::Hover | PointerStep::Leave => {}
        }
    }

    fn wheel(&self, anchor: Point, delta: f64) {
        let step = self
            .layout
            .wheel(anchor, delta, self.offset_now(), self.zoom_now());
        self.apply_some(step);
    }

    fn press_key(&self, event: &KeyDownEvent, cx: &mut App) {
        if !self.layout.is_ready() {
            return;
        }
        let key = web_key(&event.keystroke);
        if !is_arrow_key(&key) {
            return;
        }
        cx.stop_propagation();
        let moved = self
            .layout
            .arrow_offset(&key, self.offset_now(), self.zoom_now());
        if let Some(next) = moved {
            self.offset.set(next);
        }
    }

    fn release_key(&self, event: &KeyUpEvent) {
        let key = web_key(&event.keystroke);
        if is_arrow_key(&key) {
            self.apply(CropStep::End);
        }
    }
}

pub struct Cropper {
    key: Key,
    image: SharedString,
    crop_padding: f64,
    aspect_ratio: f64,
    min_zoom: f64,
    max_zoom: f64,
    zoom: Option<f64>,
    on_crop_change: Option<EventHandler<Option<CropArea>>>,
    on_zoom_change: Option<EventHandler<f64>>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Cropper);
ndekoui_gpui::default_new!(Cropper);

impl Cropper {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            image: SharedString::default(),
            crop_padding: 25.0,
            aspect_ratio: 1.0,
            min_zoom: 1.0,
            max_zoom: 3.0,
            zoom: None,
            on_crop_change: None,
            on_zoom_change: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn image(mut self, image: impl Into<SharedString>) -> Self {
        self.image = image.into();
        self
    }

    pub fn crop_padding(mut self, crop_padding: f64) -> Self {
        self.crop_padding = crop_padding;
        self
    }

    pub fn aspect_ratio(mut self, aspect_ratio: f64) -> Self {
        self.aspect_ratio = aspect_ratio;
        self
    }

    pub fn min_zoom(mut self, min_zoom: f64) -> Self {
        self.min_zoom = min_zoom;
        self
    }

    pub fn max_zoom(mut self, max_zoom: f64) -> Self {
        self.max_zoom = max_zoom;
        self
    }

    pub fn zoom(mut self, zoom: f64) -> Self {
        self.zoom = Some(zoom);
        self
    }

    pub fn on_crop_change(mut self, on_crop_change: impl Fn(Option<CropArea>) + 'static) -> Self {
        self.on_crop_change = Some(EventHandler::new(on_crop_change));
        self
    }

    pub fn on_zoom_change(mut self, on_zoom_change: impl Fn(f64) + 'static) -> Self {
        self.on_zoom_change = Some(EventHandler::new(on_zoom_change));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Cropper {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Cropper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let min_zoom = self.min_zoom;
        let container = use_measured_size(window, cx);
        let offset = use_signal(window, cx, || CENTRED);
        let internal_zoom = use_signal(window, cx, || min_zoom);
        let gesture = use_hook(window, cx, || CopyValue::new(CropGesture::IDLE));
        let middle = use_hook(window, cx, || CopyValue::new(CENTRED));
        let area = use_pointer_area(window, cx);
        let natural_size = natural_size_of(&self.image, window, cx);
        let layout = CropperLayout::new(
            container.size(),
            natural_size,
            self.crop_padding,
            self.aspect_ratio,
            min_zoom,
            self.max_zoom,
        );
        let current_zoom = self.zoom.unwrap_or(internal_zoom.get());
        let state = CropperState {
            image: self.image.clone(),
            layout,
            offset,
            internal_zoom,
            held_zoom: self.zoom,
            gesture,
            on_crop_change: self.on_crop_change,
            on_zoom_change: self.on_zoom_change,
        };
        let loaded = state.clone();
        use_reactive_effect(window, cx, self.image, move |_| loaded.show_new_image());
        let settled = state.clone();
        let seen = (layout, current_zoom);
        use_reactive_effect(window, cx, seen, move |_| settled.settle());

        let follow = state.clone();
        let wheeled = state.clone();
        let pinched = state.clone();
        let pressed = state.clone();
        let released = state.clone();
        let scroll = move |event: &ScrollEvent, window: &mut Window, cx: &mut App| {
            cx.stop_propagation();
            let delta = event.delta.pixel_delta(window.line_height());
            let anchor = from_middle(event.position, middle.get());
            // A wheel turned down is positive on the web and negative here.
            wheeled.wheel(anchor, -f64::from(delta.y));
        };
        let pinch = move |event: &PinchEvent, _: &mut Window, cx: &mut App| {
            cx.stop_propagation();
            let growth = pinched.zoom_now() * f64::from(event.delta);
            let anchor = from_middle(event.position, middle.get());
            pinched.wheel(anchor, -growth * WHEEL_FOR_DOUBLE);
        };
        let element = div()
            .id(CROPPER)
            .role(Role::Application)
            .aria_label("Interactive image cropper")
            .aria_description(DEFAULT_DESCRIPTION)
            .aria_min_numeric_value(min_zoom)
            .aria_max_numeric_value(self.max_zoom)
            .aria_numeric_value(current_zoom)
            .aria_value(zoom_text_of(current_zoom))
            .focusable()
            .tab_index(0)
            .on_scroll(scroll)
            .on_pinch(pinch)
            .on_key_down(move |event, _, cx| pressed.press_key(event, cx))
            .on_key_up(move |event, _, _| released.release_key(event))
            .look(cn([root(), self.look]))
            .child(container.probe())
            .child(middle_probe(middle))
            .children(self.children)
            .child(area.layer(move |step, spot| follow.receive(step, spot)));
        provide(state, element)
    }
}

fn from_middle(position: gpui::Point<Pixels>, middle: Point) -> Point {
    Point {
        x: f64::from(position.x) - middle.x,
        y: f64::from(position.y) - middle.y,
    }
}

fn middle_probe(middle: CopyValue<Point>) -> impl IntoElement {
    canvas(
        move |bounds, _, _| {
            let center = bounds.center();
            middle.set(Point {
                x: f64::from(center.x),
                y: f64::from(center.y),
            });
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

pub struct CropperDescription {
    key: Key,
    look: Look,
}

component!(CropperDescription);
ndekoui_gpui::default_new!(CropperDescription);

impl CropperDescription {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CropperDescription {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(cn([description(), self.look]))
            .child(DEFAULT_DESCRIPTION)
    }
}

pub struct CropperImage {
    key: Key,
    look: Look,
}

component!(CropperImage);
ndekoui_gpui::default_new!(CropperImage);

impl CropperImage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CropperImage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<CropperState>(window, cx);
        let layout = state.layout;
        if !layout.is_ready() {
            return div().into_any_element();
        }
        let at = state.offset.get();
        let zoom = state.held_zoom.unwrap_or(state.internal_zoom.get());
        let width = layout.wrapper.width * zoom;
        let height = layout.wrapper.height * zoom;
        let picture = img(source_of(&state.image)).look(cn([picture_look(), self.look]));
        div()
            .absolute()
            .top(relative(0.5))
            .left(relative(0.5))
            .ml(pixels(at.x - width / 2.0))
            .mt(pixels(at.y - height / 2.0))
            .w(pixels(width))
            .h(pixels(height))
            .child(picture)
            .into_any_element()
    }
}

pub struct CropperCropArea {
    key: Key,
    look: Look,
}

component!(CropperCropArea);
ndekoui_gpui::default_new!(CropperCropArea);

impl CropperCropArea {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CropperCropArea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = use_context::<CropperState>(window, cx);
        let layout = state.layout;
        if !layout.has_crop_area() {
            return div().into_any_element();
        }
        let size = layout.crop_area;
        let place = Look::new()
            .top(relative(0.5))
            .left(relative(0.5))
            .ml(pixels(-size.width / 2.0))
            .mt(pixels(-size.height / 2.0))
            .w(pixels(size.width))
            .h(pixels(size.height));
        div()
            .look(cn([crop_area(), place, self.look]))
            .into_any_element()
    }
}
