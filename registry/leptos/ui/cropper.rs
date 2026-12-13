use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::{Element, Event, HtmlImageElement};
use ndekoui_leptos::cn;
use ndekoui_leptos::cropper::{
    CENTRED, CropArea, CropGesture, CropStep, CropperLayout, crop_area_style_of, is_arrow_key,
    wrapper_style_of, zoom_text_of,
};
use ndekoui_leptos::motion::{MeasuredSize, Point, use_measured_size};
use ndekoui_leptos::use_id;

const ROOT: &str = "bg-foreground/[0.04] focus-visible:ring-ring/25 relative flex w-full cursor-move touch-none items-center justify-center overflow-hidden rounded-xl outline-none focus-visible:ring-[3px]";

const DESCRIPTION: &str = "sr-only";

const IMAGE: &str = "pointer-events-none h-full w-full object-cover";

const CROP_AREA: &str = "pointer-events-none absolute border-2 border-white shadow-[0_0_0_9999px_rgb(0_0_0/0.35)] in-[[data-slot=cropper]:focus-visible]:ring-[3px] in-[[data-slot=cropper]:focus-visible]:ring-white/50";

const DEFAULT_DESCRIPTION: &str = "Use mouse wheel or pinch gesture to zoom. Drag with mouse or touch, or use arrow keys to pan the image within the crop area.";

/// What the cropper hands its parts.
#[derive(Clone, Copy)]
struct CropperContext {
    image: Memo<String>,
    layout: Memo<CropperLayout>,
    offset: RwSignal<Point>,
    zoom: Signal<f64>,
    description_id: StoredValue<String>,
}

/// An image the browser loads off the page to read its own size, with the
/// handler of its end.
struct PendingImage {
    image: HtmlImageElement,
    _on_end: Closure<dyn FnMut(Event)>,
}

impl PendingImage {
    /// Stops listening: the end of this load no longer counts.
    fn forget(self) {
        self.image.set_onload(None);
        self.image.set_onerror(None);
    }
}

/// The image's own size, once it has loaded; none for an image that
/// failed.
fn natural_size_of(image: &HtmlImageElement) -> Option<MeasuredSize> {
    let width = f64::from(image.natural_width());
    let height = f64::from(image.natural_height());
    let is_empty = width <= 0.0 || height <= 0.0;
    if is_empty {
        return None;
    }
    Some(MeasuredSize { width, height })
}

/// Loads the image at `url` off the page, as the cropper does with
/// `new Image()`, and sets `natural_size` once it has loaded or failed.
fn start_loading(url: &str, natural_size: RwSignal<Option<MeasuredSize>>) -> Option<PendingImage> {
    let image = HtmlImageElement::new().ok()?;
    let loaded = image.clone();
    let on_end = Closure::<dyn FnMut(Event)>::new(move |_event: Event| {
        let size = natural_size_of(&loaded);
        let _ = natural_size.try_set(size);
    });
    let handler = on_end.as_ref().unchecked_ref();
    image.set_onload(Some(handler));
    image.set_onerror(Some(handler));
    image.set_src(url);
    let pending = PendingImage {
        image,
        _on_end: on_end,
    };
    Some(pending)
}

fn forget_pending(pending: StoredValue<Option<PendingImage>, LocalStorage>) {
    let taken = pending.try_update_value(Option::take);
    let Some(Some(image)) = taken else {
        return;
    };
    image.forget();
}

fn stop_listening(listeners: StoredValue<Vec<WindowListenerHandle>>) {
    let taken = listeners.try_update_value(std::mem::take);
    let Some(handles) = taken else {
        return;
    };
    for handle in handles {
        handle.remove();
    }
}

/// The centre of the element that handles `event`, on the page.
fn centre_of(event: &Event) -> Option<Point> {
    let target = event.current_target()?;
    let element = target.dyn_into::<Element>().ok()?;
    let rect = element.get_bounding_client_rect();
    let centre = Point {
        x: rect.left() + rect.width() / 2.0,
        y: rect.top() + rect.height() / 2.0,
    };
    Some(centre)
}

fn from_centre(centre: Point, client_x: i32, client_y: i32) -> Point {
    Point {
        x: f64::from(client_x) - centre.x,
        y: f64::from(client_y) - centre.y,
    }
}

fn client_point_of(event: &ev::MouseEvent) -> Point {
    Point {
        x: f64::from(event.client_x()),
        y: f64::from(event.client_y()),
    }
}

