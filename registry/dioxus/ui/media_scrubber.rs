#![allow(dead_code, reason = "a player uses only some of the parts")]

use std::rc::Rc;

use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::media_clock::{format_clock, spoken_clock_of};

const CAPTURE: &str = r#"
const point = document.elementFromPoint(__X__, __Y__);
const track = point?.closest('[role="slider"]');
try {
  track?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

const ARROW_STEP: f64 = 5_000.0;

const PAGE_STEP: f64 = 15_000.0;

const TRACK: &str = "group/scrubber text-primary focus-visible:ring-ring/25 relative flex h-5 w-full cursor-pointer touch-none items-center rounded-md outline-none select-none focus-visible:ring-[3px]";

const SEGMENTS: &str = "flex h-1 w-full gap-0.5 transition-transform duration-150 ease-(--ease-out-strong) group-hover/scrubber:scale-y-150 group-data-dragging/scrubber:scale-y-150 motion-reduce:transition-none";

const SEGMENT: &str = "bg-foreground/15 relative h-full overflow-hidden rounded-full";

const BUFFERED: &str = "bg-foreground/15 absolute inset-0 origin-left";

const PLAYED: &str = "absolute inset-0 origin-left bg-current";

const THUMB: &str = "hairline-ring ring-foreground/15 pointer-events-none absolute top-1/2 size-3 -translate-x-1/2 -translate-y-1/2 scale-75 rounded-full bg-white opacity-0 shadow-[0_1px_3px_rgb(0_0_0/0.18)] transition-[scale,opacity] duration-150 ease-(--ease-out-strong) group-hover/scrubber:scale-100 group-hover/scrubber:opacity-100 group-focus-visible/scrubber:scale-100 group-focus-visible/scrubber:opacity-100 group-data-dragging/scrubber:scale-110 group-data-dragging/scrubber:opacity-100 motion-reduce:transition-none";

const READOUT: &str = "pointer-events-none absolute bottom-full z-10 mb-1 flex -translate-x-1/2 flex-col items-center gap-1.5 transition-opacity duration-150 starting:opacity-0";

const READOUT_TEXT: &str = "bg-foreground text-background flex max-w-44 items-center gap-1.5 rounded-md px-1.5 py-0.5 text-xs font-medium whitespace-nowrap tabular-nums";

#[derive(Clone, Debug, PartialEq)]
pub struct Chapter {
    pub start: f64,
    pub title: String,
}

impl Chapter {
    pub fn new(start: f64, title: impl Into<String>) -> Self {
        Self {
            start,
            title: title.into(),
        }
    }
}

pub fn chapter_index_at(chapters: &[Chapter], position: f64) -> Option<usize> {
    chapters
        .iter()
        .rposition(|chapter| chapter.start <= position)
}

pub fn share_of(position: f64, duration: f64) -> f64 {
    if duration <= 0.0 {
        return 0.0;
    }
    let share = position / duration;
    share.clamp(0.0, 1.0)
}

pub fn seek_target_of(key: &str, position: f64, duration: f64) -> Option<f64> {
    let target = match key {
        "ArrowRight" | "ArrowUp" => position + ARROW_STEP,
        "ArrowLeft" | "ArrowDown" => position - ARROW_STEP,
        "PageUp" => position + PAGE_STEP,
        "PageDown" => position - PAGE_STEP,
        "Home" => 0.0,
        "End" => duration,
        _ => return None,
    };
    let bounded = target.min(duration).max(0.0);
    Some(bounded)
}

pub fn spoken_position_of(position: f64, duration: f64) -> String {
    let spoken_position = spoken_clock_of(position);
    let spoken_duration = spoken_clock_of(duration);
    format!("{spoken_position} of {spoken_duration}")
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct TrackBounds {
    left: f64,
    width: f64,
}

fn share_at(x: f64, bounds: TrackBounds) -> f64 {
    let offset = x - bounds.left;
    share_of(offset, bounds.width)
}

fn capture_pointer(event: &PointerEvent) {
    let point = event.client_coordinates();
    let pointer = event.pointer_id().to_string();
    let with_x = CAPTURE.replace("__X__", &point.x.to_string());
    let with_y = with_x.replace("__Y__", &point.y.to_string());
    let script = with_y.replace("__POINTER__", &pointer);
    let _ = document::eval(&script);
}

#[derive(Clone, Copy)]
pub struct Scrub {
    track: Signal<Option<Rc<MountedData>>>,
    bounds: Signal<Option<TrackBounds>>,
    is_held: Signal<bool>,
    hovered: Signal<Option<f64>>,
    on_share_change: Callback<f64>,
}

impl Scrub {
    pub fn is_dragging(self) -> bool {
        *self.is_held.read()
    }

    pub fn hovered_share(self) -> Option<f64> {
        *self.hovered.read()
    }

    pub fn mount(self, event: MountedEvent) {
        let mut track = self.track;
        track.set(Some(event.data()));
    }

    async fn measure(self) -> Option<TrackBounds> {
        let track = self.track.peek().clone();
        let rect = track?.get_client_rect().await.ok()?;
        let found = TrackBounds {
            left: rect.origin.x,
            width: rect.size.width,
        };
        let mut bounds = self.bounds;
        bounds.set(Some(found));
        Some(found)
    }

    pub fn enter(self, _event: PointerEvent) {
        spawn(async move {
            let _ = self.measure().await;
        });
    }

    pub fn press(self, event: PointerEvent) {
        let is_primary = event.trigger_button() == Some(MouseButton::Primary);
        if !is_primary {
            return;
        }
        capture_pointer(&event);
        let x = event.client_coordinates().x;
        let mut is_held = self.is_held;
        is_held.set(true);
        spawn(async move {
            let Some(bounds) = self.measure().await else {
                return;
            };
            self.on_share_change.call(share_at(x, bounds));
        });
    }

    pub fn follow(self, event: PointerEvent) {
        let bounds = *self.bounds.peek();
        let Some(bounds) = bounds else {
            return;
        };
        let x = event.client_coordinates().x;
        let share = share_at(x, bounds);
        let mut hovered = self.hovered;
        hovered.set(Some(share));
        let is_held = *self.is_held.peek();
        if is_held {
            self.on_share_change.call(share);
        }
    }

    pub fn release(self, _event: PointerEvent) {
        let mut is_held = self.is_held;
        is_held.set(false);
    }

    pub fn leave(self, _event: PointerEvent) {
        let mut hovered = self.hovered;
        hovered.set(None);
    }
}

pub fn use_scrub(on_share_change: Callback<f64>) -> Scrub {
    let track = use_signal(|| None);
    let bounds = use_signal(|| None);
    let is_held = use_signal(|| false);
    let hovered = use_signal(|| None);
    Scrub {
        track,
        bounds,
        is_held,
        hovered,
        on_share_change,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Span {
    start: f64,
    end: f64,
}

fn spans_of(chapters: &[Chapter], duration: f64) -> Vec<Span> {
    let later_starts = chapters.iter().skip(1).map(|chapter| chapter.start);
    let mut edges = vec![0.0];
    edges.extend(later_starts);
    edges.push(duration);
    edges
        .windows(2)
        .map(|pair| Span {
            start: pair[0],
            end: pair[1],
        })
        .collect()
}

fn span_style_of(span: Span) -> String {
    let length = span.end - span.start;
    format!("flex:{length} 1 0%")
}

fn fill_style_of(span: Span, position: f64) -> String {
    let inside = position - span.start;
    let share = share_of(inside, span.end - span.start);
    format!("transform:scaleX({share})")
}

fn left_style_of(share: f64) -> String {
    let percent = share * 100.0;
    format!("left:{percent}%")
}

fn readout_style_of(share: f64, is_wide: bool) -> String {
    let percent = share * 100.0;
    if is_wide {
        return format!("left:clamp(5.5rem,{percent}%,calc(100% - 5.5rem))");
    }
    format!("left:clamp(1.5rem,{percent}%,calc(100% - 1.5rem))")
}

fn chapter_title_at(chapters: &[Chapter], position: f64) -> Option<String> {
    let index = chapter_index_at(chapters, position)?;
    let chapter = chapters.get(index)?;
    Some(chapter.title.clone())
}

pub fn presence_mark_of(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

#[component]
pub fn MediaScrubber(
    position: f64,
    duration: f64,
    #[props(default)] buffered: f64,
    #[props(default)] chapters: Vec<Chapter>,
    on_seek: EventHandler<f64>,
    preview: Option<Callback<f64, Element>>,
    #[props(into, default = "Seek".to_string())] label: String,
    #[props(into)] class: Option<String>,
) -> Element {
    let seek_to_share = use_callback(move |share: f64| on_seek.call(share * duration));
    let scrub = use_scrub(seek_to_share);
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let Some(target) = seek_target_of(&key, position, duration) else {
            return;
        };
        event.prevent_default();
        event.stop_propagation();
        on_seek.call(target);
    };
    let spans = spans_of(&chapters, duration);
    let share = share_of(position, duration);
    let extra = class.unwrap_or_default();
    let classes = cn(&[TRACK, &extra]);
    let value_now = position.round();
    let has_preview = preview.is_some();
    let has_chapters = !chapters.is_empty();
    let is_readout_wide = has_preview || has_chapters;
    let is_dragging = scrub.is_dragging();
    rsx! {
        div {
            "data-slot": "media-scrubber",
            "data-dragging": presence_mark_of(is_dragging),
            role: "slider",
            tabindex: "0",
            "aria-label": label,
            "aria-valuemin": "0",
            "aria-valuemax": "{duration.round()}",
            "aria-valuenow": "{value_now}",
            "aria-valuetext": spoken_position_of(position, duration),
            class: classes,
            onmounted: move |event| scrub.mount(event),
            onpointerenter: move |event| scrub.enter(event),
            onpointerdown: move |event| scrub.press(event),
            onpointermove: move |event| scrub.follow(event),
            onpointerup: move |event| scrub.release(event),
            onpointercancel: move |event| scrub.release(event),
            onpointerleave: move |event| scrub.leave(event),
            onkeydown: press_key,
            span { class: SEGMENTS,
                for (index , span) in spans.into_iter().enumerate() {
                    span { key: "{index}", class: SEGMENT, style: span_style_of(span),
                        span { class: BUFFERED, style: fill_style_of(span, buffered) }
                        span { class: PLAYED, style: fill_style_of(span, position) }
                    }
                }
            }
            span { class: THUMB, style: left_style_of(share) }
            if let Some(hovered) = scrub.hovered_share() {
                span {
                    class: READOUT,
                    style: readout_style_of(hovered, is_readout_wide),
                    "aria-hidden": "true",
                    if let Some(preview) = preview {
                        {preview.call(hovered * duration)}
                    }
                    span { class: READOUT_TEXT,
                        if let Some(title) = chapter_title_at(&chapters, hovered * duration) {
                            span { class: "truncate", "{title}" }
                        }
                        {format_clock(hovered * duration)}
                    }
                }
            }
        }
    }
}
