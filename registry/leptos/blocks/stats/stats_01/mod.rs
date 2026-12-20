pub mod data;
pub mod figure_cell;
pub mod period_switch;
pub mod proofs;

use leptos::html::Section;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChartBarIcon, InfoIcon};

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;

use self::data::{
    DRAFTS, EDIT_BUCKETS, EDIT_SHARES, FIGURES, Figure, FigureId, HANDOFF, HANDOFF_BY_WEEKDAY,
    PeriodId, REPLY, REPLY_TREND, REPLY_TREND_MAX, SECTION, WEEKDAYS, period_of,
};
use self::figure_cell::FigureCell;
use self::period_switch::PeriodSwitch;
use self::proofs::{Distribution, TrendLine, WeekdayBars};

const LOOP_AFTER_MS: f64 = 2200.0;

fn formatted_of(figure: &Figure, value: f64) -> String {
    let digits = usize::from(figure.fraction_digits);
    let figure_text = format!("{value:.digits$}");
    format!("{figure_text}{}", figure.suffix)
}

fn minutes_of(value: f64) -> String {
    formatted_of(&REPLY, value)
}

fn spoken_figure_of(figure: &Figure, period: PeriodId) -> String {
    let reading = figure.readings.of(period);
    let value = formatted_of(figure, reading.value);
    format!("{} {value}", figure.label)
}

fn spoken_period_of(id: PeriodId) -> String {
    let period = period_of(id);
    let figures: Vec<String> = FIGURES
        .iter()
        .map(|figure| spoken_figure_of(figure, id))
        .collect();
    let figures_line = figures.join(". ");
    format!("Showing {}. {figures_line}", period.spoken)
}

fn trend_caption_of(point_name: &str) -> String {
    let unit = point_name.to_lowercase();
    format!("{} by {unit}, illustrative", REPLY.label)
}

/// Three headline figures with the proof drawn under each, a switch between
/// two periods that rolls the numbers and glides the proofs, and a
/// demonstration that lights each comparison in turn.
#[component]
pub fn Stats01() -> impl IntoView {
    let period = RwSignal::new(PeriodId::Days90);
    let lit_id: RwSignal<Option<FigureId>> = RwSignal::new(None);
    let message = RwSignal::new(String::new());
    let (pressed, press) = use_press::<PeriodId>();
    let point_name = Signal::derive(move || {
        let shown_period = period_of(period.get());
        shown_period.trend_point_name
    });
    let trend_caption = Signal::derive(move || trend_caption_of(point_name.get()));
    let reset_demonstration = move || {
        period.set(PeriodId::Days90);
        lit_id.set(None);
    };
    let lead = PRESS_LEAD_MS as f64;
    let steps = vec![
        AutoplayStep::new(2400.0, move || press.run(PeriodId::Months12)),
        AutoplayStep::new(lead, move || period.set(PeriodId::Months12)),
        AutoplayStep::new(2600.0, move || lit_id.set(Some(FigureId::Handoff))),
        AutoplayStep::new(2600.0, move || lit_id.set(None)),
        AutoplayStep::new(1400.0, move || press.run(PeriodId::Days90)),
        AutoplayStep::new(lead, move || period.set(PeriodId::Days90)),
        AutoplayStep::new(2600.0, move || lit_id.set(Some(FigureId::Reply))),
        AutoplayStep::new(2600.0, move || lit_id.set(None)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(reset_demonstration);
    let autoplay = use_autoplay::<Section>(steps, options);
    let is_autoplaying = autoplay.is_autoplaying;
    // A comparison the demonstration showed is not left behind once a person
    // takes over.
    let is_lit = move |id: FigureId| {
        Signal::derive(move || {
            let is_shown_by_demonstration = lit_id.get() == Some(id);
            is_autoplaying.get() && is_shown_by_demonstration
        })
    };
    let pick_period = Callback::new(move |next: PeriodId| {
        period.set(next);
        message.set(spoken_period_of(next));
    });
    let value = Signal::from(period);
    let reply_reading = Signal::derive(move || REPLY.readings.of(period.get()));
    let handoff_reading = Signal::derive(move || HANDOFF.readings.of(period.get()));
    let drafts_reading = Signal::derive(move || DRAFTS.readings.of(period.get()));
    let reply_trend = Signal::derive(move || REPLY_TREND.of(period.get()));
    let handoff_by_weekday = Signal::derive(move || HANDOFF_BY_WEEKDAY.of(period.get()));
    let edit_shares = Signal::derive(move || EDIT_SHARES.of(period.get()));
    let weekday_caption = format!("{} by day of the week, illustrative", HANDOFF.label);

    view! {
        <section node_ref=autoplay.node_ref class="@container">
            <div class="mx-auto flex max-w-6xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24 @5xl:px-8">
                <header class="flex flex-wrap items-end justify-between gap-x-6 gap-y-4">
                    <div class="flex max-w-2xl flex-col gap-3">
                        <p class="text-primary-ink flex items-center gap-1.5 text-[13px] font-medium">
                            <ChartBarIcon class="size-4" />
                            {SECTION.label}
                        </p>
                        <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">
                            {SECTION.title}
                        </h2>
                        <p class="text-muted-foreground text-base text-pretty">{SECTION.lead}</p>
                    </div>
                    <div class="flex flex-wrap items-center gap-2">
                        <PeriodSwitch value=value pressed=pressed on_value_change=pick_period />
                        <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                    </div>
                </header>
                <div class="flex flex-col gap-4">
                    <div class="grid gap-3 @xl:grid-cols-2 @4xl:grid-cols-4">
                        <FigureCell
                            figure=REPLY
                            reading=reply_reading
                            is_lit=is_lit(FigureId::Reply)
                            class="@xl:col-span-2"
                        >
                            <TrendLine
                                values=reply_trend
                                max=REPLY_TREND_MAX
                                caption=trend_caption
                                point_name=point_name
                                format_value=minutes_of
                            />
                        </FigureCell>
                        <FigureCell
                            figure=HANDOFF
                            reading=handoff_reading
                            is_lit=is_lit(FigureId::Handoff)
                        >
                            <WeekdayBars
                                values=handoff_by_weekday
                                days=WEEKDAYS
                                caption=weekday_caption
                            />
                        </FigureCell>
                        <FigureCell
                            figure=DRAFTS
                            reading=drafts_reading
                            is_lit=is_lit(FigureId::Drafts)
                        >
                            <Distribution
                                values=edit_shares
                                buckets=EDIT_BUCKETS
                                caption="Words changed before a draft is sent, illustrative"
                            />
                        </FigureCell>
                    </div>
                    <p class="text-muted-foreground flex items-start gap-1.5 text-xs text-pretty">
                        <InfoIcon class="mt-px size-3.5 shrink-0" />
                        {SECTION.source}
                    </p>
                </div>
            </div>
            <LiveRegion message=message />
        </section>
    }
}
