use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id};

use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::demonstration::spoken_unless;
use crate::components::card::Card;
use crate::components::live_region::LiveRegion;
use crate::components::segments::{Segment, Segments};

use self::parts::sample_note::SampleNote;
use self::parts::use_card_demo::use_card_demo;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RangeBand {
    pub id: &'static str,
    pub label: &'static str,
    /// Where the band ends on the scale. A band starts where the one before
    /// it ends, the first one at the start of the scale.
    pub up_to: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RangePeriod {
    pub id: &'static str,
    pub label: &'static str,
    pub today: f64,
    pub weekly_average: f64,
    pub monthly_average: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct BandSpan {
    band: RangeBand,
    from: f64,
    width: f64,
}

const BAND_GLOW: &str =
    "bg-primary/60 absolute inset-0 transition-opacity duration-300 ease-(--ease-out-strong)";

/// Under 16rem the two tiles stack, each a row with its label beside the
/// figure, so no label is cut.
const AVERAGE_TILE: &str = "bg-foreground/[0.04] flex min-w-0 items-baseline justify-between gap-3 rounded-lg px-3 py-2.5 @3xs:flex-col @3xs:items-stretch @3xs:justify-start @3xs:gap-0.5";

fn spans_of(bands: &[RangeBand], scale_start: f64) -> Vec<BandSpan> {
    let mut spans = Vec::new();
    let mut from = scale_start;
    for band in bands {
        let reach = band.up_to - from;
        let width = reach.max(0.0);
        let span = BandSpan {
            band: band.clone(),
            from,
            width,
        };
        spans.push(span);
        from = band.up_to.max(from);
    }
    spans
}

fn scale_end_of(spans: &[BandSpan], scale_start: f64) -> f64 {
    let Some(last) = spans.last() else {
        return scale_start;
    };
    last.from + last.width
}

/// The band a value falls in: the first one that reaches it, or the last
/// one for a value past the scale.
fn band_of(value: f64, spans: &[BandSpan]) -> Option<&BandSpan> {
    let reaching = spans.iter().find(|span| value <= span.band.up_to);
    reaching.or(spans.last())
}

/// How far along the scale a value sits, from 0 to 100, held inside the
/// track.
fn share_of(value: f64, scale_start: f64, scale_end: f64) -> f64 {
    let length = scale_end - scale_start;
    if length <= 0.0 {
        return 0.0;
    }
    let along = value - scale_start;
    let part = along / length;
    let percent = part * 100.0;
    let at_least_zero = percent.max(0.0);
    at_least_zero.min(100.0)
}

fn comparison_of(today: f64, average: f64) -> String {
    let exact_difference = today - average;
    let difference = exact_difference.round();
    let gap = difference.abs();
    if difference == 0.0 {
        return "Level with the weekly average".to_string();
    }
    if difference < 0.0 {
        return format!("{gap} below the weekly average");
    }
    format!("{gap} above the weekly average")
}

fn band_label_of(value: f64, spans: &[BandSpan]) -> String {
    let active = band_of(value, spans);
    let label = active.map(|span| span.band.label);
    let label = label.unwrap_or_default();
    label.to_string()
}

fn opacity_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "opacity-100";
    }
    "opacity-0"
}

fn label_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "font-medium";
    }
    "text-muted-foreground"
}

fn grow_style_of(span: &BandSpan) -> String {
    format!("flex-grow:{}", span.width)
}

fn glow_class_of(span: &BandSpan, active_band_id: Option<&str>) -> String {
    let is_active = active_band_id == Some(span.band.id);
    let opacity = opacity_of(is_active);
    cn(&[BAND_GLOW, opacity])
}

fn label_class_of(span: &BandSpan, active_band_id: Option<&str>) -> String {
    let is_active = active_band_id == Some(span.band.id);
    let tone = label_tone_of(is_active);
    cn(&["truncate", tone])
}

