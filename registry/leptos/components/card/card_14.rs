use leptos::prelude::*;
use ndekoui_leptos::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::card::Card;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::sample_note::SampleNote;
use super::parts::use_card_demo::use_card_demo;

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

/// The scale cut into its bands, the band the value falls in lit, and a
/// marker where the value sits.
#[component]
fn RangeTrack(
    spans: Vec<BandSpan>,
    #[prop(into)] active_band_id: Signal<Option<&'static str>>,
    /// Where the marker sits, as a percentage of the track.
    #[prop(into)]
    share: Signal<f64>,
) -> impl IntoView {
    let marker_style = move || {
        let along = share.get();
        format!("transform:translateX({along}cqw)")
    };
    let bands = spans
        .iter()
        .map(|span| {
            let band_id = span.band.id;
            let band_style = grow_style_of(span);
            let glow_class = move || {
                let active = active_band_id.get();
                let is_active = active == Some(band_id);
                let opacity = opacity_of(is_active);
                cn(&[BAND_GLOW, opacity])
            };
            view! {
                <span
                    style=band_style
                    class="bg-foreground/10 relative basis-0 overflow-hidden rounded-full"
                >
                    <span class=glow_class></span>
                </span>
            }
        })
        .collect_view();
    let labels = spans
        .iter()
        .map(|span| {
            let band_id = span.band.id;
            let band_style = grow_style_of(span);
            let label_class = move || {
                let active = active_band_id.get();
                let is_active = active == Some(band_id);
                let tone = label_tone_of(is_active);
                cn(&["truncate", tone])
            };
            view! {
                <li style=band_style class="flex min-w-0 basis-0 flex-col items-center">
                    <span class=label_class>{span.band.label}</span>
                    <span class="text-muted-foreground truncate tabular-nums">
                        {span.from} " to " {span.band.up_to}
                    </span>
                </li>
            }
        })
        .collect_view();
    view! {
        <div class="flex flex-col gap-2">
            <div aria-hidden="true" class="@container relative py-1">
                <div class="flex h-2 gap-0.5">{bands}</div>
                <div
                    style=marker_style
                    class="absolute inset-y-0 start-0 w-0 transition-transform duration-500 ease-(--ease-in-out-strong)"
                >
                    <span class="bg-card ring-primary absolute top-1/2 size-4 -translate-x-1/2 -translate-y-1/2 rounded-full shadow-[0_1px_2px_rgb(0_0_0/0.14)] ring-2"></span>
                </div>
            </div>
            <ul class="flex gap-0.5 text-xs">{labels}</ul>
        </div>
    }
}