/// The fingers still on the cropper, from its centre.
fn touch_points_of(event: &ev::TouchEvent) -> Vec<Point> {
    let Some(centre) = centre_of(event) else {
        return Vec::new();
    };
    let touches = event.touches();
    let count = touches.length();
    let mut points = Vec::new();
    for index in 0..count {
        let Some(touch) = touches.get(index) else {
            continue;
        };
        let point = from_centre(centre, touch.client_x(), touch.client_y());
        points.push(point);
    }
    points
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
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The address of the image.
    #[prop(into)]
    image: Signal<String>,
    /// The room around the crop area, in pixels.
    #[prop(default = 25.0)]
    crop_padding: f64,
    /// The crop area's width over its height.
    #[prop(default = 1.0)]
    aspect_ratio: f64,
    #[prop(default = 1.0)] min_zoom: f64,
    #[prop(default = 3.0)] max_zoom: f64,
    /// The zoom, for a cropper whose zoom the caller holds.
    #[prop(into, optional)]
    zoom: MaybeProp<f64>,
    #[prop(into, optional)] on_crop_change: Option<Callback<Option<CropArea>>>,
    #[prop(into, optional)] on_zoom_change: Option<Callback<f64>>,
    children: Children,
) -> impl IntoView {
    let description_id = StoredValue::new(use_id());
    let image = Memo::new(move |_| image.get());
    let container = use_measured_size();
    let natural_size = RwSignal::new(None::<MeasuredSize>);
    let internal_zoom = RwSignal::new(min_zoom);
    let offset = RwSignal::new(CENTRED);
    let gesture = StoredValue::new(CropGesture::IDLE);
    let drag_listeners = StoredValue::new(Vec::<WindowListenerHandle>::new());
    let pending_image = StoredValue::new_local(None::<PendingImage>);
    let effective_zoom = Signal::derive(move || {
        let held = zoom.get();
        held.unwrap_or_else(|| internal_zoom.get())
    });
    let layout = Memo::new(move |_| {
        let measured = container.size();
        let loaded = natural_size.get();
        CropperLayout::new(
            measured,
            loaded,
            crop_padding,
            aspect_ratio,
            min_zoom,
            max_zoom,
        )
    });
    // The cropper's own zoom goes back to the smallest, unless the caller
    // holds it.
    let reset_zoom = move || {
        let is_controlled = zoom.get_untracked().is_some();
        let is_reset = internal_zoom.get_untracked() == min_zoom;
        if is_controlled || is_reset {
            return;
        }
        internal_zoom.set(min_zoom);
    };
    // The cropper's `updateZoom`: the caller hears of the new zoom, or the
    // cropper keeps it when the zoom is its own.
    let update_zoom = move |next: f64| {
        if let Some(on_zoom_change) = on_zoom_change {
            on_zoom_change.run(next);
            return;
        }
        let is_controlled = zoom.get_untracked().is_some();
        if !is_controlled {
            internal_zoom.set(next);
        }
    };
    let report_crop = move |at: Point, current_zoom: f64| {
        let Some(on_crop_change) = on_crop_change else {
            return;
        };
        let current_layout = layout.get_untracked();
        let crop = current_layout.crop_of(at, current_zoom);
        on_crop_change.run(crop);
    };
    let apply = move |step: CropStep| match step {
        CropStep::Pan(next) => offset.set(next),
        CropStep::Zoom {
            zoom: next_zoom,
            offset: next,
        } => {
            update_zoom(next_zoom);
            offset.set(next);
            report_crop(next, next_zoom);
        }
        CropStep::End => {
            let at = offset.get_untracked();
            let current_zoom = effective_zoom.get_untracked();
            report_crop(at, current_zoom);
        }
    };

    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let url = image.get();
        offset.set(CENTRED);
        reset_zoom();
        forget_pending(pending_image);
        if url.is_empty() {
            natural_size.set(None);
            return;
        }
        let started = start_loading(&url, natural_size);
        let _ = pending_image.try_set_value(started);
    });
    // Keeps the image over the crop area as the sizes or the zoom change,
    // and reports the crop.
    Effect::new(move |_| {
        let current_layout = layout.get();
        let current_zoom = effective_zoom.get();
        if !current_layout.is_ready() {
            offset.set(CENTRED);
            reset_zoom();
            report_crop(CENTRED, current_zoom);
            return;
        }
        let at = offset.get_untracked();
        let restricted = current_layout.restrict(at, current_zoom);
        if restricted != at {
            offset.set(restricted);
        }
        report_crop(restricted, current_zoom);
    });
    on_cleanup(move || {
        forget_pending(pending_image);
        stop_listening(drag_listeners);
    });

    let start_drag = move |event: ev::MouseEvent| {
        let is_main_button = event.button() == 0;
        if !is_main_button {
            return;
        }
        event.prevent_default();
        stop_listening(drag_listeners);
        let point = client_point_of(&event);
        let at = offset.get_untracked();
        gesture.update_value(|gesture| gesture.press(point, at));
        let on_move = window_event_listener(ev::mousemove, move |event| {
            let point = client_point_of(&event);
            let current_zoom = effective_zoom.get_untracked();
            let current_layout = layout.get_untracked();
            let step =
                gesture.with_value(|gesture| gesture.drag(point, current_zoom, &current_layout));
            if let Some(step) = step {
                apply(step);
            }
        });
        let on_up = window_event_listener(ev::mouseup, move |_event| {
            stop_listening(drag_listeners);
            let step = gesture.try_update_value(CropGesture::release);
            if let Some(step) = step {
                apply(step);
            }
        });
        let _ = drag_listeners.try_set_value(vec![on_move, on_up]);
    };
    let zoom_with_wheel = move |event: ev::WheelEvent| {
        event.prevent_default();
        event.stop_propagation();
        let Some(centre) = centre_of(&event) else {
            return;
        };
        let anchor = from_centre(centre, event.client_x(), event.client_y());
        let at = offset.get_untracked();
        let current_zoom = effective_zoom.get_untracked();
        let current_layout = layout.get_untracked();
        let delta = event.delta_y();
        let step = current_layout.wheel(anchor, delta, at, current_zoom);
        if let Some(step) = step {
            apply(step);
        }
    };
    let touch_start = move |event: ev::TouchEvent| {
        let is_ready = layout.with_untracked(CropperLayout::is_ready);
        if !is_ready {
            return;
        }
        event.prevent_default();
        let points = touch_points_of(&event);
        let at = offset.get_untracked();
        let current_zoom = effective_zoom.get_untracked();
        gesture.update_value(|gesture| gesture.touch_start(&points, at, current_zoom));
    };
    let touch_move = move |event: ev::TouchEvent| {
        let current_layout = layout.get_untracked();
        if !current_layout.is_ready() {
            return;
        }
        event.prevent_default();
        let points = touch_points_of(&event);
        let current_zoom = effective_zoom.get_untracked();
        let step = gesture
            .with_value(|gesture| gesture.touch_move(&points, current_zoom, &current_layout));
        if let Some(step) = step {
            apply(step);
        }
    };
    let touch_end = move |event: ev::TouchEvent| {
        event.prevent_default();
        let points = touch_points_of(&event);
        let at = offset.get_untracked();
        let ended = gesture.try_update_value(|gesture| gesture.touch_end(&points, at));
        if let Some(Some(step)) = ended {
            apply(step);
        }
    };
    let move_with_keys = move |event: ev::KeyboardEvent| {
        let current_layout = layout.get_untracked();
        if !current_layout.is_ready() {
            return;
        }
        let key = event.key();
        if !is_arrow_key(&key) {
            return;
        }
        event.prevent_default();
        let at = offset.get_untracked();
        let current_zoom = effective_zoom.get_untracked();
        let moved = current_layout.arrow_offset(&key, at, current_zoom);
        if let Some(next) = moved {
            offset.set(next);
        }
    };
    let end_key_move = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if is_arrow_key(&key) {
            apply(CropStep::End);
        }
    };

    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[ROOT, &caller_classes])
    };
    let zoom_value = move || effective_zoom.get().to_string();
    let zoom_text = move || zoom_text_of(effective_zoom.get());
    let context = CropperContext {
        image,
        layout,
        offset,
        zoom: effective_zoom,
        description_id,
    };
    provide_context(context);

    view! {
        <div
            node_ref=container.node()
            class=classes
            on:mousedown=start_drag
            on:keydown=move_with_keys
            on:keyup=end_key_move
            on:wheel=zoom_with_wheel
            on:touchstart=touch_start
            on:touchmove=touch_move
            on:touchend=touch_end
            on:touchcancel=touch_end
            tabindex="0"
            role="application"
            aria-label="Interactive image cropper"
            aria-describedby=description_id.get_value()
            aria-valuemin=min_zoom.to_string()
            aria-valuemax=max_zoom.to_string()
            aria-valuenow=zoom_value
            aria-valuetext=zoom_text
            data-slot="cropper"
        >
            {children()}
        </div>
    }
}

