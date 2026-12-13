use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{Icon, IconProps, MinusIcon, TrendingDownIcon, TrendingUpIcon};

use super::parts::chart_card::ChartCard;
use super::parts::data_table::{DataRow, DataTable};
use super::parts::demo::{WalkOptions, walk_steps, while_demonstrating};
use super::parts::format::{
    COUNT_FORMAT, change_words_of, format_count, format_share, format_signed, js_number,
    percent_change_of,
};
use super::parts::scale::{percent_of, sum_of};
use super::parts::streamed_words::StreamedWords;
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::use_word_stream::{
    StreamStatus, StreamTiming, WordStream, arrived_stream_of, spoken_stream_of, text_of,
    use_word_stream, words_of,
};
use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::skeleton::Skeleton;

#[derive(Clone, Copy, Debug, PartialEq)]
struct MetricDriver {
    id: &'static str,
    name: &'static str,
    /// How much of the change this driver accounts for, in the unit of the figure. Below zero when
    /// it pulled the figure down.
    contribution: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Ranked {
    driver: MetricDriver,
    /// Its part of everything that moved, gains and losses alike, from 0 to 1.
    share: f64,
}

/// The largest gain and the largest loss, both as positive sizes.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Reach {
    gain: f64,
    loss: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trend {
    Up,
    Down,
    Level,
}

fn trend_icon_of(trend: Trend) -> Icon {
    match trend {
        Trend::Up => TrendingUpIcon,
        Trend::Down => TrendingDownIcon,
        Trend::Level => MinusIcon,
    }
}

fn trend_of(difference: f64) -> Trend {
    if difference > 0.0 {
        return Trend::Up;
    }
    if difference < 0.0 {
        return Trend::Down;
    }
    Trend::Level
}

fn size_of(driver: &MetricDriver) -> f64 {
    driver.contribution.abs()
}

/// Drivers in the order of how much each one counted, whichever way it pushed.
fn ranked_of(drivers: &[MetricDriver]) -> Vec<Ranked> {
    let sizes: Vec<f64> = drivers.iter().map(size_of).collect();
    let total = sum_of(&sizes);
    let moved = total.max(1.0);
    let mut ranked: Vec<Ranked> = drivers
        .iter()
        .map(|driver| {
            let share = size_of(driver) / moved;
            Ranked {
                driver: *driver,
                share,
            }
        })
        .collect();
    ranked.sort_by(|first, second| second.share.total_cmp(&first.share));
    ranked
}

fn reach_of(drivers: &[MetricDriver]) -> Reach {
    let mut gain: f64 = 0.0;
    let mut loss: f64 = 0.0;
    for driver in drivers {
        gain = gain.max(driver.contribution);
        loss = loss.max(-driver.contribution);
    }
    Reach { gain, loss }
}

fn totals_of(drivers: &[MetricDriver]) -> (f64, f64) {
    let mut gains = 0.0;
    let mut losses = 0.0;
    for driver in drivers {
        gains += driver.contribution.max(0.0);
        losses += driver.contribution.min(0.0);
    }
    (gains, losses)
}

/// Where zero sits between the largest loss on the left and the largest gain on the right.
fn zero_share_of(reach: Reach) -> f64 {
    let span = reach.gain + reach.loss;
    if span == 0.0 {
        return 0.0;
    }
    reach.loss / span
}

fn is_gain(driver: &MetricDriver) -> bool {
    driver.contribution >= 0.0
}

fn tone_of(driver: &MetricDriver) -> &'static str {
    if is_gain(driver) {
        return "bg-primary";
    }
    "bg-destructive"
}

fn side_limit_of(driver: &MetricDriver, reach: Reach) -> f64 {
    if is_gain(driver) {
        return reach.gain;
    }
    reach.loss
}

/// How much of its side a bar leaves empty, as a percentage the fill is slid by.
fn hidden_percent_of(driver: &MetricDriver, reach: Reach) -> f64 {
    let limit = side_limit_of(driver, reach);
    if limit == 0.0 {
        return 100.0;
    }
    let filled = size_of(driver) / limit;
    let hidden = 1.0 - filled;
    hidden * 100.0
}

const SLIDE: &str = "transition-transform duration-300 ease-(--ease-out-strong)";

