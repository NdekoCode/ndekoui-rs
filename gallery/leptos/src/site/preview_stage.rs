//! The stage an item stands on, as `app/_site/preview-stage.tsx` sets it:
//! the item is centred on first paint, then its top edge is anchored, so an
//! item that grows or shrinks extends downwards instead of re-centring, and
//! nothing above the change moves. The anchor is only recomputed when the
//! stage changes width, because the layout of the whole row changes with it.
//!
//! Off screen, the stage holds the loops of its item
//! (`site/offscreen_pause.rs`). ndekoui's stage also stops the live clocks of
//! its item there, through the `ClockGate` of its live duration primitive,
//! which comes with that primitive.

use std::time::Duration;

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element, HtmlElement, ResizeObserver};

use super::offscreen_pause::{offscreen_attribute_of, use_offscreen_pause};

const STAGE: &str = "relative flex min-w-0 flex-col overflow-x-auto";

const CONTENT: &str = "flex w-full justify-center-safe";

/// A resize observer that stops watching when it is dropped.
struct ResizeWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn FnMut()>,
}

impl ResizeWatch {
    fn new(element: &Element, on_resize: impl FnMut() + 'static) -> Option<Self> {
        let on_resize = Closure::<dyn FnMut()>::new(on_resize);
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(element);
        Some(Self {
            observer,
            _on_resize: on_resize,
        })
    }

    fn stop(&self) {
        self.observer.disconnect();
    }
}

impl Drop for ResizeWatch {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Keeps `watch` until the effect that made it runs again or goes away. The
/// watch is then dropped, which stops it.
fn keep_for_effect(watch: ResizeWatch) -> StoredValue<ResizeWatch, LocalStorage> {
    StoredValue::new_local(watch)
}

fn stop_watch(kept: StoredValue<ResizeWatch, LocalStorage>) {
    let _ = kept.try_with_value(ResizeWatch::stop);
}

fn padding_top_of(element: &HtmlElement) -> f64 {
    let style = window().get_computed_style(element).ok().flatten();
    let Some(style) = style else {
        return 0.0;
    };
    let padding = style.get_property_value("padding-top").unwrap_or_default();
    let pixels = padding.trim_end_matches("px");
    pixels.parse().unwrap_or(0.0)
}

/// How far below the stage's padding the centred content sits.
fn top_offset_of(stage: &HtmlElement, content: &HtmlElement) -> f64 {
    let padding_top = padding_top_of(stage);
    let content_top = f64::from(content.offset_top());
    let offset = content_top - padding_top;
    offset.max(0.0)
}

fn stage_alignment_of(is_anchored: bool) -> &'static str {
    if is_anchored {
        return "justify-start";
    }
    "justify-center"
}

fn margin_top_of(top_offset: Option<f64>) -> Option<String> {
    let offset = top_offset?;
    Some(format!("{offset}px"))
}

/// Anchors the content where it sits while centred. It runs a frame after
/// the stage centres it again, once the page shows the centred layout.
fn anchor(stage_ref: NodeRef<Div>, content_ref: NodeRef<Div>, top_offset: RwSignal<Option<f64>>) {
    let is_anchored = top_offset.get_untracked().is_some();
    if is_anchored {
        return;
    }
    let Some(stage) = stage_ref.get_untracked() else {
        return;
    };
    let Some(content) = content_ref.get_untracked() else {
        return;
    };
    let offset = top_offset_of(&stage, &content);
    top_offset.set(Some(offset));
}

#[component]
pub fn PreviewStage(
    #[prop(optional, into)] class: String,
    /// A stage whose height follows the window centres again when the window
    /// changes its height.
    #[prop(optional)]
    recentres_on_height: bool,
    /// For this long after it appears, the stage centres its content again
    /// each time the content changes size.
    #[prop(optional)]
    settle_ms: u64,
    children: Children,
) -> impl IntoView {
    let stage_ref = NodeRef::<Div>::new();
    let content_ref = NodeRef::<Div>::new();
    let top_offset = RwSignal::new(None::<f64>);
    let is_in_view = use_offscreen_pause(stage_ref);

    Effect::new(move |_| {
        let is_anchored = top_offset.get().is_some();
        if is_anchored {
            return;
        }
        request_animation_frame(move || anchor(stage_ref, content_ref, top_offset));
    });

    Effect::new(move |_| {
        let Some(stage) = stage_ref.get() else {
            return;
        };
        let mut last_width = stage.client_width();
        let mut last_height = stage.client_height();
        let measured = stage.clone();
        let on_resize = move || {
            let width = measured.client_width();
            let height = measured.client_height();
            let has_width_changed = width != last_width;
            let has_height_changed = height != last_height;
            let should_follow_height = recentres_on_height && has_height_changed;
            last_width = width;
            last_height = height;
            let should_recentre = has_width_changed || should_follow_height;
            if !should_recentre {
                return;
            }
            top_offset.set(None);
        };
        let Some(watch) = ResizeWatch::new(&stage, on_resize) else {
            return;
        };
        keep_for_effect(watch);
    });

    Effect::new(move |_| {
        let is_settling = settle_ms > 0;
        if !is_settling {
            return;
        }
        let Some(content) = content_ref.get() else {
            return;
        };
        let recentre = move || top_offset.set(None);
        let Some(watch) = ResizeWatch::new(&content, recentre) else {
            return;
        };
        let kept = keep_for_effect(watch);
        let stop_watching = move || stop_watch(kept);
        let settle_time = Duration::from_millis(settle_ms);
        let timer = set_timeout_with_handle(stop_watching, settle_time).ok();
        on_cleanup(move || {
            if let Some(timer) = timer {
                timer.clear();
            }
        });
    });

    let stage_class = move || {
        let is_anchored = top_offset.get().is_some();
        let alignment = stage_alignment_of(is_anchored);
        cn(&[STAGE, alignment, &class])
    };
    let margin_top = move || margin_top_of(top_offset.get());
    let offscreen = move || offscreen_attribute_of(is_in_view.get());
    view! {
        <div node_ref=stage_ref data-offscreen=offscreen class=stage_class>
            <div node_ref=content_ref style:margin-top=margin_top class=CONTENT>
                {children()}
            </div>
        </div>
    }
}
