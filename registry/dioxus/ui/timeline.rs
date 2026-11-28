//! A timeline of events, down the page or across it: each event's dot fills
//! once its step is reached, and so does the line that leads to it.

#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::{Orientation, cn};

const TIMELINE: &str = "group/timeline flex data-[orientation=horizontal]:w-full data-[orientation=horizontal]:flex-row data-[orientation=vertical]:flex-col";

const TIMELINE_CONTENT: &str = "text-muted-foreground text-[13px]";

const TIMELINE_DATE: &str = "mb-1 block text-xs font-medium tabular-nums text-muted-foreground group-data-[orientation=vertical]/timeline:max-sm:h-4";

/// `INDICATOR`, its lines joined.
const INDICATOR: &str = "border-foreground/15 bg-card absolute size-4 rounded-full border-2 transition-[background-color,border-color,color,scale] duration-200 ease-(--ease-out-strong) group-data-completed/timeline-item:border-primary group-data-completed/timeline-item:duration-300 group-data-[orientation=horizontal]/timeline:-top-6 group-data-[orientation=horizontal]/timeline:left-0 group-data-[orientation=horizontal]/timeline:-translate-y-1/2 group-data-[orientation=vertical]/timeline:top-0 group-data-[orientation=vertical]/timeline:-left-6 group-data-[orientation=vertical]/timeline:-translate-x-1/2";

const EMPTY_DOT: &str = "scale-75 group-data-completed/timeline-item:bg-primary group-data-completed/timeline-item:scale-100";

const TIMELINE_ITEM: &str = "group/timeline-item has-[+[data-completed]]:[&_[data-slot=timeline-separator]]:bg-primary relative flex flex-1 flex-col gap-0.5";

const TIMELINE_ITEM_ACROSS: &str = "group-data-[orientation=horizontal]/timeline:mt-8 group-data-[orientation=horizontal]/timeline:not-last:pe-8";

const TIMELINE_ITEM_DOWN: &str = "group-data-[orientation=vertical]/timeline:ms-8 group-data-[orientation=vertical]/timeline:not-last:pb-12";

const TIMELINE_SEPARATOR: &str = "bg-foreground/10 absolute self-start rounded-full transition-colors duration-300 group-last/timeline-item:hidden";

const TIMELINE_SEPARATOR_ACROSS: &str = "group-data-[orientation=horizontal]/timeline:-top-6 group-data-[orientation=horizontal]/timeline:h-0.5 group-data-[orientation=horizontal]/timeline:w-[calc(100%-1rem-0.25rem)] group-data-[orientation=horizontal]/timeline:translate-x-4.5 group-data-[orientation=horizontal]/timeline:-translate-y-1/2";

const TIMELINE_SEPARATOR_DOWN: &str = "group-data-[orientation=vertical]/timeline:-left-6 group-data-[orientation=vertical]/timeline:h-[calc(100%-1rem-0.25rem)] group-data-[orientation=vertical]/timeline:w-0.5 group-data-[orientation=vertical]/timeline:-translate-x-1/2 group-data-[orientation=vertical]/timeline:translate-y-4.5";

const TIMELINE_TITLE: &str = "text-foreground text-[13px] font-medium";

/// The classes of an indicator: a dot when it holds nothing, a frame for
/// its content otherwise.
fn dot_class_of(is_empty_dot: bool) -> &'static str {
    if is_empty_dot {
        return EMPTY_DOT;
    }
    ""
}

/// Whether the event at `step` is done once the timeline has reached
/// `active_step`.
fn is_completed_at(step: u32, active_step: u32) -> bool {
    step <= active_step
}

/// `data-completed={isCompleted || undefined}`.
fn completed_mark_of(is_completed: bool) -> Option<&'static str> {
    is_completed.then_some("true")
}

/// What a `Timeline` shares with its parts: the step it has reached, and a
/// way to move it.
#[derive(Clone, Copy)]
pub struct TimelineContext {
    pub active_step: Memo<u32>,
    pub set_active_step: Callback<u32>,
}