/// The fill of a gain leaves zero to the right, the fill of a loss to the left.
fn fill_of(gains: bool, zero: &str, hidden: &str) -> AnyView {
    if gains {
        let slot_style = format!("left:{zero}");
        let fill_classes = cn(&["bg-primary absolute inset-0 rounded-e-[4px]", SLIDE]);
        let fill_style = format!("transform:translateX(-{hidden}%)");
        return view! {
            <span class="absolute inset-y-0 right-0 overflow-hidden" style=slot_style>
                <span class=fill_classes style=fill_style></span>
            </span>
        }
        .into_any();
    }
    let slot_style = format!("width:{zero}");
    let fill_classes = cn(&["bg-destructive absolute inset-0 rounded-s-[4px]", SLIDE]);
    let fill_style = format!("transform:translateX({hidden}%)");
    view! {
        <span class="absolute inset-y-0 left-0 overflow-hidden" style=slot_style>
            <span class=fill_classes style=fill_style></span>
        </span>
    }
    .into_any()
}

/// A bar that leaves from zero: to the right for a gain, to the left for a loss. The fill slides out
/// of a slot that clips it, so its rounded end never stretches.
#[component]
fn ContributionBar(driver: MetricDriver, reach: Reach) -> impl IntoView {
    let zero_share = zero_share_of(reach);
    let zero = percent_of(zero_share);
    let hidden = hidden_percent_of(&driver, reach);
    let hidden_text = js_number(hidden);
    let gains = is_gain(&driver);
    let fill = fill_of(gains, &zero, &hidden_text);
    let zero_style = format!("left:{zero}");
    view! {
        <span aria-hidden="true" class="relative block h-3">
            {fill}
            <span class="hairline-l border-foreground/25 absolute -inset-y-1" style=zero_style></span>
        </span>
    }
}

fn lit_row_of(is_lit: bool) -> &'static str {
    if is_lit {
        return "bg-foreground/[0.03]";
    }
    ""
}

const DRIVER_ROW: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/25 aria-pressed:bg-foreground/[0.05] grid w-full cursor-pointer grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-1 rounded-md px-2 py-1.5 text-start text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const DRIVER_ROW_WIDE: &str =
    "@sm:h-8 @sm:grid-cols-[minmax(0,6.5rem)_minmax(0,1fr)_auto] @sm:py-0";

#[component]
fn DriverRow(
    ranked: Ranked,
    reach: Reach,
    #[prop(into)] is_pinned: Signal<bool>,
    /// Its part of the total is the one lit now, whoever pointed at it.
    #[prop(into)]
    is_lit: Signal<bool>,
    on_preview: Callback<Option<&'static str>>,
    on_toggle_pin: Callback<&'static str>,
) -> impl IntoView {
    let driver = ranked.driver;
    let id = driver.id;
    let preview = move || on_preview.run(Some(id));
    let clear_preview = move || on_preview.run(None);
    let pressed = move || is_pinned.get().to_string();
    let classes = move || cn(&[DRIVER_ROW, DRIVER_ROW_WIDE, lit_row_of(is_lit.get())]);
    let signed = format_signed(driver.contribution);
    let share = format_share(ranked.share);
    view! {
        <button
            type="button"
            aria-pressed=pressed
            on:pointerenter=move |_| preview()
            on:pointerleave=move |_| clear_preview()
            on:focus=move |_| preview()
            on:blur=move |_| clear_preview()
            on:click=move |_| on_toggle_pin.run(id)
            class=classes
        >
            <span class="col-start-1 row-start-1 truncate">{driver.name}</span>
            <span class="col-span-2 row-start-2 @sm:col-span-1 @sm:col-start-2 @sm:row-start-1">
                <ContributionBar driver=driver reach=reach />
            </span>
            <span class="col-start-2 row-start-1 flex items-baseline gap-2 tabular-nums @sm:col-start-3">
                <span class="w-9 text-end font-medium">{signed}</span>
                <span class="text-muted-foreground w-8 text-end text-xs">{share}</span>
            </span>
        </button>
    }
}

fn dimmed_of(is_dimmed: bool) -> &'static str {
    if is_dimmed {
        return "opacity-30";
    }
    ""
}

