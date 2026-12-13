use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::parts::axis::{TickFormat, position_labels_of};
use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::demo::{WalkOptions, walk_steps, while_demonstrating};
use super::parts::format::{
    day_labels_of, format_compact, format_count, format_signed, js_number, noun_of,
    percent_change_of, to_fixed,
};
use super::parts::morph_path::{LINE_STROKE, MorphPath};
use super::parts::path::{VIEW_WIDTH, area_path_of, line_path_of, plot_points_of, y_of};
use super::parts::plot::{PathLayer, PlotFrame};
use super::parts::readout::{Readout, ReadoutDot, ReadoutRow, ReadoutTitle};
use super::parts::scale::{
    Scale, clamp_index, column_center_of, extent_of, nice_scale_of, positions_to,
};
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_plot_width::use_plot_width;
use super::parts::use_reading::{reading_aloud, use_reading};
use super::parts::use_svg_id::use_svg_id;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::hold;
use crate::components::ui::live_region::LiveRegion;

const PLOT_HEIGHT: f64 = 176.0;

const MAX_LINES: f64 = 4.0;

const FALLBACK_WIDTH: f64 = 360.0;

/// The clips reach past the plot, so the stroke of a line that touches an edge is not cut in half.
const CLIP_MARGIN: f64 = 8.0;

const CLIP_TOP: f64 = -CLIP_MARGIN;

const CLIP_BOTTOM: f64 = PLOT_HEIGHT + CLIP_MARGIN;

const GLIDE: &str = "transition-transform duration-300 ease-(--ease-out-strong)";

const FIGURE: &str = "text-foreground font-medium";

const SENTENCE: &str = "text-muted-foreground text-sm leading-6 text-pretty";

const TITLE: &str = "Signups per day";

const VALUE_NOUN: &str = "signups";

const POSITION_NOUN: &str = "day";

const SIGNUPS: [f64; 30] = [
    92.0, 96.0, 101.0, 98.0, 104.0, 88.0, 84.0, 99.0, 105.0, 109.0, 112.0, 108.0, 86.0, 82.0, 97.0,
    94.0, 90.0, 93.0, 79.0, 76.0, 88.0, 95.0, 104.0, 110.0, 118.0, 121.0, 104.0, 99.0, 124.0,
    128.0,
];

/// The day the demonstration starts from, and the two it compares from in turn.
const FIRST_LEVEL: usize = 11;

const DIP_LEVEL: usize = 19;

const PEAK_LEVEL: usize = 25;

const WALK_STEP_MS: u64 = 150;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Above,
    Below,
    Level,
}

fn side_color_of(side: Side) -> &'static str {
    match side {
        Side::Above => "var(--primary)",
        Side::Below => "var(--destructive)",
        Side::Level => "var(--foreground)",
    }
}

fn side_name_of(side: Side) -> &'static str {
    match side {
        Side::Above => "above",
        Side::Below => "below",
        Side::Level => "level",
    }
}

fn side_of(difference: f64) -> Side {
    if difference > 0.0 {
        return Side::Above;
    }
    if difference < 0.0 {
        return Side::Below;
    }
    Side::Level
}

/// A band across the whole plot from one height to another, as the outline of a clip.
fn band_clip_of(top: f64, bottom: f64) -> String {
    let high = to_fixed(top, 1);
    let low = to_fixed(bottom, 1);
    let width = js_number(VIEW_WIDTH);
    format!("M0 {high} L{width} {high} L{width} {low} L0 {low} Z")
}

fn change_words_of(percent: f64) -> String {
    if percent == 0.0 {
        return String::from("level");
    }
    let size = js_number(percent.abs());
    if percent > 0.0 {
        return format!("up {size}%");
    }
    format!("down {size}%")
}

