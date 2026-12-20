use std::cmp::Ordering;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    Icon, IconProps, Link2Icon, MailIcon, MousePointerClickIcon, SearchIcon, Share2Icon,
};
use ndekoui_dioxus::motion::{Transition, use_layout_slide};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use self::parts::chart_card::ChartCard;
use self::parts::corners::{
    ROUNDED_ENDS, ROUNDED_LEFT, ROUNDED_RIGHT, ROUNDED_TOP, corners_style_of,
};
use self::parts::data_table::{DataRow, DataTable};
use self::parts::format::{format_count, js_number, px_of};
use self::parts::scale::percent_of;
use self::parts::use_chart_demo::use_chart_demo;
use self::parts::wrapping_roll::WrappingRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::demonstration::hold;
use crate::components::motion_presets::{EASE_IN_OUT_STRONG, INSTANT};
use crate::components::segments::{Segment, Segments};

/// The same sources read three ways: a ranked list, bars side by side, or how each one changed.
#[derive(Clone, Copy, Debug, PartialEq)]
enum ShiftView {
    List,
    Bars,
    Change,
}

struct ShiftSource {
    id: &'static str,
    name: &'static str,
    icon: Icon,
    value: f64,
    /// The change against the period before, as a whole percentage. Below zero when it fell.
    change: f64,
}

/// Where each element of a source sits in one view.
struct ViewClasses {
    list: &'static str,
    item: &'static str,
    icon: &'static str,
    name: &'static str,
    value: &'static str,
    change: &'static str,
    bar: &'static str,
    /// The line a change is measured from. Only the change view draws it.
    zero: &'static str,
}

/// The largest value, and the largest change whichever way it went.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bounds {
    value: f64,
    change: f64,
}

/// The view in two lines: what leads, then the figure behind it.
#[derive(Clone, Debug, PartialEq)]
struct Reading {
    headline: String,
    detail: String,
}

/// The height of the tallest bar when the sources stand side by side.
const BAR_AREA_PX: f64 = 116.0;

const GLIDE: Transition = Transition::tween(0.42, EASE_IN_OUT_STRONG);

const TITLE: &str = "Where visitors come from";

const NOTE: &str = "Illustrative";

/// What the values count, in the plural, and the period they cover.
const UNIT: &str = "visits";

const PERIOD: &str = "this week";

const ICON: &str = "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md";

const FIGURE: &str = "tabular-nums transition-colors duration-200";

/// One set of elements, three places for each of them. A view only says where an element sits, so
/// switching view moves what is already there instead of drawing it again.
static LIST_CLASSES: ViewClasses = ViewClasses {
    list: "flex flex-col",
    item: "grid grid-cols-[auto_minmax(0,1fr)_auto_2.5rem] items-center gap-x-2 gap-y-1 py-1.5 @xs:grid-cols-[auto_minmax(0,1fr)_auto_3rem] @xs:gap-x-3",
    icon: "row-span-2",
    name: "col-start-2 row-start-1 truncate text-[13px]",
    value: "col-start-3 row-start-1 text-[13px] font-medium",
    change: "text-muted-foreground col-start-4 row-start-1 justify-self-end text-xs",
    bar: "col-start-2 col-end-5 row-start-2 h-1 justify-self-start",
    zero: "hidden",
};

static BARS_CLASSES: ViewClasses = ViewClasses {
    list: "grid items-end gap-1.5",
    item: "flex min-w-0 flex-col items-center gap-1.5",
    icon: "order-3",
    name: "sr-only order-4 text-center text-[11px] @sm:not-sr-only @sm:w-full @sm:truncate",
    value: "order-1 text-xs font-medium @sm:text-[13px]",
    change: "text-muted-foreground order-5 text-[11px]",
    bar: "order-2 w-6 max-w-full",
    zero: "hidden",
};

