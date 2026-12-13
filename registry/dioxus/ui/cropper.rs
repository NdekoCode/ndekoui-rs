use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::core::Task;
use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::cropper::{
    CENTRED, CropArea, CropGesture, CropStep, CropperLayout, crop_area_style_of, is_arrow_key,
    wrapper_style_of, zoom_text_of,
};
use ndekoui_dioxus::motion::{MeasuredSize, Point, use_measured_size};
use ndekoui_dioxus::use_id;

const ROOT: &str = "bg-foreground/[0.04] focus-visible:ring-ring/25 relative flex w-full cursor-move touch-none items-center justify-center overflow-hidden rounded-xl outline-none focus-visible:ring-[3px]";

const DESCRIPTION: &str = "sr-only";

const IMAGE: &str = "pointer-events-none h-full w-full object-cover";

const CROP_AREA: &str = "pointer-events-none absolute border-2 border-white shadow-[0_0_0_9999px_rgb(0_0_0/0.35)] in-[[data-slot=cropper]:focus-visible]:ring-[3px] in-[[data-slot=cropper]:focus-visible]:ring-white/50";

const DEFAULT_DESCRIPTION: &str = "Use mouse wheel or pinch gesture to zoom. Drag with mouse or touch, or use arrow keys to pan the image within the crop area.";

const MARK_SLOT: &str = "__MARK__";

/// Follows the presses, wheel turns and touches on the cropper marked
/// `__MARK__` and sends each as `[kind, deltaY, points]`, the points from
/// the cropper's centre, keeping them from the page as the cropper does.
/// Rust moves and zooms the image. Any message stops it.
const FOLLOW_GESTURES: &str = r#"
const root = document.querySelector('[data-ndekoui-cropper="__MARK__"]');
if (root) {
  const touchKinds = ["touchstart", "touchmove", "touchend", "touchcancel"];
  const options = { passive: false };
  const send = (kind, delta, sources) => {
    const rect = root.getBoundingClientRect();
    const left = rect.left + rect.width / 2;
    const top = rect.top + rect.height / 2;
    const points = Array.from(sources, (source) => [source.clientX - left, source.clientY - top]);
    dioxus.send([kind, delta, points]);
  };
  const onMove = (event) => send("move", 0, [event]);
  const stopDrag = () => {
    window.removeEventListener("mousemove", onMove);
    window.removeEventListener("mouseup", onUp);
  };
  const onUp = () => {
    stopDrag();
    send("up", 0, []);
  };
  const onDown = (event) => {
    if (event.button !== 0) {
      return;
    }
    event.preventDefault();
    send("down", 0, [event]);
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  };
  const onWheel = (event) => {
    event.preventDefault();
    event.stopPropagation();
    send("wheel", event.deltaY, [event]);
  };
  const onTouch = (event) => {
    event.preventDefault();
    send(event.type, 0, event.touches);
  };
  root.addEventListener("mousedown", onDown);
  root.addEventListener("wheel", onWheel, options);
  for (const kind of touchKinds) {
    root.addEventListener(kind, onTouch, options);
  }
  await dioxus.recv();
  stopDrag();
  root.removeEventListener("mousedown", onDown);
  root.removeEventListener("wheel", onWheel, options);
  for (const kind of touchKinds) {
    root.removeEventListener(kind, onTouch, options);
  }
}
"#;

/// Receives the address of an image, loads it off the page and sends its
/// own size, `[0, 0]` when it fails.
const NATURAL_SIZE: &str = r#"
const url = await dioxus.recv();
const size = await new Promise((resolve) => {
  const image = new Image();
  image.onload = () => resolve([image.naturalWidth, image.naturalHeight]);
  image.onerror = () => resolve([0, 0]);
  image.src = url;
});
dioxus.send(size);
"#;

/// A gesture the page sends: its kind, the wheel's turn and the points.
type Reading = (String, f64, Vec<(f64, f64)>);

/// The number of the next cropper, for the mark its script finds it by.
static NEXT_CROPPER_NUMBER: AtomicU64 = AtomicU64::new(1);

fn next_cropper_number() -> u64 {
    NEXT_CROPPER_NUMBER.fetch_add(1, Ordering::Relaxed)
}

fn point_of(coordinates: (f64, f64)) -> Point {
    let (x, y) = coordinates;
    Point { x, y }
}

/// The image's own size, once it has loaded; none for an image that
/// failed.
fn natural_size_of(size: (f64, f64)) -> Option<MeasuredSize> {
    let (width, height) = size;
    let is_empty = width <= 0.0 || height <= 0.0;
    if is_empty {
        return None;
    }
    Some(MeasuredSize { width, height })
}

