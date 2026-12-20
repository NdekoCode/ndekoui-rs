use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::js_sys::Array;
use leptos::web_sys::{
    AddEventListenerOptions, Element, Event, HtmlDivElement, ResizeObserver, ResizeObserverEntry,
    WheelEvent,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use super::canvas_frame::{
    flow_size_of, home_view_of, insets_of, is_on_background, reveal_shift_of, write_view,
};
use super::layout::{Box, FlowLayout, Point};
use super::viewport::{
    Size, View, ViewStore, clamped_to, create_view_store, fit_of, stepped_zoom, zoomed_around,
};

/// A press that moved less than this was a click on the empty canvas, not a drag.
const DRAG_SLACK_PX: f64 = 4.0;

const WHEEL_ZOOM_RATE: f64 = 0.0015;

#[derive(Clone, Copy)]
struct Drag {
    pointer_id: i32,
    start_x: f64,
    start_y: f64,
    view: View,
    has_moved: bool,
}

/// Pan and zoom of the canvas: one transform on the plane, written straight to the element. A drag
/// on the empty canvas pans, Ctrl or Cmd with the wheel zooms round the pointer, and the view keeps
/// its opening position through a change of size for as long as nothing has moved it.
#[derive(Clone, Copy)]
pub struct Viewport {
    pub frame_ref: NodeRef<Div>,
    pub plane_ref: NodeRef<Div>,
    pub grid_ref: NodeRef<Div>,
    pub store: ViewStore,
    layout: Signal<FlowLayout>,
    frame_size: StoredValue<Size>,
    is_at_home: StoredValue<bool>,
    follows_run: StoredValue<bool>,
    drag: StoredValue<Option<Drag>>,
    should_reduce_motion: Signal<bool>,
    on_background_press: Callback<()>,
}

impl Viewport {
    fn move_to(self, view: View) {
        if self.should_reduce_motion.get_untracked() {
            self.store.jump(view);
            return;
        }
        self.store.glide(view);
    }

    fn flow_size(self) -> Size {
        self.layout.with_untracked(flow_size_of)
    }

    /// Once a person moves the view it is theirs: it stops following the run and stays where they put it.
    fn take_over(self) {
        self.is_at_home.set_value(false);
        self.follows_run.set_value(false);
    }

    fn kept_in_frame(self, view: View) -> View {
        let flow = self.flow_size();
        clamped_to(view, self.frame_size.get_value(), flow)
    }

    pub fn zoom_by(self, direction: i8) {
        let size = self.frame_size.get_value();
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
        let Some(frame) = self.frame_ref.get_untracked() else {
            return;
        };
        let insets = insets_of(&frame);
        let flow = self.flow_size();
        let fitted = fit_of(self.frame_size.get_value(), flow, insets);
        self.take_over();
        self.move_to(fitted);
    }

    pub fn go_home(self) {
        self.is_at_home.set_value(true);
        self.follows_run.set_value(true);
        let size = self.frame_size.get_value();
        let Some(frame) = self.frame_ref.get_untracked() else {
            return;
        };
        if size.width == 0.0 {
            return;
        }
        let home = self
            .layout
            .with_untracked(|layout| home_view_of(&frame, size, layout));
        self.move_to(home);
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

    pub fn reveal(self, step_box: &Box) {
        let size = self.frame_size.get_value();
        let Some(frame) = self.frame_ref.get_untracked() else {
            return;
        };
        if size.width == 0.0 {
            return;
        }
        let current = self.store.rest();
        let Some(shift) = reveal_shift_of(&frame, size, current, step_box) else {
            return;
        };
        let moved = View {
            x: current.x + shift.x,
            y: current.y + shift.y,
            zoom: current.zoom,
        };
        let kept = self.kept_in_frame(moved);
        self.is_at_home.set_value(false);
        self.move_to(kept);
    }

    pub fn follow(self, step_box: &Box) {
        if self.follows_run.get_value() {
            self.reveal(step_box);
        }
    }

    pub fn start_following(self) {
        self.follows_run.set_value(true);
    }

    pub fn frame_size_of(self) -> Size {
        self.frame_size.get_value()
    }

    pub fn start_pan(self, event: &ev::PointerEvent) {
        let is_main_button = event.button() == 0;
        let current_target = event.current_target();
        let frame = current_target.and_then(|target| target.dyn_into::<Element>().ok());
        let Some(frame) = frame else {
            return;
        };
        let is_on_canvas = is_on_background(&frame, event.target());
        if !is_main_button || !is_on_canvas {
            return;
        }
        let _ = frame.set_pointer_capture(event.pointer_id());
        self.drag.set_value(Some(Drag {
            pointer_id: event.pointer_id(),
            start_x: f64::from(event.client_x()),
            start_y: f64::from(event.client_y()),
            view: self.store.rest(),
            has_moved: false,
        }));
    }

    pub fn pan(self, event: &ev::PointerEvent) {
        let Some(current) = self.drag.get_value() else {
            return;
        };
        if current.pointer_id != event.pointer_id() {
            return;
        }
        let offset_x = f64::from(event.client_x()) - current.start_x;
        let offset_y = f64::from(event.client_y()) - current.start_y;
        let distance = offset_x.hypot(offset_y);
        let is_still = !current.has_moved && distance < DRAG_SLACK_PX;
        if is_still {
            return;
        }
        let moved = Drag {
            has_moved: true,
            ..current
        };
        self.drag.set_value(Some(moved));
        self.show(View {
            x: current.view.x + offset_x,
            y: current.view.y + offset_y,
            zoom: current.view.zoom,
        });
    }

    pub fn end_pan(self, event: &ev::PointerEvent) {
        let Some(current) = self.drag.get_value() else {
            return;
        };
        if current.pointer_id != event.pointer_id() {
            return;
        }
        self.drag.set_value(None);
        if !current.has_moved {
            self.on_background_press.run(());
        }
    }

    pub fn cancel_pan(self) {
        self.drag.set_value(None);
    }

    /// A new size keeps the opening view for as long as nothing has moved it, else keeps the view in the frame.
    fn take_size(self, frame: &HtmlDivElement, size: Size) {
        self.frame_size.set_value(size);
        if self.is_at_home.get_value() {
            let home = self
                .layout
                .with_untracked(|layout| home_view_of(frame, size, layout));
            self.store.jump(home);
        } else {
            let flow = self.flow_size();
            let kept = clamped_to(self.store.rest(), size, flow);
            self.store.jump(kept);
        }
        let _ = frame.set_attribute("data-ready", "true");
    }

    fn take_wheel(self, frame: &HtmlDivElement, event: &WheelEvent, on_wheel_zoom: Callback<()>) {
        let is_zoom_gesture = event.ctrl_key() || event.meta_key();
        if !is_zoom_gesture {
            return;
        }
        event.prevent_default();
        let bounds = frame.get_bounding_client_rect();
        let anchor = Point {
            x: f64::from(event.client_x()) - bounds.left(),
            y: f64::from(event.client_y()) - bounds.top(),
        };
        let current = self.store.rest();
        let exponent = -event.delta_y() * WHEEL_ZOOM_RATE;
        let zoom = current.zoom * exponent.exp();
        let zoomed = zoomed_around(current, zoom, anchor);
        let flow = self.flow_size();
        let kept = clamped_to(zoomed, self.frame_size.get_value(), flow);
        self.take_over();
        self.store.jump(kept);
        on_wheel_zoom.run(());
    }
}

fn size_of_entries(entries: &Array) -> Option<Size> {
    let first = entries.get(0);
    let entry = first.dyn_into::<ResizeObserverEntry>().ok()?;
    let rect = entry.content_rect();
    Some(Size {
        width: rect.width(),
        height: rect.height(),
    })
}

/// The frame's resize observer and its wheel listener, which stop when dropped.
struct FrameWatch {
    frame: HtmlDivElement,
    observer: ResizeObserver,
    _on_resize: Closure<dyn FnMut(Array)>,
    on_wheel: Closure<dyn FnMut(Event)>,
}

impl FrameWatch {
    fn start(
        frame: HtmlDivElement,
        viewport: Viewport,
        on_wheel_zoom: Callback<()>,
    ) -> Option<Self> {
        let resized = frame.clone();
        let on_resize = Closure::<dyn FnMut(Array)>::new(move |entries: Array| {
            let Some(size) = size_of_entries(&entries) else {
                return;
            };
            viewport.take_size(&resized, size);
        });
        let wheeled = frame.clone();
        let on_wheel = Closure::<dyn FnMut(Event)>::new(move |event: Event| {
            let Some(wheel) = event.dyn_ref::<WheelEvent>() else {
                return;
            };
            viewport.take_wheel(&wheeled, wheel, on_wheel_zoom);
        });
        let observer = ResizeObserver::new(on_resize.as_ref().unchecked_ref()).ok()?;
        observer.observe(&frame);
        let options = AddEventListenerOptions::new();
        options.set_passive(false);
        let wheel_callback = on_wheel.as_ref().unchecked_ref();
        let _ = frame.add_event_listener_with_callback_and_add_event_listener_options(
            "wheel",
            wheel_callback,
            &options,
        );
        let watch = Self {
            frame,
            observer,
            _on_resize: on_resize,
            on_wheel,
        };
        Some(watch)
    }
}

impl Drop for FrameWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
        let wheel_callback = self.on_wheel.as_ref().unchecked_ref();
        let _ = self
            .frame
            .remove_event_listener_with_callback("wheel", wheel_callback);
    }
}