static CHANGE_CLASSES: ViewClasses = ViewClasses {
    list: "flex flex-col",
    item: "grid grid-cols-[auto_4.5rem_minmax(0,1fr)_2.5rem] items-center gap-x-2 py-1.5 @xs:grid-cols-[auto_5.5rem_minmax(0,1fr)_3rem] @xs:gap-x-3",
    icon: "row-span-2",
    name: "col-start-2 row-start-1 truncate text-[13px]",
    value: "text-muted-foreground col-start-2 row-start-2 text-[11px]",
    change: "col-start-4 row-span-2 row-start-1 justify-self-end text-[13px] font-medium",
    bar: "col-start-3 row-span-2 row-start-1 h-3 justify-self-start",
    zero: "bg-foreground/20 col-start-3 row-span-2 row-start-1 h-full w-px justify-self-center",
};

static SOURCES: [ShiftSource; 5] = [
    ShiftSource {
        id: "search",
        name: "Search",
        icon: SearchIcon,
        value: 4212.0,
        change: 12.0,
    },
    ShiftSource {
        id: "direct",
        name: "Direct",
        icon: MousePointerClickIcon,
        value: 2870.0,
        change: 3.0,
    },
    ShiftSource {
        id: "referral",
        name: "Referral",
        icon: Link2Icon,
        value: 1640.0,
        change: -4.0,
    },
    ShiftSource {
        id: "social",
        name: "Social",
        icon: Share2Icon,
        value: 1105.0,
        change: -9.0,
    },
    ShiftSource {
        id: "newsletter",
        name: "Newsletter",
        icon: MailIcon,
        value: 760.0,
        change: 31.0,
    },
];

fn glide_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    GLIDE
}

fn classes_of(view: ShiftView) -> &'static ViewClasses {
    match view {
        ShiftView::List => &LIST_CLASSES,
        ShiftView::Bars => &BARS_CLASSES,
        ShiftView::Change => &CHANGE_CLASSES,
    }
}

fn view_id_of(view: ShiftView) -> &'static str {
    match view {
        ShiftView::List => "list",
        ShiftView::Bars => "bars",
        ShiftView::Change => "change",
    }
}

fn view_of(id: &str) -> ShiftView {
    match id {
        "bars" => ShiftView::Bars,
        "change" => ShiftView::Change,
        _ => ShiftView::List,
    }
}

fn views() -> Vec<Segment> {
    vec![
        Segment::new("list", "List"),
        Segment::new("bars", "Bars"),
        Segment::new("change", "Change"),
    ]
}

fn largest_of(values: &[f64]) -> f64 {
    let mut largest: f64 = 1.0;
    for value in values {
        largest = largest.max(*value);
    }
    largest
}

fn bounds_of(sources: &[ShiftSource]) -> Bounds {
    let values: Vec<f64> = sources.iter().map(|source| source.value).collect();
    let changes: Vec<f64> = sources.iter().map(|source| source.change.abs()).collect();
    Bounds {
        value: largest_of(&values),
        change: largest_of(&changes),
    }
}

/// A change grows from the middle of its track: to the right when it rose, to the left when it fell.
fn change_bar_style_of(source: &ShiftSource, bounds: Bounds) -> String {
    let size = source.change.abs();
    let reach = size / bounds.change;
    let half = reach * 0.5;
    let width = percent_of(half);
    if source.change >= 0.0 {
        let corners = corners_style_of(ROUNDED_RIGHT);
        return format!("margin-left:50%;width:{width};{corners}");
    }
    let start = 0.5 - half;
    let margin = percent_of(start);
    let corners = corners_style_of(ROUNDED_LEFT);
    format!("margin-left:{margin};width:{width};{corners}")
}