#[component]
fn AverageTile(#[prop(into)] label: String, #[prop(into)] value: Signal<f64>) -> impl IntoView {
    view! {
        <div class=AVERAGE_TILE>
            <dt class="text-muted-foreground truncate text-xs">{label}</dt>
            <dd class="text-lg leading-6 font-semibold">
                <MotionNumber value=value />
            </dd>
        </div>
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
    #[prop(into)] title: String,
    /// Where the scale starts. It ends where the last band does.
    #[prop(optional)]
    scale_start: f64,
    bands: Vec<RangeBand>,
    periods: Vec<RangePeriod>,
    #[prop(into)] period_id: Signal<String>,
    #[prop(into)] on_period_change: Callback<String>,
    /// Says the readings are made up. Leave it out for real ones.
    #[prop(into, optional)]
    note: Option<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let title_id = use_id();
    let spans = spans_of(&bands, scale_start);
    let scale_end = scale_end_of(&spans, scale_start);
    let periods = StoredValue::new(periods);
    let found = Memo::new(move |_| {
        let current = period_id.get();
        periods.with_value(|all| period_of(all, &current))
    });
    let has_period = move || found.with(Option::is_some);
    let period = Memo::new(move |_| found.get().unwrap_or_default());
    let spans = StoredValue::new(spans);
    let today = Signal::derive(move || period.with(|shown| shown.today));
    let weekly_average = Signal::derive(move || period.with(|shown| shown.weekly_average));
    let monthly_average = Signal::derive(move || period.with(|shown| shown.monthly_average));
    let active_band_id = Signal::derive(move || {
        let value = today.get();
        spans.with_value(|all| {
            let active = band_of(value, all);
            active.map(|span| span.band.id)
        })
    });
    let share = Signal::derive(move || {
        let value = today.get();
        share_of(value, scale_start, scale_end)
    });
    let band_label = Signal::derive(move || {
        let value = today.get();
        spans.with_value(|all| band_label_of(value, all))
    });
    let comparison = Signal::derive(move || {
        let shown = period.get();
        comparison_of(shown.today, shown.weekly_average)
    });
    let shown_period_id = Signal::derive(move || period.with(|shown| shown.id.to_string()));
    let segments: Vec<Segment> = periods.with_value(|all| {
        all.iter()
            .map(|candidate| Segment::new(candidate.id, candidate.label))
            .collect()
    });
    let segments = StoredValue::new(segments);
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&["@container w-full gap-4 p-5", &caller_classes])
    };
    let title_id = StoredValue::new(title_id);
    let title = StoredValue::new(title);
    let note = StoredValue::new(note);
    view! {
        <Show when=has_period>
            <Card
                attr:role="group"
                attr:aria-labelledby=title_id.get_value()
                class=Signal::derive(classes)
            >
                <div class="flex items-baseline justify-between gap-3">
                    <h3 id=title_id.get_value() class="text-sm font-medium">
                        {title.get_value()}
                    </h3>
                    {note.get_value().map(|text| view! { <SampleNote text=text /> })}
                </div>
                <Segments
                    value=shown_period_id
                    segments=segments.get_value()
                    on_value_change=on_period_change
                    label="Period"
                    class="w-full"
                    item_class="@max-3xs:px-1.5"
                />
                <div class="flex flex-col gap-1">
                    <p class="flex flex-wrap items-baseline gap-x-2">
                        <MotionNumber value=today class="text-[28px] leading-8 font-semibold" />
                        <span class="text-muted-foreground flex items-baseline gap-1 text-[13px]">
                            "today, in the"
                            <WordRoll text=band_label class="text-foreground font-medium" />
                            "band"
                        </span>
                    </p>
                    <WordRoll text=comparison class="text-muted-foreground text-xs" />
                </div>
                <RangeTrack spans=spans.get_value() active_band_id=active_band_id share=share />
                <dl class="grid grid-cols-1 gap-2 @3xs:grid-cols-2">
                    <AverageTile label="Weekly average" value=weekly_average />
                    <AverageTile label="Monthly average" value=monthly_average />
                </dl>
            </Card>
        </Show>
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
pub fn Card14() -> impl IntoView {
    let period_id = RwSignal::new(FIRST_PERIOD_ID.to_string());
    let steps = vec![
        AutoplayStep::new(2400.0, move || period_id.set("afternoon".to_string())),
        AutoplayStep::new(2600.0, move || period_id.set("evening".to_string())),
        AutoplayStep::new(2600.0, move || period_id.set(FIRST_PERIOD_ID.to_string())),
    ];
    let options = AutoplayOptions::new().loop_after(400.0);
    let demo = use_card_demo(steps, options);
    let change_period = Callback::new(move |next: String| period_id.set(next));
    let message = Signal::derive(move || {
        let is_autoplaying = demo.is_autoplaying.get();
        let announcement = period_id.with(|current| announcement_of(current));
        spoken_unless(is_autoplaying, &announcement).to_string()
    });
    view! {
        <div node_ref=demo.node_ref class="min-h-[20rem] w-full max-w-[22rem]">
            <RangeSummary
                title="Energy"
                bands=bands()
                periods=periods()
                period_id=period_id
                on_period_change=change_period
                note="Illustrative"
            />
            <LiveRegion message=message />
        </div>
    }
}