/// A segment is dimmed while another driver is lit.
fn is_dimmed_of(active_id: Option<&str>, id: &str) -> bool {
    let Some(active_id) = active_id else {
        return false;
    };
    active_id != id
}

/// Gains first, then losses, so the bar reads as what was added and what was taken away.
fn gains_first(ranked: &[Ranked]) -> Vec<Ranked> {
    let gains = ranked.iter().filter(|entry| is_gain(&entry.driver));
    let losses = ranked.iter().filter(|entry| !is_gain(&entry.driver));
    gains.chain(losses).copied().collect()
}

/// Everything that moved as one bar, each driver a segment as wide as its share.
#[component]
fn TotalBar(
    ranked: Vec<Ranked>,
    #[prop(into)] active_id: Signal<Option<&'static str>>,
) -> impl IntoView {
    let segments = move || {
        gains_first(&ranked)
            .into_iter()
            .map(|entry| {
                let id = entry.driver.id;
                let tone = tone_of(&entry.driver);
                let classes = move || {
                    let is_dimmed = is_dimmed_of(active_id.get(), id);
                    cn(&[
                        "min-w-0.5 basis-0 rounded-[2px] transition-opacity duration-150",
                        tone,
                        dimmed_of(is_dimmed),
                    ])
                };
                let grow = js_number(entry.share);
                let style = format!("flex-grow:{grow}");
                view! { <span class=classes style=style></span> }
            })
            .collect_view()
    };
    view! {
        <span aria-hidden="true" class="flex h-2.5 gap-0.5">
            {segments}
        </span>
    }
}

fn labels_of(explanation: &WordStream) -> MorphLabels {
    if explanation.words.is_empty() {
        return MorphLabels::new("Explain", "Reading", "Read");
    }
    MorphLabels::new("Regenerate", "Reading", "Read")
}

fn button_state_of(explanation: &WordStream) -> MorphState {
    let is_thinking = explanation.status == StreamStatus::Thinking;
    let is_streaming = explanation.status == StreamStatus::Streaming;
    if is_thinking || is_streaming {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn status_of(explanation: &WordStream) -> StreamStatus {
    explanation.status
}

fn has_text_of(explanation: &WordStream) -> bool {
    !explanation.words.is_empty()
}

fn words_in(explanation: &WordStream) -> Vec<String> {
    explanation.words.clone()
}

fn shown_of(explanation: &WordStream) -> usize {
    explanation.shown
}

#[component]
fn WhyItMoved(
    #[prop(into)] explanation: Signal<WordStream>,
    on_explain: Callback<()>,
    #[prop(into)] is_explain_pressed: Signal<bool>,
) -> impl IntoView {
    let status = Memo::new(move |_| explanation.with(status_of));
    let is_idle = Memo::new(move |_| status.get() == StreamStatus::Idle);
    let is_thinking = Memo::new(move |_| status.get() == StreamStatus::Thinking);
    let is_streaming = Memo::new(move |_| status.get() == StreamStatus::Streaming);
    let has_words = Memo::new(move |_| {
        let idle = is_idle.get();
        let thinking = is_thinking.get();
        !idle && !thinking
    });
    let has_text = Memo::new(move |_| explanation.with(has_text_of));
    let text = Memo::new(move |_| explanation.with(text_of));
    let words = Memo::new(move |_| explanation.with(words_in));
    let shown = Memo::new(move |_| explanation.with(shown_of));
    let state = Signal::derive(move || explanation.with(button_state_of));
    let labels = Signal::derive(move || explanation.with(labels_of));
    let button_classes = Signal::derive(move || {
        let is_pressed = is_explain_pressed.get();
        pressed_quiet_of(is_pressed).to_string()
    });
    let explain = Callback::new(move |_: MouseEvent| on_explain.run(()));
    let prompt = move || {
        is_idle.get().then(|| {
            view! { <p class="text-muted-foreground">"Ask for a reading of what moved this figure"</p> }
        })
    };
    let kept_room = move || {
        has_text.get().then(|| {
            view! {
                <p aria-hidden="true" class="invisible col-start-1 row-start-1">
                    {text}
                </p>
            }
        })
    };
    let placeholder = move || {
        is_thinking.get().then(|| {
            view! {
                <div class="col-start-1 row-start-1 flex flex-col gap-2 pt-1">
                    <Skeleton class="h-3 w-full" />
                    <Skeleton class="h-3 w-4/5" />
                </div>
            }
        })
    };
    let reading = move || {
        has_words.get().then(|| {
            view! {
                <p class="col-start-1 row-start-1">
                    <StreamedWords words=words shown=shown is_streaming=is_streaming />
                </p>
            }
        })
    };
    view! {
        <div class="bg-foreground/[0.04] flex flex-col gap-2 rounded-lg p-3">
            <div class="flex items-center justify-between gap-2">
                <h4 class="text-xs font-medium">"Why it moved"</h4>
                <MorphButton
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    state=state
                    labels=labels
                    on_click=explain
                    class=button_classes
                />
            </div>
            <div class="grid min-h-[3.75rem] text-[13px] leading-5 text-pretty">
                {prompt}
                {kept_room}
                {placeholder}
                {reading}
            </div>
        </div>
    }
    .into_any()
}

/// What a person points at comes first, then what they pinned, then what was lit from outside.
fn active_id_of(
    preview: Option<&'static str>,
    pinned: Option<&'static str>,
    spotlight: Option<&'static str>,
) -> Option<&'static str> {
    preview.or(pinned).or(spotlight)
}

fn active_of(ranked: &[Ranked], active_id: Option<&str>) -> Option<Ranked> {
    let found = ranked
        .iter()
        .find(|entry| Some(entry.driver.id) == active_id);
    found.copied()
}

fn caption_of(active: Option<&Ranked>, drivers: &[MetricDriver], unit: &str) -> String {
    if let Some(active) = active {
        let amount = format_signed(active.driver.contribution);
        let share = format_share(active.share);
        let name = active.driver.name;
        return format!("{name}: {amount} {unit}, {share} of what moved");
    }
    let (gains, losses) = totals_of(drivers);
    let gains = format_signed(gains);
    let losses = format_signed(losses);
    format!("Gains {gains} · Losses {losses}")
}

fn toggled_of(current: Option<&'static str>, id: &'static str) -> Option<&'static str> {
    if current == Some(id) {
        return None;
    }
    Some(id)
}