/// Loads the image at `url` off the page, as the cropper does with
/// `new Image()`, and sets its own size once it has loaded or failed.
async fn read_natural_size(url: String, mut natural_size: Signal<Option<MeasuredSize>>) {
    let mut script = document::eval(NATURAL_SIZE);
    let _ = script.send(url);
    let read = script.recv::<(f64, f64)>().await;
    let size = read.ok().and_then(natural_size_of);
    natural_size.set(size);
}

/// Hands the page's gestures to the cropper for as long as it lives.
async fn follow_gestures(mut script: Eval, state: CropperState) {
    loop {
        let received = script.recv::<Reading>().await;
        match received {
            Ok(reading) => state.on_reading(reading),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// What the cropper keeps and hands its parts.
#[derive(Clone, Copy)]
struct CropperState {
    image: Memo<String>,
    layout: Memo<CropperLayout>,
    offset: Signal<Point>,
    internal_zoom: Signal<f64>,
    held_zoom: Memo<Option<f64>>,
    zoom: Memo<f64>,
    natural_size: Signal<Option<MeasuredSize>>,
    loading: Signal<Option<Task>>,
    gesture: CopyValue<CropGesture>,
    description_id: CopyValue<String>,
    on_crop_change: Option<EventHandler<Option<CropArea>>>,
    on_zoom_change: Option<EventHandler<f64>>,
}

impl CropperState {
    fn offset_now(&self) -> Point {
        *self.offset.peek()
    }

    fn zoom_now(&self) -> f64 {
        *self.zoom.peek()
    }

    fn layout_now(&self) -> CropperLayout {
        *self.layout.peek()
    }

    fn set_offset(&self, next: Point) {
        let mut offset = self.offset;
        offset.set(next);
    }

    /// The cropper's own zoom goes back to the smallest, unless the caller
    /// holds it.
    fn reset_zoom(&self) {
        let is_controlled = self.held_zoom.peek().is_some();
        let min_zoom = self.layout_now().min_zoom;
        let is_reset = *self.internal_zoom.peek() == min_zoom;
        if is_controlled || is_reset {
            return;
        }
        let mut internal_zoom = self.internal_zoom;
        internal_zoom.set(min_zoom);
    }

    /// The cropper's `updateZoom`: the caller hears of the new zoom, or the
    /// cropper keeps it when the zoom is its own.
    fn update_zoom(&self, next: f64) {
        if let Some(on_zoom_change) = self.on_zoom_change {
            on_zoom_change.call(next);
            return;
        }
        let is_controlled = self.held_zoom.peek().is_some();
        if is_controlled {
            return;
        }
        let mut internal_zoom = self.internal_zoom;
        internal_zoom.set(next);
    }

    fn report_crop(&self, at: Point, current_zoom: f64) {
        let Some(on_crop_change) = self.on_crop_change else {
            return;
        };
        let crop = self.layout_now().crop_of(at, current_zoom);
        on_crop_change.call(crop);
    }

    fn apply(&self, step: CropStep) {
        match step {
            CropStep::Pan(next) => self.set_offset(next),
            CropStep::Zoom { zoom, offset } => {
                self.update_zoom(zoom);
                self.set_offset(offset);
                self.report_crop(offset, zoom);
            }
            CropStep::End => {
                let at = self.offset_now();
                let current_zoom = self.zoom_now();
                self.report_crop(at, current_zoom);
            }
        }
    }

    fn apply_some(&self, step: Option<CropStep>) {
        if let Some(step) = step {
            self.apply(step);
        }
    }

    /// Starts over with the image at `url`: centred, at the smallest zoom
    /// unless the caller holds it, and measured once it has loaded.
    fn load_image(&self, url: String) {
        self.set_offset(CENTRED);
        self.reset_zoom();
        let mut loading = self.loading;
        if let Some(task) = loading.take() {
            task.cancel();
        }
        if url.is_empty() {
            let mut natural_size = self.natural_size;
            natural_size.set(None);
            return;
        }
        let task = spawn(read_natural_size(url, self.natural_size));
        loading.set(Some(task));
    }

    /// Keeps the image over the crop area as the sizes or the zoom change,
    /// and reports the crop.
    fn settle(&self) {
        let current_layout = *self.layout.read();
        let current_zoom = *self.zoom.read();
        if !current_layout.is_ready() {
            self.set_offset(CENTRED);
            self.reset_zoom();
            self.report_crop(CENTRED, current_zoom);
            return;
        }
        let at = self.offset_now();
        let restricted = current_layout.restrict(at, current_zoom);
        if restricted != at {
            self.set_offset(restricted);
        }
        self.report_crop(restricted, current_zoom);
    }

    fn on_reading(&self, reading: Reading) {
        let (kind, delta, coordinates) = reading;
        let points: Vec<Point> = coordinates.into_iter().map(point_of).collect();
        match kind.as_str() {
            "down" => self.press(&points),
            "move" => self.drag(&points),
            "up" => self.release(),
            "wheel" => self.wheel(&points, delta),
            "touchstart" => self.touch_start(&points),
            "touchmove" => self.touch_move(&points),
            _ => self.touch_end(&points),
        }
    }

    fn press(&self, points: &[Point]) {
        let Some(point) = points.first().copied() else {
            return;
        };
        let at = self.offset_now();
        let mut gesture = self.gesture;
        gesture.with_mut(|gesture| gesture.press(point, at));
    }

    fn drag(&self, points: &[Point]) {
        let Some(point) = points.first().copied() else {
            return;
        };
        let current_layout = self.layout_now();
        let current_zoom = self.zoom_now();
        let step = self
            .gesture
            .peek()
            .drag(point, current_zoom, &current_layout);
        self.apply_some(step);
    }

    fn release(&self) {
        let mut gesture = self.gesture;
        let step = gesture.with_mut(CropGesture::release);
        self.apply(step);
    }

    fn wheel(&self, points: &[Point], delta: f64) {
        let Some(anchor) = points.first().copied() else {
            return;
        };
        let current_layout = self.layout_now();
        let at = self.offset_now();
        let current_zoom = self.zoom_now();
        let step = current_layout.wheel(anchor, delta, at, current_zoom);
        self.apply_some(step);
    }

    fn touch_start(&self, points: &[Point]) {
        let is_ready = self.layout_now().is_ready();
        if !is_ready {
            return;
        }
        let at = self.offset_now();
        let current_zoom = self.zoom_now();
        let mut gesture = self.gesture;
        gesture.with_mut(|gesture| gesture.touch_start(points, at, current_zoom));
    }

    fn touch_move(&self, points: &[Point]) {
        let current_layout = self.layout_now();
        if !current_layout.is_ready() {
            return;
        }
        let current_zoom = self.zoom_now();
        let step = self
            .gesture
            .peek()
            .touch_move(points, current_zoom, &current_layout);
        self.apply_some(step);
    }

    fn touch_end(&self, points: &[Point]) {
        let at = self.offset_now();
        let mut gesture = self.gesture;
        let step = gesture.with_mut(|gesture| gesture.touch_end(points, at));
        self.apply_some(step);
    }

    fn key_down(&self, event: KeyboardEvent) {
        let current_layout = self.layout_now();
        if !current_layout.is_ready() {
            return;
        }
        let key = event.key().to_string();
        if !is_arrow_key(&key) {
            return;
        }
        event.prevent_default();
        let at = self.offset_now();
        let current_zoom = self.zoom_now();
        let moved = current_layout.arrow_offset(&key, at, current_zoom);
        if let Some(next) = moved {
            self.set_offset(next);
        }
    }

    fn key_up(&self, event: KeyboardEvent) {
        let key = event.key().to_string();
        if is_arrow_key(&key) {
            self.apply(CropStep::End);
        }
    }
}

/// An image to drag and zoom under a fixed crop area, as
/// `@origin-space/image-cropper`'s `Cropper.Root`: a mouse or a finger
/// drags it, the wheel or a pinch zooms it about the pointer, and the arrow
/// keys move it. `zoom` makes the zoom the caller's, who hears of each new
/// zoom through `on_zoom_change`. `on_crop_change` hears of the part of the
/// image the crop area covers, in the image's own pixels, after each
/// gesture. Draw `CropperDescription`, `CropperImage` and `CropperCropArea`
/// inside.
#[component]
pub fn Cropper(
    #[props(into)] class: Option<String>,
    /// The address of the image.
    #[props(into)]
    image: String,
    /// The room around the crop area, in pixels.
    #[props(default = 25.0)]
    crop_padding: f64,
    /// The crop area's width over its height.
    #[props(default = 1.0)]
    aspect_ratio: f64,
    #[props(default = 1.0)] min_zoom: f64,
    #[props(default = 3.0)] max_zoom: f64,
    /// The zoom, for a cropper whose zoom the caller holds.
    zoom: Option<f64>,
    on_crop_change: Option<EventHandler<Option<CropArea>>>,
    on_zoom_change: Option<EventHandler<f64>>,
    children: Element,
) -> Element {
    let id = use_id();
    let description_id = use_hook(move || CopyValue::new(id));
    let number = use_hook(next_cropper_number);
    let mut is_mounted = use_signal(|| false);
    let mut script = use_hook(|| CopyValue::new(None::<Eval>));
    let container = use_measured_size();
    let natural_size = use_signal(|| None::<MeasuredSize>);
    let internal_zoom = use_signal(|| min_zoom);
    let offset = use_signal(|| CENTRED);
    let loading = use_signal(|| None::<Task>);
    let gesture = use_hook(|| CopyValue::new(CropGesture::IDLE));
    let image = use_memo(use_reactive!(|image| image));
    let held_zoom = use_memo(use_reactive!(|zoom| zoom));
    let effective_zoom = use_memo(move || {
        let held = held_zoom();
        if let Some(zoom) = held {
            return zoom;
        }
        internal_zoom()
    });
    let layout =
        use_memo(use_reactive!(|crop_padding,
                                aspect_ratio,
                                min_zoom,
                                max_zoom| {
            let measured = container.size();
            let loaded = natural_size();
            CropperLayout::new(
                measured,
                loaded,
                crop_padding,
                aspect_ratio,
                min_zoom,
                max_zoom,
            )
        }));
    let state = CropperState {
        image,
        layout,
        offset,
        internal_zoom,
        held_zoom,
        zoom: effective_zoom,
        natural_size,
        loading,
        gesture,
        description_id,
        on_crop_change,
        on_zoom_change,
    };
    use_context_provider(|| state);

    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let url = image();
        state.load_image(url);
    });
    use_effect(move || state.settle());
    use_effect(move || {
        let has_mounted = is_mounted();
        if !has_mounted {
            return;
        }
        let mark = number.to_string();
        let source = FOLLOW_GESTURES.replace(MARK_SLOT, &mark);
        let opened = document::eval(&source);
        script.set(Some(opened));
        spawn(follow_gestures(opened, state));
    });
    use_drop(move || {
        let opened = script.try_peek().map(|opened| *opened);
        if let Ok(Some(opened)) = opened {
            let _ = opened.send(false);
        }
    });

    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[ROOT, &caller_classes]);
    let current_zoom = effective_zoom();
    let zoom_text = zoom_text_of(current_zoom);
    let described_by = description_id.cloned();
    let mark = is_mounted().then(|| number.to_string());

    rsx! {
        div {
            class: classes,
            tabindex: "0",
            role: "application",
            "aria-label": "Interactive image cropper",
            "aria-describedby": described_by,
            "aria-valuemin": "{min_zoom}",
            "aria-valuemax": "{max_zoom}",
            "aria-valuenow": "{current_zoom}",
            "aria-valuetext": zoom_text,
            "data-slot": "cropper",
            "data-ndekoui-cropper": mark,
            onmounted: move |_| is_mounted.set(true),
            onresize: move |event| container.measure(event),
            onkeydown: move |event| state.key_down(event),
            onkeyup: move |event| state.key_up(event),
            {children}
        }
    }
}