/// The box of a bar, then its corners, which motion writes last.
fn bar_style_of(source: &ShiftSource, view: ShiftView, bounds: Bounds) -> String {
    let share = source.value / bounds.value;
    if view == ShiftView::Bars {
        let height = share * BAR_AREA_PX;
        let size = px_of(height);
        let corners = corners_style_of(ROUNDED_TOP);
        return format!("height:{size};{corners}");
    }
    if view == ShiftView::Change {
        return change_bar_style_of(source, bounds);
    }
    let width = percent_of(share);
    let corners = corners_style_of(ROUNDED_ENDS);
    format!("width:{width};{corners}")
}

/// In the change view a bar says which way a source went, so it takes the colour of that way.
fn bar_tone_of(source: &ShiftSource, view: ShiftView) -> &'static str {
    let has_fallen = source.change < 0.0;
    let shows_change = view == ShiftView::Change;
    let is_fall_shown = has_fallen && shows_change;
    if is_fall_shown {
        return "bg-destructive";
    }
    "bg-primary"
}

fn change_text_of(change: f64) -> String {
    let figure = js_number(change);
    if change > 0.0 {
        return format!("+{figure}%");
    }
    format!("{figure}%")
}

fn by_change(first: &&'static ShiftSource, second: &&'static ShiftSource) -> Ordering {
    let order = second.change.partial_cmp(&first.change);
    order.unwrap_or(Ordering::Equal)
}

fn by_value(first: &&'static ShiftSource, second: &&'static ShiftSource) -> Ordering {
    let order = second.value.partial_cmp(&first.value);
    order.unwrap_or(Ordering::Equal)
}

/// The sources in the order a view reads them: the largest first, or the fastest riser first.
fn ordered_for(view: ShiftView) -> Vec<&'static ShiftSource> {
    let mut ordered: Vec<&'static ShiftSource> = SOURCES.iter().collect();
    if view == ShiftView::Change {
        ordered.sort_by(by_change);
        return ordered;
    }
    ordered.sort_by(by_value);
    ordered
}

fn fall_of(source: Option<&ShiftSource>) -> String {
    let Some(source) = source else {
        return String::from("No source fell");
    };
    let has_fallen = source.change < 0.0;
    if !has_fallen {
        return String::from("No source fell");
    }
    let size = js_number(source.change.abs());
    format!("{} fell the most, down {size}%", source.name)
}

/// The view in two lines: what leads, then the figure behind it.
fn reading_of(view: ShiftView) -> Reading {
    let by_value = ordered_for(ShiftView::List);
    let by_change = ordered_for(ShiftView::Change);
    let (Some(largest), Some(riser)) = (by_value.first(), by_change.first()) else {
        return Reading {
            headline: String::from("No source yet"),
            detail: String::new(),
        };
    };
    if view == ShiftView::Change {
        let faller = by_change.last().copied();
        let rise = js_number(riser.change);
        return Reading {
            headline: format!("{} grew the fastest, up {rise}%", riser.name),
            detail: fall_of(faller),
        };
    }
    let amount = format_count(largest.value);
    Reading {
        headline: format!("{} brings the most {UNIT}", largest.name),
        detail: format!("{amount} {PERIOD}"),
    }
}

fn summary_of(reading: &Reading) -> String {
    format!("{}. {}.", reading.headline, reading.detail)
}

fn list_style_of(view: ShiftView, count: usize) -> Option<String> {
    if view == ShiftView::Bars {
        let columns = format!("grid-template-columns:repeat({count}, minmax(0, 1fr))");
        return Some(columns);
    }
    None
}

fn rows_of(view: ShiftView) -> Vec<DataRow> {
    ordered_for(view)
        .into_iter()
        .map(|source| DataRow {
            id: source.id.to_string(),
            label: source.name.to_string(),
            cells: vec![format_count(source.value), change_text_of(source.change)],
        })
        .collect()
}

fn columns_of() -> Vec<String> {
    vec![
        String::from("Source"),
        UNIT.to_string(),
        String::from("Change on the period before"),
    ]
}

fn glyph_of(icon: Icon) -> Element {
    icon(IconProps {
        class: Some(String::from("size-3.5")),
        ..IconProps::default()
    })
}