/// The scale cut into its bands, the band the value falls in lit, and a
/// marker where the value sits.
#[component]
fn RangeTrack(
    spans: Vec<BandSpan>,
    active_band_id: Option<&'static str>,
    /// Where the marker sits, as a percentage of the track.
    share: f64,
) -> Element {
    let marker_style = format!("transform:translateX({share}cqw)");
    rsx! {
        div { class: "flex flex-col gap-2",
            div { "aria-hidden": "true", class: "@container relative py-1",
                div { class: "flex h-2 gap-0.5",
                    for band_span in spans.iter() {
                        span {
                            key: "{band_span.band.id}",
                            style: grow_style_of(band_span),
                            class: "bg-foreground/10 relative basis-0 overflow-hidden rounded-full",
                            span { class: glow_class_of(band_span, active_band_id) }
                        }
                    }
                }
                div {
                    style: marker_style,
                    class: "absolute inset-y-0 start-0 w-0 transition-transform duration-500 ease-(--ease-in-out-strong)",
                    span { class: "bg-card ring-primary absolute top-1/2 size-4 -translate-x-1/2 -translate-y-1/2 rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.14)] ring-2" }
                }
            }
            ul { class: "flex gap-0.5 text-xs",
                for band_span in spans.iter() {
                    li {
                        key: "{band_span.band.id}",
                        style: grow_style_of(band_span),
                        class: "flex min-w-0 basis-0 flex-col items-center",
                        span { class: label_class_of(band_span, active_band_id),
                            "{band_span.band.label}"
                        }
                        span { class: "text-muted-foreground truncate tabular-nums",
                            "{band_span.from} to {band_span.band.up_to}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn AverageTile(#[props(into)] label: String, value: f64) -> Element {
    rsx! {
        div { class: AVERAGE_TILE,
            dt { class: "text-muted-foreground truncate text-xs", "{label}" }
            dd { class: "text-lg leading-6 font-semibold",
                MotionNumber { value }
            }
        }
    }
}

fn period_of(periods: &[RangePeriod], period_id: &str) -> Option<RangePeriod> {
    let found = periods.iter().find(|candidate| candidate.id == period_id);
    found.cloned()
}

/// One reading against a scale cut into bands: today's value rolls in, the
/// band it falls in lights up and the marker slides to it, with the weekly
/// and monthly averages beside it. A switch picks the period.
#[component]
fn RangeSummary(
    #[props(into)] title: String,
    /// Where the scale starts. It ends where the last band does.
    #[props(default)]
    scale_start: f64,
    bands: Vec<RangeBand>,
    periods: Vec<RangePeriod>,
    #[props(into)] period_id: String,
    on_period_change: EventHandler<String>,
    /// Says the readings are made up. Leave it out for real ones.
    #[props(into)]
    note: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let title_id = use_id();
    let Some(period) = period_of(&periods, &period_id) else {
        return rsx! {};
    };
    let spans = spans_of(&bands, scale_start);
    let scale_end = scale_end_of(&spans, scale_start);
    let active_span = band_of(period.today, &spans);
    let active_band_id = active_span.map(|span| span.band.id);
    let share = share_of(period.today, scale_start, scale_end);
    let band_label = band_label_of(period.today, &spans);
    let comparison = comparison_of(period.today, period.weekly_average);
    let segments: Vec<Segment> = periods
        .iter()
        .map(|candidate| Segment::new(candidate.id, candidate.label))
        .collect();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["@container w-full gap-4 p-5", &caller_classes]);
    let labelled_by = title_id.clone();
    rsx! {
        Card { role: "group", aria_labelledby: labelled_by, class: classes,
            div { class: "flex items-baseline justify-between gap-3",
                h3 { id: title_id, class: "text-sm font-medium", "{title}" }
                if let Some(text) = note {
                    SampleNote { text }
                }
            }
            Segments {
                value: period.id,
                segments,
                on_value_change: on_period_change,
                label: "Period",
                class: "w-full",
                item_class: "@max-3xs:px-1.5",
            }
            div { class: "flex flex-col gap-1",
                p { class: "flex flex-wrap items-baseline gap-x-2",
                    MotionNumber {
                        value: period.today,
                        class: "text-[28px] leading-8 font-semibold",
                    }
                    span { class: "text-muted-foreground flex items-baseline gap-1 text-[13px]",
                        "today, in the"
                        WordRoll {
                            text: band_label,
                            class: "text-foreground font-medium",
                        }
                        "band"
                    }
                }
                WordRoll { text: comparison, class: "text-muted-foreground text-xs" }
            }
            RangeTrack { spans, active_band_id, share }
            dl { class: "grid grid-cols-1 gap-2 @3xs:grid-cols-2",
                AverageTile { label: "Weekly average", value: period.weekly_average }
                AverageTile { label: "Monthly average", value: period.monthly_average }
            }
        }
    }
}

fn bands() -> Vec<RangeBand> {
    vec![
        RangeBand {
            id: "low",
            label: "Low",
            up_to: 40.0,
        },
        RangeBand {
            id: "steady",
            label: "Steady",
            up_to: 70.0,
        },
        RangeBand {
            id: "high",
            label: "High",
            up_to: 100.0,
        },
    ]
}

fn periods() -> Vec<RangePeriod> {
    vec![
        RangePeriod {
            id: "morning",
            label: "Morning",
            today: 82.0,
            weekly_average: 74.0,
            monthly_average: 71.0,
        },
        RangePeriod {
            id: "afternoon",
            label: "Afternoon",
            today: 54.0,
            weekly_average: 61.0,
            monthly_average: 63.0,
        },
        RangePeriod {
            id: "evening",
            label: "Evening",
            today: 67.0,
            weekly_average: 58.0,
            monthly_average: 60.0,
        },
    ]
}

const FIRST_PERIOD_ID: &str = "morning";

fn announcement_of(period_id: &str) -> String {
    let all = periods();
    let Some(period) = period_of(&all, period_id) else {
        return String::new();
    };
    let comparison = comparison_of(period.today, period.weekly_average);
    format!(
        "{}: energy {} today, {comparison}, monthly average {}",
        period.label, period.today, period.monthly_average
    )
}

/// An energy reading: each period rolls its figure in, lights the band it
/// falls in and slides the marker along the scale. The demonstration walks
/// through the periods.
#[component]
pub fn Card14() -> Element {
    let mut period_id = use_signal(|| FIRST_PERIOD_ID.to_string());
    let demo = use_card_demo(
        vec![
            AutoplayStep::new(2400.0, move || period_id.set("afternoon".to_string())),
            AutoplayStep::new(2600.0, move || period_id.set("evening".to_string())),
            AutoplayStep::new(2600.0, move || period_id.set(FIRST_PERIOD_ID.to_string())),
        ],
        AutoplayOptions::new().loop_after(400.0),
    );
    let current = period_id();
    let announcement = announcement_of(&current);
    let is_autoplaying = demo.is_autoplaying();
    let message = spoken_unless(is_autoplaying, &announcement).to_string();
    rsx! {
        div {
            class: "min-h-[20rem] w-full max-w-[22rem]",
            "data-ndekoui-autoplay": demo.autoplay_mark(),
            "data-ndekoui-kept-height": demo.kept_mark(),
            onmounted: move |event| demo.on_mounted(event),
            RangeSummary {
                title: "Energy",
                bands: bands(),
                periods: periods(),
                period_id: current,
                on_period_change: move |next: String| period_id.set(next),
                note: "Illustrative",
            }
            LiveRegion { message }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