fn written(viewport: Viewport) {
    let view = viewport.store.get();
    let plane = viewport.plane_ref.get_untracked();
    let grid = viewport.grid_ref.get_untracked();
    write_view(view, plane.as_deref(), grid.as_deref());
}

/// `on_wheel_zoom` hears the one gesture a demonstration cannot see by itself: a wheel is neither a
/// press nor a key.
pub fn use_viewport(
    layout: Signal<FlowLayout>,
    on_background_press: Callback<()>,
    on_wheel_zoom: Callback<()>,
) -> Viewport {
    let viewport = Viewport {
        frame_ref: NodeRef::new(),
        plane_ref: NodeRef::new(),
        grid_ref: NodeRef::new(),
        store: create_view_store(),
        layout,
        frame_size: StoredValue::new(Size {
            width: 0.0,
            height: 0.0,
        }),
        is_at_home: StoredValue::new(true),
        follows_run: StoredValue::new(true),
        drag: StoredValue::new(None),
        should_reduce_motion: use_prefers_reduced_motion(),
        on_background_press,
    };
    let store = viewport.store;
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        viewport.plane_ref.track();
        viewport.grid_ref.track();
        written(viewport);
        let unsubscribe = store.subscribe(move || written(viewport));
        on_cleanup(move || {
            unsubscribe();
            store.stop();
        });
    });
    let watch = StoredValue::new_local(None::<FrameWatch>);
    Effect::new(move |_| {
        let Some(frame) = viewport.frame_ref.get() else {
            return;
        };
        let started = FrameWatch::start(frame, viewport, on_wheel_zoom);
        // Setting the new watch drops the last one, which stops it.
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
    let home_key =
        Memo::new(move |_| layout.with(|layout| (layout.width, layout.height, layout.trunk_x)));
    Effect::new(move |_| {
        home_key.track();
        viewport.should_reduce_motion.track();
        let size = viewport.frame_size.get_value();
        let is_measured = size.width > 0.0;
        let can_go_home = is_measured && viewport.is_at_home.get_value();
        let Some(frame) = viewport.frame_ref.get_untracked() else {
            return;
        };
        if !can_go_home {
            return;
        }
        let home = layout.with_untracked(|layout| home_view_of(&frame, size, layout));
        viewport.move_to(home);
    });
    viewport
}

/// The zoom as a whole percentage. Only the text that shows it reads this, so a drag draws nothing else again.
pub fn use_zoom_percent(store: ViewStore) -> Signal<u32> {
    let percent = RwSignal::new(100_u32);
    let read = move || {
        let view = store.rest();
        let rounded = (view.zoom * 100.0).round() as u32;
        if percent.get_untracked() != rounded {
            percent.set(rounded);
        }
    };
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        read();
        let unsubscribe = store.subscribe(read);
        on_cleanup(unsubscribe);
    });
    percent.into()
}
