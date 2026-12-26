#![allow(dead_code, reason = "a player uses only some of the parts")]

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use ndekoui_leptos::cn;

use crate::components::lib::media_clock::{format_clock, spoken_clock_of};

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

fn track_of(event: &ev::PointerEvent) -> Option<Element> {
    let target = event.current_target()?;
    target.dyn_into::<Element>().ok()
}

fn share_at(event: &ev::PointerEvent) -> Option<f64> {
    let track = track_of(event)?;
    let bounds = track.get_bounding_client_rect();
    let offset = f64::from(event.client_x()) - bounds.left();
    let share = share_of(offset, bounds.width());
    Some(share)
}

#[derive(Clone, Copy)]
pub struct Scrub {
    is_held: RwSignal<bool>,
    hovered: RwSignal<Option<f64>>,
    on_share_change: Callback<f64>,
}

impl Scrub {
    pub fn is_dragging(self) -> bool {
        self.is_held.get()
    }

    pub fn hovered_share(self) -> Option<f64> {
        self.hovered.get()
    }

    pub fn press(self, event: &ev::PointerEvent) {
        let is_primary = event.button() == 0;
        if !is_primary {
            return;
        }
        if let Some(track) = track_of(event) {
            let _ = track.set_pointer_capture(event.pointer_id());
        }
        self.is_held.set(true);
        if let Some(share) = share_at(event) {
            self.on_share_change.run(share);
        }
    }

    pub fn follow(self, event: &ev::PointerEvent) {
        let Some(share) = share_at(event) else {
            return;
        };
        self.hovered.set(Some(share));
        if self.is_held.get_untracked() {
            self.on_share_change.run(share);
        }
    }

    pub fn release(self, _event: &ev::PointerEvent) {
        self.is_held.set(false);
    }

    pub fn leave(self, _event: &ev::PointerEvent) {
        self.hovered.set(None);
    }
}

pub fn use_scrub(on_share_change: Callback<f64>) -> Scrub {
    Scrub {
        is_held: RwSignal::new(false),
        hovered: RwSignal::new(None),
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
    #[prop(into)] position: Signal<f64>,
    #[prop(into)] duration: Signal<f64>,
    #[prop(into, optional)] buffered: Signal<f64>,
    #[prop(into, optional)] chapters: Signal<Vec<Chapter>>,
    #[prop(into)] on_seek: Callback<f64>,
    #[prop(into, optional)] preview: Option<Callback<f64, AnyView>>,
    #[prop(into, default = "Seek".into())] label: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let seek_to_share = Callback::new(move |share: f64| {
        let target = share * duration.get_untracked();
        on_seek.run(target);
    });
    let scrub = use_scrub(seek_to_share);
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let target = seek_target_of(&key, position.get_untracked(), duration.get_untracked());
        let Some(target) = target else {
            return;
        };
        event.prevent_default();
        event.stop_propagation();
        on_seek.run(target);
    };
    let spans = Memo::new(move |_| {
        let duration = duration.get();
        chapters.with(|chapters| spans_of(chapters, duration))
    });
    let classes = move || {
        let extra = class.get().unwrap_or_default();
        cn(&[TRACK, &extra])
    };
    let has_preview = preview.is_some();
    let segment = move |span: Span| {
        view! {
            <span class=SEGMENT style=span_style_of(span)>
                <span class=BUFFERED style=move || fill_style_of(span, buffered.get())></span>
                <span class=PLAYED style=move || fill_style_of(span, position.get())></span>
            </span>
        }
    };
    let segments = move || spans.get().into_iter().map(segment).collect_view();
    let hovered_position = move || {
        let share = scrub.hovered_share().unwrap_or_default();
        share * duration.get()
    };
    let hovered_title = move || {
        let position = hovered_position();
        let title = chapters.with(|chapters| chapter_title_at(chapters, position));
        title.map(|title| view! { <span class="truncate">{title}</span> })
    };
    let readout_style = move || {
        let share = scrub.hovered_share().unwrap_or_default();
        let has_chapters = chapters.with(|chapters| !chapters.is_empty());
        let is_wide = has_preview || has_chapters;
        readout_style_of(share, is_wide)
    };
    let is_hovered = Memo::new(move |_| scrub.hovered_share().is_some());
    let thumb_style = move || {
        let share = share_of(position.get(), duration.get());
        left_style_of(share)
    };
    view! {
        <div
            data-slot="media-scrubber"
            data-dragging=move || presence_mark_of(scrub.is_dragging())
            role="slider"
            tabindex="0"
            aria-label=move || label.get()
            aria-valuemin="0"
            aria-valuemax=move || duration.get().round().to_string()
            aria-valuenow=move || position.get().round().to_string()
            aria-valuetext=move || spoken_position_of(position.get(), duration.get())
            class=classes
            on:pointerdown=move |event| scrub.press(&event)
            on:pointermove=move |event| scrub.follow(&event)
            on:pointerup=move |event| scrub.release(&event)
            on:pointercancel=move |event| scrub.release(&event)
            on:pointerleave=move |event| scrub.leave(&event)
            on:keydown=press_key
        >
            <span class=SEGMENTS>{segments}</span>
            <span class=THUMB style=thumb_style></span>
            <Show when=move || is_hovered.get()>
                <span class=READOUT style=readout_style aria-hidden="true">
                    {move || preview.map(|preview| preview.run(hovered_position()))}
                    <span class=READOUT_TEXT>
                        {hovered_title} {move || format_clock(hovered_position())}
                    </span>
                </span>
            </Show>
        </div>
    }
}