/// How a position compares with the level, in words: a colour alone would not say it.
fn comparison_of(difference: f64, baseline_label: &str) -> String {
    let side = side_of(difference);
    if side == Side::Level {
        return format!("the level, {baseline_label}");
    }
    let name = side_name_of(side);
    format!("{name} {baseline_label}")
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Standing {
    /// The latest value against the level, as a whole percentage.
    percent: f64,
    /// The positions after the level, and how many of them sit above it.
    since: usize,
    above: usize,
}

fn standing_of(values: &[f64], baseline_index: usize) -> Standing {
    let level = values.get(baseline_index).copied().unwrap_or(0.0);
    let later = values.get(baseline_index + 1..).unwrap_or_default();
    let latest = later.last().copied().unwrap_or(level);
    let above = later.iter().filter(|value| **value > level).count();
    Standing {
        percent: percent_change_of(latest, level),
        since: later.len(),
        above,
    }
}

fn positions_of(since: usize) -> &'static str {
    noun_of(since as f64, POSITION_NOUN, "days")
}

fn summary_of(standing: &Standing, level_label: &str) -> String {
    let change = change_words_of(standing.percent);
    let positions = positions_of(standing.since);
    let above = standing.above;
    let since = standing.since;
    format!(
        "{VALUE_NOUN} against {level_label}: {change} since, above it on {above} of {since} {positions}."
    )
}

/// The chart in words. Only what changed rolls when the level moves.
#[component]
fn Sentence(
    #[prop(into)] standing: Signal<Standing>,
    #[prop(into)] baseline_label: Signal<String>,
) -> impl IntoView {
    let is_latest = Memo::new(move |_| standing.get().since == 0);
    let change = Signal::derive(move || change_words_of(standing.get().percent));
    let percent = Signal::derive(move || standing.get().percent);
    let tally = Signal::derive(move || {
        let standing = standing.get();
        format!("{} of {}", standing.above, standing.since)
    });
    let above = Signal::derive(move || standing.get().above as f64);
    let positions = move || positions_of(standing.get().since);
    move || {
        if is_latest.get() {
            return view! {
                <p class=SENTENCE>
                    <span class=FIGURE>{baseline_label}</span>
                    " is the latest "
                    {POSITION_NOUN}
                    ". Pick an earlier one to compare from."
                </p>
            }
            .into_any();
        }
        view! {
            <p class=SENTENCE>
                "Since " <WordRoll text=baseline_label class=FIGURE /> ", "
                {VALUE_NOUN}
                " are " <WordRoll text=change value=percent class=FIGURE />
                " and stayed above that "
                {POSITION_NOUN}
                " on "
                <WordRoll text=tally value=above class=FIGURE />
                " "
                {positions}
            </p>
        }
        .into_any()
    }
}

