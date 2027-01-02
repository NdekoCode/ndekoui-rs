#![allow(dead_code, reason = "a player uses only some of the parts")]

use gpui::{BoxShadow, FontWeight, KeyDownEvent, Role, black, white};
use ndekoui_gpui::component;
use ndekoui_gpui::component::Key;
use ndekoui_gpui::keyboard::web_key;
use ndekoui_gpui::pointer_area::{PointerArea, PointerSpot, PointerStep, use_pointer_area};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::state::use_callback;

use crate::components::lib::media_clock::{format_clock, spoken_clock_of};

const ARROW_STEP: f64 = 5_000.0;

const PAGE_STEP: f64 = 15_000.0;

const GROUP: &str = "scrubber";

const DRAGGING: &str = "dragging";

const NARROW_READOUT: f64 = 24.0;

const WIDE_READOUT: f64 = 88.0;

fn track() -> Look {
    let theme = theme();
    Look::new()
        .group(GROUP)
        .relative()
        .flex()
        .h(px(20.0))
        .w_full()
        .cursor_pointer()
        .items_center()
        .rounded(theme.radius_md)
        .text_color(theme.primary)
        .select_none()
        .focus_visible(|look| look.ring(px(3.0), theme.ring.opacity(0.25)))
}

fn segments_row() -> Look {
    Look::new()
        .flex()
        .h(px(4.0))
        .w_full()
        .gap(px(2.0))
        .transition(Moves::MOVE, 150, Curve::OutStrong)
        .group_hover(GROUP, |look| look.scale_y(1.5))
        .group_data(GROUP, DRAGGING, |look| look.scale_y(1.5))
        .motion_reduce(|look| look.no_transition())
}

fn thumb() -> Look {
    let theme = theme();
    let shadow = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.18));
    Look::new()
        .absolute()
        .top(relative(0.5))
        .size(px(12.0))
        .translate(relative(-0.5), relative(-0.5))
        .scale(0.75)
        .rounded_full()
        .bg(white())
        .opacity(0.0)
        .ring(theme.hairline, theme.foreground.opacity(0.15))
        .shadow_css(&[shadow.blur_radius(px(3.0))])
        .transition(Moves::MOVE | Moves::OPACITY, 150, Curve::OutStrong)
        .group_hover(GROUP, |look| look.scale(1.0).opacity(1.0))
        .group_focus_visible(GROUP, |look| look.scale(1.0).opacity(1.0))
        .group_data(GROUP, DRAGGING, |look| look.scale(1.1).opacity(1.0))
        .motion_reduce(|look| look.no_transition())
}