/// What the cropper tells screen readers about its gestures, hidden from
/// sight.
#[component]
pub fn CropperDescription(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let context = expect_context::<CropperContext>();
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[DESCRIPTION, &caller_classes])
    };

    view! {
        <div id=context.description_id.get_value() class=classes data-slot="cropper-description">
            {DEFAULT_DESCRIPTION}
        </div>
    }
}

/// The image, at its offset and zoom under the crop area.
#[component]
pub fn CropperImage(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let context = expect_context::<CropperContext>();
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[IMAGE, &caller_classes])
    };
    let has_image = move || !context.image.with(String::is_empty);
    let style = move || {
        let current_layout = context.layout.get();
        let at = context.offset.get();
        let current_zoom = context.zoom.get();
        wrapper_style_of(current_layout.wrapper, at, current_zoom)
    };
    let source = move || context.image.get();

    view! {
        <Show when=has_image>
            <div style=style>
                <img
                    src=source
                    alt="Image being cropped"
                    draggable="false"
                    aria-hidden="true"
                    class=classes
                    data-slot="cropper-image"
                />
            </div>
        </Show>
    }
}

/// The crop area, centred in the cropper, with the mask around it.
#[component]
pub fn CropperCropArea(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    let context = expect_context::<CropperContext>();
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CROP_AREA, &caller_classes])
    };
    let has_crop_area = move || context.layout.with(CropperLayout::has_crop_area);
    let style = move || {
        let current_layout = context.layout.get();
        crop_area_style_of(current_layout.crop_area)
    };

    view! {
        <Show when=has_crop_area>
            <div style=style aria-hidden="true" class=classes data-slot="cropper-crop-area"></div>
        </Show>
    }
}