/// Signups per day against one day picked as the level: what sits above it is drawn in the primary
/// colour, what falls below in red. A click or Enter on a day makes it the level.
#[component]
fn BaselineChart(
    #[prop(into)] baseline_index: Signal<usize>,
    on_baseline_change: Callback<usize>,
    #[prop(into)] guide_index: Signal<Option<usize>>,
) -> impl IntoView {
    let labels = StoredValue::new(day_labels_of("2026-03-01", 30, 1));
    let plot_width = use_plot_width(FALLBACK_WIDTH);
    let above_clip_id = use_svg_id("above-level");
    let below_clip_id = use_svg_id("below-level");
    let values = SIGNUPS;
    let count = values.len();
    let last_index = count.saturating_sub(1);
    let level_index = Signal::derive(move || clamp_index(baseline_index.get(), 0, last_index));
    let level_value = Signal::derive(move || values[level_index.get()]);
    let level_label = Signal::derive(move || {
        let index = level_index.get();
        labels.with_value(|labels| labels.get(index).cloned().unwrap_or_default())
    });
    let extent = extent_of(&values);
    let scale: Scale = nice_scale_of(extent, MAX_LINES);
    let domain = scale.domain();
    let points = plot_points_of(&values, domain, PLOT_HEIGHT);
    let level_y = Signal::derive(move || y_of(level_value.get(), domain, PLOT_HEIGHT));
    let line = line_path_of(&points);
    let points = StoredValue::new(points);
    let area = Signal::derive(move || {
        let level_y = level_y.get();
        points.with_value(|points| area_path_of(points, level_y))
    });
    let standing = Memo::new(move |_| standing_of(&values, level_index.get()));
    let count_signal = Signal::stored(count);
    let reading = use_reading(
        count_signal,
        last_index,
        guide_index,
        Some(on_baseline_change),
    );
    let shown_number = move || values[reading.shown_index()];
    let shown_label = move || {
        let index = reading.shown_index();
        labels.with_value(|labels| labels.get(index).cloned().unwrap_or_default())
    };
    let shown_top = Signal::derive(move || y_of(shown_number(), domain, PLOT_HEIGHT));
    let shown_difference = move || shown_number() - level_value.get();
    let shown_color =
        Signal::derive(move || side_color_of(side_of(shown_difference())).to_string());
    let shown_value = Signal::derive(move || format_count(shown_number()));
    let shown_comparison =
        Signal::derive(move || comparison_of(shown_difference(), &level_label.get()));
    let shown_gap = Signal::derive(move || format_signed(shown_difference()));
    let level_share = move || {
        let level_ratio = column_center_of(level_index.get(), count.max(1));
        let share = level_ratio * 100.0;
        js_number(share)
    };
    let is_readout_shown = Signal::derive(move || {
        let has_values = count > 0;
        reading.is_active() && has_values
    });
    let ratio = Signal::derive(move || column_center_of(reading.shown_index(), count.max(1)));
    let readout_top = Signal::derive(move || shown_top.get().min(level_y.get()));
    let is_gliding = Signal::derive(move || reading.is_gliding());
    let summary = Signal::derive(move || summary_of(&standing.get(), &level_label.get()));
    let spoken = Signal::derive(move || {
        let label = shown_label();
        let value = shown_value.get();
        let gap = shown_gap.get();
        let comparison = shown_comparison.get();
        let reading_text = format!("{label}: {value} {VALUE_NOUN}, {gap}, {comparison}");
        reading_aloud(reading.is_reading_by_keys(), reading_text)
    });
    let rows = Signal::derive(move || {
        let level_value = level_value.get();
        labels.with_value(|labels| {
            labels
                .iter()
                .enumerate()
                .map(|(index, label)| {
                    let value = values.get(index).copied().unwrap_or(0.0);
                    let difference = value - level_value;
                    DataRow {
                        id: format!("{index}-{label}"),
                        label: label.clone(),
                        cells: vec![format_count(value), format_signed(difference)],
                    }
                })
                .collect::<Vec<_>>()
        })
    });
    let caption = Signal::derive(move || {
        let label = level_label.get();
        format!("{TITLE}, compared with {label}")
    });
    let columns = Signal::derive(move || {
        let label = level_label.get();
        vec![
            POSITION_NOUN.to_string(),
            VALUE_NOUN.to_string(),
            format!("Against {label}"),
        ]
    });
    let axis_labels = Signal::derive(move || {
        let width = plot_width.width();
        labels.with_value(|labels| position_labels_of(labels, width, None))
    });
    let above_clip = Signal::derive(move || band_clip_of(CLIP_TOP, level_y.get()));
    let below_clip = Signal::derive(move || band_clip_of(level_y.get(), CLIP_BOTTOM));
    let line = Signal::stored(line);
    let above_url = format!("url(#{above_clip_id})");
    let below_url = format!("url(#{below_clip_id})");
    let level_line_style = move || {
        let level_y = js_number(level_y.get());
        format!("transform:translateY({level_y}px)")
    };
    let level_dot_style = move || {
        let share = level_share();
        let level_y = js_number(level_y.get());
        format!("transform:translate({share}cqw, {level_y}px)")
    };
    let level_line_classes = cn(&["pointer-events-none absolute inset-x-0 top-0", GLIDE]);
    let level_dot_classes = cn(&["pointer-events-none absolute top-0 left-0 size-0", GLIDE]);
    let primary_line = cn(&[LINE_STROKE, "stroke-primary"]);
    let destructive_line = cn(&[LINE_STROKE, "stroke-destructive"]);
    let plot_label = format!(
        "{TITLE}. Use the arrow keys to read each {POSITION_NOUN}, and Enter to compare from it."
    );
    let format_tick: TickFormat = format_compact;
    let hint = format!("Click a {POSITION_NOUN}, or press Enter on it, to compare from there");
    view! {
        <ChartCard title=TITLE note="Illustrative" summary=summary class="w-full">
            <Sentence standing=standing baseline_label=level_label />
            <PlotFrame
                label=plot_label
                scale=scale
                height=PLOT_HEIGHT
                format_tick=format_tick
                axis_labels=axis_labels
                plot_width=plot_width
                reading=reading
                plot_class="cursor-pointer"
            >
                <PathLayer height=PLOT_HEIGHT>
                    <defs>
                        <clipPath id=above_clip_id>
                            <MorphPath d=above_clip />
                        </clipPath>
                        <clipPath id=below_clip_id>
                            <MorphPath d=below_clip />
                        </clipPath>
                    </defs>
                    <g clip-path=above_url>
                        <MorphPath d=area class="fill-primary/12" />
                        <MorphPath d=line class=primary_line />
                    </g>
                    <g clip-path=below_url>
                        <MorphPath d=area class="fill-destructive/12" />
                        <MorphPath d=line class=destructive_line />
                    </g>
                </PathLayer>
                <div aria-hidden="true" class=level_line_classes style=level_line_style>
                    <span class="hairline-t border-foreground/40 absolute inset-x-0 top-0"></span>
                </div>
                <div aria-hidden="true" class=level_dot_classes style=level_dot_style>
                    <span class="bg-foreground ring-card absolute size-2.5 -translate-1/2 rounded-full ring-2"></span>
                </div>
                <Readout
                    ratio=ratio
                    top=readout_top
                    is_visible=is_readout_shown
                    is_gliding=is_gliding
                    marks=move || view! { <ReadoutDot top=shown_top color=shown_color /> }
                >
                    <ReadoutTitle>{shown_label}</ReadoutTitle>
                    <ReadoutRow value=shown_value name=VALUE_NOUN />
                    <ReadoutRow value=shown_gap name=shown_comparison color=shown_color />
                </Readout>
            </PlotFrame>
            <p class="text-muted-foreground text-xs">{hint}</p>
            <LiveRegion message=spoken />
            <DataTable caption=caption columns=columns rows=rows />
        </ChartCard>
    }
    .into_any()
}