fn readout() -> Look {
    Look::new()
        .absolute()
        .bottom(relative(1.0))
        .z(10)
        .mb(px(4.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(6.0))
        .translate_x(relative(-0.5))
        .transition(Moves::OPACITY, 150, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn readout_text() -> Look {
    let theme = theme();
    Look::new()
        .flex()
        .max_w(px(176.0))
        .items_center()
        .gap(px(6.0))
        .rounded(theme.radius_md)
        .bg(theme.foreground)
        .px(px(6.0))
        .py(px(2.0))
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .text_color(theme.background)
        .tabular()
}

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

/// The key is named as on the web: `ArrowRight`, `PageUp`.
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

#[derive(Clone, Copy, PartialEq)]
struct Hovered {
    share: f64,
    width: f64,
}

/// Follows the pointer along a track: hovered, pressed, then dragged even out of it.
#[derive(Clone)]
pub struct Scrub {
    area: PointerArea,
    hovered: Signal<Option<Hovered>>,
    on_share_change: Callback<f64>,
}

impl Scrub {
    pub fn is_dragging(&self) -> bool {
        self.area.is_held()
    }

    pub fn hovered_share(&self) -> Option<f64> {
        let hovered = self.hovered.get()?;
        Some(hovered.share)
    }

    /// Goes in the track, as one of its children.
    pub fn layer(&self) -> impl IntoElement + use<> {
        let scrub = self.clone();
        self.area.layer(move |step, spot| scrub.receive(step, spot))
    }

    fn receive(&self, step: PointerStep, spot: PointerSpot) {
        let share = spot.share_x();
        let hovered = Hovered {
            share,
            width: spot.width(),
        };
        match step {
            PointerStep::Hover => self.hovered.set(Some(hovered)),
            PointerStep::Press | PointerStep::Drag => {
                self.hovered.set(Some(hovered));
                self.on_share_change.call(share);
            }
            PointerStep::Leave => self.hovered.set(None),
            PointerStep::Release => {}
        }
    }
}

#[track_caller]
pub fn use_scrub(window: &mut Window, cx: &mut App, on_share_change: Callback<f64>) -> Scrub {
    let area = use_pointer_area(window, cx);
    let hovered = use_signal(window, cx, || None);
    Scrub {
        area,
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

fn segment_look(span: Span) -> Look {
    let length = span.end - span.start;
    let mut look = Look::new()
        .relative()
        .h_full()
        .overflow_hidden()
        .rounded_full()
        .bg(theme().foreground.opacity(0.15))
        .flex_basis(relative(0.0));
    look.style().flex_grow = Some(length as f32);
    look
}

/// The clip of a box is square, so the bar rounds the ends that touch those of its segment.
fn fill_look(span: Span, position: f64) -> Look {
    let inside = position - span.start;
    let share = share_of(inside, span.end - span.start);
    let bar = Look::new()
        .absolute()
        .top_0()
        .left_0()
        .h_full()
        .w(relative(share as f32));
    let is_full = share >= 1.0;
    if is_full {
        return bar.rounded_full();
    }
    bar.rounded_l_full()
}

fn segment_view(span: Span, buffered: f64, position: f64) -> impl IntoElement {
    let theme = theme();
    let buffered_look = fill_look(span, buffered).bg(theme.foreground.opacity(0.15));
    let played_look = fill_look(span, position).using(|look, vars| look.bg(vars.current()));
    div()
        .look(segment_look(span))
        .child(div().look(buffered_look))
        .child(div().look(played_look))
}

fn readout_left_of(hovered: Hovered, is_wide: bool) -> f64 {
    let mut margin = NARROW_READOUT;
    if is_wide {
        margin = WIDE_READOUT;
    }
    let left = hovered.share * hovered.width;
    let furthest = hovered.width - margin;
    left.min(furthest).max(margin)
}

fn chapter_title_at(chapters: &[Chapter], position: f64) -> Option<String> {
    let index = chapter_index_at(chapters, position)?;
    let chapter = chapters.get(index)?;
    Some(chapter.title.clone())
}

pub fn presence_mark_of(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

pub struct MediaScrubber {
    key: Key,
    position: f64,
    duration: f64,
    buffered: f64,
    chapters: Vec<Chapter>,
    on_seek: Option<EventHandler<f64>>,
    preview: Option<Callback<f64, AnyElement>>,
    label: SharedString,
    look: Look,
}

component!(MediaScrubber);
ndekoui_gpui::default_new!(MediaScrubber);

impl MediaScrubber {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            position: 0.0,
            duration: 0.0,
            buffered: 0.0,
            chapters: Vec::new(),
            on_seek: None,
            preview: None,
            label: SharedString::new_static("Seek"),
            look: Look::new(),
        }
    }

    pub fn position(mut self, position: f64) -> Self {
        self.position = position;
        self
    }

    pub fn duration(mut self, duration: f64) -> Self {
        self.duration = duration;
        self
    }

    pub fn buffered(mut self, buffered: f64) -> Self {
        self.buffered = buffered;
        self
    }

    pub fn chapters(mut self, chapters: Vec<Chapter>) -> Self {
        self.chapters = chapters;
        self
    }

    pub fn on_seek(mut self, on_seek: impl Fn(f64) + 'static) -> Self {
        self.on_seek = Some(EventHandler::new(on_seek));
        self
    }

    pub fn preview(mut self, preview: impl Fn(f64) -> AnyElement + 'static) -> Self {
        self.preview = Some(Callback::new(preview));
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl MediaScrubber {
    fn readout_view(&self, hovered: Hovered) -> impl IntoElement + use<> {
        let position = hovered.share * self.duration;
        let has_chapters = !self.chapters.is_empty();
        let is_wide = self.preview.is_some() || has_chapters;
        let left = readout_left_of(hovered, is_wide);
        let title = chapter_title_at(&self.chapters, position);
        let title = title.map(|title| div().truncate().child(title));
        let text = div()
            .look(readout_text())
            .children(title)
            .child(format_clock(position));
        let preview = self.preview.as_ref();
        let preview = preview.map(|preview| preview.call(position));
        div()
            .look(readout().left(px(left as f32)))
            .children(preview)
            .child(text)
    }
}

impl RenderOnce for MediaScrubber {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let position = self.position;
        let duration = self.duration;
        let buffered = self.buffered;
        let on_seek = self.on_seek.clone();
        let seek = use_callback(window, cx, move |target: f64| {
            if let Some(handler) = &on_seek {
                handler.call(target);
            }
        });
        let share_seek = seek.clone();
        let seek_to_share = use_callback(window, cx, move |share: f64| {
            share_seek.call(share * duration);
        });
        let scrub = use_scrub(window, cx, seek_to_share);
        let press_key = move |event: &KeyDownEvent, _: &mut Window, cx: &mut App| {
            let key = web_key(&event.keystroke);
            let Some(target) = seek_target_of(&key, position, duration) else {
                return;
            };
            cx.stop_propagation();
            seek.call(target);
        };
        let spans = spans_of(&self.chapters, duration);
        let segments = spans
            .into_iter()
            .map(|span| segment_view(span, buffered, position));
        let share = share_of(position, duration) as f32;
        let hovered = scrub.hovered.get();
        let readout = hovered.map(|hovered| self.readout_view(hovered));
        div()
            .id("media-scrubber")
            .role(Role::Slider)
            .aria_label(self.label.clone())
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(duration.round())
            .aria_numeric_value(position.round())
            .aria_value(spoken_position_of(position, duration))
            .focusable()
            .tab_index(0)
            .on_key_down(press_key)
            .look(cn([track(), self.look]))
            .data(DRAGGING, scrub.is_dragging())
            .child(div().look(segments_row()).children(segments))
            .child(div().look(thumb().left(relative(share))))
            .child(scrub.layer())
            .children(readout)
    }
}