/// `useTimeline`: the timeline around the caller. It panics outside a
/// `Timeline`.
pub fn use_timeline() -> TimelineContext {
    let context = try_use_context::<TimelineContext>();
    context.expect("useTimeline must be used within a Timeline")
}

/// A timeline that has reached `value`, or `default_value` while its owner
/// leaves the step to it.
#[component]
pub fn Timeline(
    /// The step reached at first, when `value` is left out.
    #[props(default = 1)]
    default_value: u32,
    /// The step reached, when the owner keeps it.
    value: Option<u32>,
    on_value_change: Option<EventHandler<u32>>,
    #[props(default = Orientation::Vertical)] orientation: Orientation,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut internal_step = use_signal(|| default_value);
    let active_step = use_memo(use_reactive((&value,), move |(value,)| {
        let own = internal_step();
        value.unwrap_or(own)
    }));
    let is_controlled = value.is_some();
    let set_active_step = use_callback(move |step: u32| {
        if !is_controlled {
            internal_step.set(step);
        }
        if let Some(handler) = on_value_change {
            handler.call(step);
        }
    });
    use_context_provider(|| TimelineContext {
        active_step,
        set_active_step,
    });
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TIMELINE, &caller_classes]);

    rsx! {
        div {
            "data-slot": "timeline",
            "data-orientation": orientation.as_str(),
            class: classes,
            ..attributes,
            {children}
        }
    }
}

/// What an event says under its title.
#[component]
pub fn TimelineContent(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TIMELINE_CONTENT, &caller_classes]);

    rsx! {
        div { "data-slot": "timeline-content", class: classes, ..attributes, {children} }
    }
}

/// When an event happened, in a `time` element.
#[component]
pub fn TimelineDate(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TIMELINE_DATE, &caller_classes]);

    rsx! {
        time { "data-slot": "timeline-date", class: classes, ..attributes, {children} }
    }
}

/// The head of an event: its line, date, title and indicator.
#[component]
pub fn TimelineHeader(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[&caller_classes]);

    rsx! {
        div { "data-slot": "timeline-header", class: classes, ..attributes, {children} }
    }
}

/// Without children it is a dot: a neutral ring ahead, the brand fill
/// growing into place once its event is done. With children (an icon, an
/// avatar) it is a frame and the content decides its fill.
#[component]
pub fn TimelineIndicator(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let is_empty_dot = children.is_none();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[INDICATOR, dot_class_of(is_empty_dot), &caller_classes]);

    rsx! {
        div {
            "data-slot": "timeline-indicator",
            "aria-hidden": "true",
            class: classes,
            ..attributes,
            {children}
        }
    }
}

/// The event at `step`: done once the timeline reaches it.
#[component]
pub fn TimelineItem(
    step: u32,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let timeline = use_timeline();
    let active_step = (timeline.active_step)();
    let is_completed = is_completed_at(step, active_step);
    let completed_mark = completed_mark_of(is_completed);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        TIMELINE_ITEM,
        TIMELINE_ITEM_ACROSS,
        TIMELINE_ITEM_DOWN,
        &caller_classes,
    ]);

    rsx! {
        div {
            "data-slot": "timeline-item",
            "data-completed": completed_mark,
            class: classes,
            ..attributes,
            {children}
        }
    }
}

/// The line from an event to the next one, filled once the next one is
/// done.
#[component]
pub fn TimelineSeparator(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        TIMELINE_SEPARATOR,
        TIMELINE_SEPARATOR_ACROSS,
        TIMELINE_SEPARATOR_DOWN,
        &caller_classes,
    ]);

    rsx! {
        div {
            "data-slot": "timeline-separator",
            "aria-hidden": "true",
            class: classes,
            ..attributes,
        }
    }
}

/// An event's title.
#[component]
pub fn TimelineTitle(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TIMELINE_TITLE, &caller_classes]);

    rsx! {
        h3 { "data-slot": "timeline-title", class: classes, ..attributes, {children} }
    }
}