/// Five sources of visits as a ranked list, as bars, or by how they changed. Switching view moves
/// each element already drawn to its new place.
#[component]
fn SourceShift(view: ShiftView, on_view_change: EventHandler<ShiftView>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let slide = use_layout_slide();
    // The children are measured before the list shows the new view, then slide to their places.
    slide.follow(view_id_of(view), &glide_of(reduce), reduce);
    let bounds = bounds_of(&SOURCES);
    let ordered = ordered_for(view);
    let reading = reading_of(view);
    let summary = summary_of(&reading);
    let classes = classes_of(view);
    let list_style = list_style_of(view, ordered.len());
    let caption = format!("{TITLE}, {PERIOD}");
    rsx! {
        ChartCard {
            title: TITLE,
            note: NOTE,
            summary,
            actions: rsx! {
                Segments {
                    value: view_id_of(view),
                    segments: views(),
                    on_value_change: move |id: String| on_view_change.call(view_of(&id)),
                    label: "How to read the sources",
                }
            },
            class: "w-full",
            div { class: "flex flex-col",
                p { class: "text-sm font-medium",
                    WrappingRoll { text: reading.headline }
                }
                p { class: "text-muted-foreground text-xs tabular-nums",
                    WrappingRoll { text: reading.detail }
                }
            }
            ul { class: classes.list, style: list_style,
                for source in ordered.iter().copied() {
                    li { key: "{source.id}", class: classes.item,
                        span {
                            "data-ndekoui-slide-item": slide.mark(),
                            onmounted: move |event| slide.on_mounted(event),
                            "aria-hidden": "true",
                            class: cn(&[ICON, classes.icon]),
                            {glyph_of(source.icon)}
                        }
                        span {
                            "data-ndekoui-slide-item": slide.mark(),
                            onmounted: move |event| slide.on_mounted(event),
                            class: cn(&["min-w-0", classes.name]),
                            "{source.name}"
                        }
                        span {
                            "data-ndekoui-slide-item": slide.mark(),
                            onmounted: move |event| slide.on_mounted(event),
                            class: cn(&[FIGURE, classes.value]),
                            {format_count(source.value)}
                        }
                        span {
                            "data-ndekoui-slide-item": slide.mark(),
                            onmounted: move |event| slide.on_mounted(event),
                            class: cn(&[FIGURE, classes.change]),
                            {change_text_of(source.change)}
                        }
                        span { "aria-hidden": "true", class: classes.zero }
                        span {
                            "data-ndekoui-slide-item": slide.mark(),
                            onmounted: move |event| slide.on_mounted(event),
                            "aria-hidden": "true",
                            class: cn(&["transition-colors duration-300", bar_tone_of(source, view), classes.bar]),
                            style: bar_style_of(source, view, bounds),
                        }
                    }
                }
            }
            DataTable { caption, columns: columns_of(), rows: rows_of(view) }
        }
    }
}

/// Where visitors come from this week. A demonstration turns the list into bars, then into the
/// change of each source, then back, until a person takes over.
#[component]
pub fn Chart08() -> Element {
    let mut view = use_signal(|| ShiftView::List);
    let steps = vec![
        AutoplayStep::new(2200.0, move || view.set(ShiftView::Bars)),
        AutoplayStep::new(2800.0, move || view.set(ShiftView::Change)),
        AutoplayStep::new(2800.0, move || view.set(ShiftView::List)),
        AutoplayStep::new(1200.0, hold),
    ];
    let options = AutoplayOptions::new()
        .loop_after(1600.0)
        .on_reset(move || view.set(ShiftView::List));
    let (demo, kept) = use_chart_demo(steps, options);
    rsx! {
        div {
            class: "flex min-h-[23rem] w-full max-w-[26rem]",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            SourceShift {
                view: view(),
                on_view_change: move |next: ShiftView| view.set(next),
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