fn row_of(entry: &Ranked) -> DataRow {
    let contribution = format_signed(entry.driver.contribution);
    let share = format_share(entry.share);
    DataRow {
        id: entry.driver.id.to_string(),
        label: entry.driver.name.to_string(),
        cells: vec![contribution, share],
    }
}

/// A figure, how it changed on the one before, and the drivers that moved it, each one ranked by
/// how much it counted. A reading of the change arrives word by word on request.
#[component]
fn MetricExplainer(
    #[prop(into)] title: String,
    value: f64,
    previous: f64,
    /// What the figure counts, in the plural: "teams".
    #[prop(into)]
    unit: String,
    /// What the figure is compared with: "last week".
    #[prop(into)]
    reference: String,
    drivers: Vec<MetricDriver>,
    /// The reading of the change, as it arrives from the model.
    #[prop(into)]
    explanation: Signal<WordStream>,
    /// Explain, then Regenerate once a reading is there.
    on_explain: Callback<()>,
    /// Lights a driver from outside, for a demonstration or a control beside the piece.
    #[prop(into, optional)]
    spotlight_id: Signal<Option<&'static str>>,
    /// Shows the button held down, for a demonstration that presses it.
    #[prop(into, optional)]
    is_explain_pressed: Signal<bool>,
) -> impl IntoView {
    let preview_id = RwSignal::new(None::<&'static str>);
    let pinned_id = RwSignal::new(None::<&'static str>);
    let has_asked = RwSignal::new(false);
    let difference = value - previous;
    let percent = percent_change_of(value, previous);
    let change = change_words_of(percent, &reference);
    let trend = trend_of(difference);
    let trend_icon = trend_icon_of(trend);
    let ranked = ranked_of(&drivers);
    let reach = reach_of(&drivers);
    let figure = format_count(value);
    let driver_count = drivers.len();
    let summary = format!(
        "{figure} {unit}, {change}, with {driver_count} drivers ranked by how much each one counted."
    );
    let rows: Vec<DataRow> = ranked.iter().map(row_of).collect();
    let table_caption = format!("What moved {title}");
    let columns = vec![
        String::from("Driver"),
        format!("Contribution in {unit}"),
        String::from("Share of what moved"),
    ];
    let signed_difference = format_signed(difference);
    let change_text = format!("{change} ");
    let difference_text = format!("({signed_difference})");
    let icon_classes = String::from("size-3.5 shrink-0");
    let icon = trend_icon(IconProps::builder().class(icon_classes).build());
    let ranked = StoredValue::new(ranked);
    let drivers = StoredValue::new(drivers);
    let unit = StoredValue::new(unit);
    let active_id = Memo::new(move |_| {
        let preview = preview_id.get();
        let pinned = pinned_id.get();
        let spotlight = spotlight_id.get();
        active_id_of(preview, pinned, spotlight)
    });
    let active = Memo::new(move |_| {
        let id = active_id.get();
        ranked.with_value(|ranked| active_of(ranked, id))
    });
    let caption = move || {
        let active = active.get();
        let unit = unit.get_value();
        drivers.with_value(|drivers| caption_of(active.as_ref(), drivers, &unit))
    };
    let spoken = Signal::derive(move || {
        let reading = explanation.with(spoken_stream_of);
        let is_demonstrating = !has_asked.get();
        spoken_unless(is_demonstrating, &reading).to_string()
    });
    // A reading is said aloud once a person has asked for one: a demonstration stays silent.
    let explain_by_hand = Callback::new(move |()| {
        has_asked.set(true);
        on_explain.run(());
    });
    let preview = Callback::new(move |id: Option<&'static str>| preview_id.set(id));
    let toggle_pin = Callback::new(move |id: &'static str| {
        pinned_id.update(|current| *current = toggled_of(*current, id));
    });
    let driver_rows = move || {
        ranked.with_value(|ranked| {
            ranked
                .iter()
                .map(|entry| {
                    let entry = *entry;
                    let id = entry.driver.id;
                    let is_pinned = Signal::derive(move || pinned_id.get() == Some(id));
                    let is_lit = Signal::derive(move || active_id.get() == Some(id));
                    view! {
                        <li>
                            <DriverRow
                                ranked=entry
                                reach=reach
                                is_pinned=is_pinned
                                is_lit=is_lit
                                on_preview=preview
                                on_toggle_pin=toggle_pin
                            />
                        </li>
                    }
                })
                .collect_view()
        })
    };
    let unit_text = unit.get_value();
    view! {
        <ChartCard title=title note="Illustrative" summary=summary class="w-full">
            <div class="flex flex-col gap-1">
                <p class="flex flex-wrap items-baseline gap-x-2">
                    <MotionNumber
                        value=value
                        format=COUNT_FORMAT
                        class="text-[28px] leading-9 font-semibold"
                    />
                    <span class="text-muted-foreground text-[13px]">{unit_text}</span>
                </p>
                <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                    {icon}
                    <span>
                        {change_text}
                        <span class="tabular-nums">{difference_text}</span>
                    </span>
                </p>
            </div>
            <WhyItMoved
                explanation=explanation
                on_explain=explain_by_hand
                is_explain_pressed=is_explain_pressed
            />
            <div class="flex flex-col gap-1.5">
                <TotalBar ranked=ranked.get_value() active_id=active_id />
                <p class="text-muted-foreground min-h-8 text-xs text-pretty tabular-nums @sm:min-h-0">
                    {caption}
                </p>
            </div>
            <div class="flex flex-col gap-1">
                <h4 class="text-xs font-medium">"What moved it"</h4>
                <ul class="-mx-2 flex flex-col">{driver_rows}</ul>
            </div>
            <LiveRegion message=spoken />
            <DataTable caption=table_caption columns=columns rows=rows />
        </ChartCard>
    }
    .into_any()
}

const DRIVERS: [MetricDriver; 5] = [
    MetricDriver {
        id: "signups",
        name: "New signups",
        contribution: 48.0,
    },
    MetricDriver {
        id: "returning",
        name: "Returning teams",
        contribution: 39.0,
    },
    MetricDriver {
        id: "mobile",
        name: "Mobile release",
        contribution: 21.0,
    },
    MetricDriver {
        id: "season",
        name: "Seasonal dip",
        contribution: -18.0,
    },
    MetricDriver {
        id: "trials",
        name: "Trials that ended",
        contribution: -15.0,
    },
];

const ACTIVE_TEAMS: f64 = 1284.0;

const READINGS: [&str; 2] = [
    "Most of the lift came from new signups after the launch on Tuesday, and from teams that came back once the mobile release fixed sign-in. A seasonal dip and a handful of trials that ended held the week back by 33 teams.",
    "New signups and returning teams added 87 active teams between them, and the mobile release brought 21 more. Without the seasonal dip and the trials that ended, the week would have closed 33 teams higher.",
];

const THINK_MS: u64 = 900;

const WORD_MS: u64 = 55;

const EXPLAIN: &str = "explain";

fn driver_id_of(driver: &MetricDriver) -> &'static str {
    driver.id
}

fn contribution_of(driver: &MetricDriver) -> f64 {
    driver.contribution
}

fn teams_last_week() -> f64 {
    let contributions: Vec<f64> = DRIVERS.iter().map(contribution_of).collect();
    let moved = sum_of(&contributions);
    ACTIVE_TEAMS - moved
}

/// The round waits for the last word of the second reading, then leaves it time to be read.
fn read_after_ms() -> u64 {
    let second_reading_words = words_of(READINGS[1]);
    let writing_ms = second_reading_words.len() as u64 * WORD_MS;
    THINK_MS + writing_ms + 2000
}

/// A weekly figure explained: what moved it, ranked, and a reading of the change that streams in
/// on request.
#[component]
pub fn Chart07() -> impl IntoView {
    let turn = RwSignal::new(0_usize);
    let spotlight = RwSignal::new(None::<&'static str>);
    let streamer = use_word_stream(arrived_stream_of(READINGS[0]));
    let (pressed, press) = use_press::<&'static str>();
    let timing = StreamTiming {
        think_ms: THINK_MS,
        word_ms: WORD_MS,
    };
    let explain = move || {
        let following = turn.get_untracked() + 1;
        let next = following % READINGS.len();
        turn.set(next);
        streamer.start(READINGS[next], timing);
    };
    let reset_demo = move || {
        turn.set(0);
        spotlight.set(None);
        let first_reading = arrived_stream_of(READINGS[0]);
        streamer.show(first_reading);
    };
    let set_spotlight = move |id: &'static str| spotlight.set(Some(id));
    let driver_ids: Vec<&'static str> = DRIVERS.iter().map(driver_id_of).collect();
    let walk = WalkOptions {
        start_after: 1300,
        step_ms: 750,
    };
    let press_lead = PRESS_LEAD_MS as f64;
    let read_after = read_after_ms() as f64;
    let mut steps = walk_steps(&driver_ids, set_spotlight, walk);
    steps.push(AutoplayStep::new(900.0, move || spotlight.set(None)));
    steps.push(AutoplayStep::new(600.0, move || press.run(EXPLAIN)));
    steps.push(AutoplayStep::new(press_lead, explain));
    steps.push(AutoplayStep::new(read_after, hold));
    let options = AutoplayOptions::new()
        .loop_after(1600.0)
        .on_reset(reset_demo);
    let demo = use_chart_demo(steps, options);
    let spotlight_id = Signal::derive(move || {
        let is_demonstrating = demo.is_autoplaying.get();
        while_demonstrating(is_demonstrating, spotlight.get())
    });
    let is_explain_pressed = Signal::derive(move || pressed.get() == Some(EXPLAIN));
    let on_explain = Callback::new(move |()| explain());
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[32.5rem] w-full max-w-[30rem]">
            <MetricExplainer
                title="Weekly active teams"
                value=ACTIVE_TEAMS
                previous=teams_last_week()
                unit="teams"
                reference="last week"
                drivers=DRIVERS.to_vec()
                explanation=streamer.stream()
                on_explain=on_explain
                spotlight_id=spotlight_id
                is_explain_pressed=is_explain_pressed
            />
        </div>
    }
}