/// Signups per day compared with one day: the demonstration walks to a dip and makes it the level,
/// then to a peak, then back, and the sentence above rolls only the words that change.
#[component]
pub fn Chart04() -> impl IntoView {
    let baseline_index = RwSignal::new(FIRST_LEVEL);
    let guide = RwSignal::new(None::<usize>);
    let set_guide = move |position: usize| guide.set(Some(position));
    let walk = |start_after: u64| WalkOptions {
        start_after,
        step_ms: WALK_STEP_MS,
    };
    let to_dip = positions_to(FIRST_LEVEL, DIP_LEVEL);
    let to_peak = positions_to(DIP_LEVEL, PEAK_LEVEL);
    let back_to_first = positions_to(PEAK_LEVEL, FIRST_LEVEL);
    let mut steps = vec![AutoplayStep::new(1200.0, move || {
        guide.set(Some(FIRST_LEVEL))
    })];
    steps.extend(walk_steps(&to_dip, set_guide, walk(500)));
    steps.push(AutoplayStep::new(500.0, move || {
        baseline_index.set(DIP_LEVEL)
    }));
    steps.extend(walk_steps(&to_peak, set_guide, walk(1900)));
    steps.push(AutoplayStep::new(500.0, move || {
        baseline_index.set(PEAK_LEVEL)
    }));
    steps.extend(walk_steps(&back_to_first, set_guide, walk(1900)));
    steps.push(AutoplayStep::new(500.0, move || {
        baseline_index.set(FIRST_LEVEL)
    }));
    steps.push(AutoplayStep::new(1200.0, move || guide.set(None)));
    steps.push(AutoplayStep::new(800.0, hold));
    let options = AutoplayOptions::new().loop_after(1800.0).on_reset(move || {
        baseline_index.set(FIRST_LEVEL);
        guide.set(None);
    });
    let demo = use_chart_demo(steps, options);
    let guide_index = Signal::derive(move || {
        let is_demonstrating = demo.is_autoplaying.get();
        while_demonstrating(is_demonstrating, guide.get())
    });
    let change_baseline = Callback::new(move |index: usize| baseline_index.set(index));
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[23.5rem] w-full max-w-[34rem]">
            <BaselineChart
                baseline_index=baseline_index
                on_baseline_change=change_baseline
                guide_index=guide_index
            />
        </div>
    }
}