/// What the cropper tells screen readers about its gestures, hidden from
/// sight.
#[component]
pub fn CropperDescription(#[props(into)] class: Option<String>) -> Element {
    let state = use_context::<CropperState>();
    let id = state.description_id.cloned();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[DESCRIPTION, &caller_classes]);

    rsx! {
        div { id, class: classes, "data-slot": "cropper-description", "{DEFAULT_DESCRIPTION}" }
    }
}

/// The image, at its offset and zoom under the crop area.
#[component]
pub fn CropperImage(#[props(into)] class: Option<String>) -> Element {
    let state = use_context::<CropperState>();
    let source = state.image.cloned();
    if source.is_empty() {
        return rsx! {};
    }
    let current_layout = *state.layout.read();
    let at = *state.offset.read();
    let current_zoom = *state.zoom.read();
    let style = wrapper_style_of(current_layout.wrapper, at, current_zoom);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[IMAGE, &caller_classes]);

    rsx! {
        div { style,
            img {
                src: source,
                alt: "Image being cropped",
                draggable: "false",
                "aria-hidden": "true",
                class: classes,
                "data-slot": "cropper-image",
            }
        }
    }
}

/// The crop area, centred in the cropper, with the mask around it.
#[component]
pub fn CropperCropArea(#[props(into)] class: Option<String>) -> Element {
    let state = use_context::<CropperState>();
    let current_layout = *state.layout.read();
    if !current_layout.has_crop_area() {
        return rsx! {};
    }
    let style = crop_area_style_of(current_layout.crop_area);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[CROP_AREA, &caller_classes]);

    rsx! {
        div {
            style,
            "aria-hidden": "true",
            class: classes,
            "data-slot": "cropper-crop-area",
        }
    }
}
