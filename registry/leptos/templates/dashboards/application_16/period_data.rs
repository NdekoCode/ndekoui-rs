use std::f64::consts::PI;
use std::sync::LazyLock;

use ndekoui_leptos::js_sin;

use super::data::{
    CAMPAIGNS, CHANNELS, Campaign, ChannelId, GOALS, GoalId, PeriodId, STAGES, period_of,
};
use super::format::{change_words_of, percent_change_of};

/// Twenty-four whole months, November 2024 to October 2026, drawn from fixed seeds: nothing is
/// random between two renders.
const HISTORY_MONTHS: usize = 24;

/// The bar chart always holds twelve month slots; a shorter period fills the last ones.
pub const BAR_SLOTS: usize = 12;

pub const TRAFFIC_POINTS: usize = 90;

/// The history starts on 1 November 2024: month 0 is the eleventh month of 2024.
const FIRST_YEAR: usize = 2024;

const FIRST_MONTH: usize = 10;

/// 1 November 2024 is a Friday, the fifth day of a week that starts on Monday.
const FIRST_WEEKDAY: usize = 4;

const SHORT_MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Mulberry32, as the React source draws it: the same seed gives the same numbers in [0, 1).
struct SeededRandom {
    state: u32,
}

impl SeededRandom {
    fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    fn next(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x6d2b_79f5);
        let state = self.state;
        let shifted = state ^ (state >> 15);
        let mut mixed = shifted.wrapping_mul(1 | state);
        let folded = mixed ^ (mixed >> 7);
        let product = folded.wrapping_mul(61 | mixed);
        let sum = mixed.wrapping_add(product);
        mixed ^= sum;
        let last = mixed ^ (mixed >> 14);
        f64::from(last) / 4_294_967_296.0
    }
}

fn is_leap_year(year: usize) -> bool {
    let is_fourth = year.is_multiple_of(4);
    let is_century = year.is_multiple_of(100);
    let is_fourth_century = year.is_multiple_of(400);
    let is_plain_leap = is_fourth && !is_century;
    is_plain_leap || is_fourth_century
}

/// The calendar year and the month of the year (0 for January) of a month of the history.
fn calendar_of(month: usize) -> (usize, usize) {
    let counted = FIRST_MONTH + month;
    let year = FIRST_YEAR + counted / 12;
    let month_of_year = counted % 12;
    (year, month_of_year)
}

fn days_in_month_of(month: usize) -> usize {
    let (year, month_of_year) = calendar_of(month);
    match month_of_year {
        1 => {
            if is_leap_year(year) {
                return 29;
            }
            28
        }
        3 | 5 | 8 | 10 => 30,
        _ => 31,
    }
}

/// The day of the history each month starts on, and the day after the last one.
static MONTH_STARTS: LazyLock<Vec<usize>> = LazyLock::new(|| {
    let mut starts = vec![0];
    for month in 0..HISTORY_MONTHS {
        let start = starts[month];
        let length = days_in_month_of(month);
        starts.push(start + length);
    }
    starts
});

fn month_label_of(month: usize) -> &'static str {
    let (_, month_of_year) = calendar_of(month);
    SHORT_MONTHS[month_of_year]
}

fn year_of(month: usize) -> usize {
    let (year, _) = calendar_of(month);
    year
}

/// `Nov 9`: the month and the day of a day of the history.
fn day_label_of(day: usize) -> String {
    let mut month = 0;
    while month + 1 < HISTORY_MONTHS && MONTH_STARTS[month + 1] <= day {
        month += 1;
    }
    let label = month_label_of(month);
    let day_of_month = day - MONTH_STARTS[month] + 1;
    format!("{label} {day_of_month}")
}

/// Saturday and Sunday bring about a quarter fewer visits.
fn rhythm_of(weekday: usize) -> f64 {
    if weekday >= 5 {
        return 0.74;
    }
    1.0
}

fn visits_of_day(day: usize, random: &mut SeededRandom) -> f64 {
    let position = day as f64;
    let trend = 1380.0 + position * 1.15;
    let year_turn = position / 365.0 * PI * 2.0;
    let angle = year_turn - 0.6;
    let season = 1.0 + 0.08 * js_sin(angle);
    let weekday = (day + FIRST_WEEKDAY) % 7;
    let rhythm = rhythm_of(weekday);
    let drawn = random.next();
    let noise = 0.9 + drawn * 0.2;
    let visits = trend * season * rhythm * noise;
    visits.round()
}

static DAILY_VISITS: LazyLock<Vec<f64>> = LazyLock::new(|| {
    let mut random = SeededRandom::new(7);
    let total_days = MONTH_STARTS[HISTORY_MONTHS];
    let mut visits = Vec::new();
    for day in 0..total_days {
        visits.push(visits_of_day(day, &mut random));
    }
    visits
});

struct Growth {
    base: f64,
    growth: f64,
    swing: f64,
    seed: u32,
}

const SEARCH_GROWTH: Growth = Growth {
    base: 9200.0,
    growth: 0.021,
    swing: 0.07,
    seed: 11,
};

const SOCIAL_GROWTH: Growth = Growth {
    base: 5400.0,
    growth: 0.03,
    swing: 0.12,
    seed: 23,
};

const EMAIL_GROWTH: Growth = Growth {
    base: 3900.0,
    growth: 0.014,
    swing: 0.06,
    seed: 37,
};

fn monthly_series(growth: &Growth, phase: f64) -> Vec<f64> {
    let mut random = SeededRandom::new(growth.seed);
    let mut series = Vec::new();
    for month in 0..HISTORY_MONTHS {
        let position = month as f64;
        let rate = 1.0 + growth.growth;
        let trend = growth.base * rate.powf(position);
        let year_turn = position / 12.0 * PI * 2.0;
        let angle = year_turn - phase;
        let season = 1.0 + 0.06 * js_sin(angle);
        let drawn = random.next() - 0.5;
        let noise = 1.0 + drawn * 2.0 * growth.swing;
        let value = trend * season * noise;
        series.push(value.round());
    }
    series
}

/// The clicks of each channel by month, in the order of `CHANNELS`.
static CLICKS: LazyLock<[Vec<f64>; 3]> = LazyLock::new(|| {
    let search = monthly_series(&SEARCH_GROWTH, 0.8);
    let social = monthly_series(&SOCIAL_GROWTH, 1.6);
    let email = monthly_series(&EMAIL_GROWTH, 0.2);
    [search, social, email]
});

fn clicks_of(channel: ChannelId) -> &'static [f64] {
    match channel {
        ChannelId::Search => &CLICKS[0],
        ChannelId::Social => &CLICKS[1],
        ChannelId::Email => &CLICKS[2],
    }
}

const ORIGIN_GROWTH: [Growth; 5] = [
    Growth {
        base: 230.0,
        growth: 0.006,
        swing: 0.08,
        seed: 41,
    },
    Growth {
        base: 64.0,
        growth: 0.045,
        swing: 0.12,
        seed: 43,
    },
    Growth {
        base: 98.0,
        growth: 0.004,
        swing: 0.07,
        seed: 47,
    },
    Growth {
        base: 38.0,
        growth: 0.034,
        swing: 0.1,
        seed: 53,
    },
    Growth {
        base: 52.0,
        growth: 0.0,
        swing: 0.4,
        seed: 59,
    },
];

static LEADS_BY_ORIGIN: LazyLock<Vec<Vec<f64>>> = LazyLock::new(|| {
    let mut series = Vec::new();
    for growth in &ORIGIN_GROWTH {
        series.push(monthly_series(growth, 0.4));
    }
    series
});

struct CampaignMonths {
    spend: Vec<f64>,
    clicks: Vec<f64>,
    leads: Vec<f64>,
}

/// A campaign that has not started contributes nothing; one that has just started ramps up.
fn scale_of(is_running: bool, ramp: f64, noise: f64) -> f64 {
    if !is_running {
        return 0.0;
    }
    ramp * noise
}

fn campaign_months_of(campaign: &Campaign, index: usize) -> CampaignMonths {
    let offset = index as u32 * 7;
    let mut random = SeededRandom::new(101 + offset);
    let first_month = HISTORY_MONTHS - campaign.age_months;
    let mut spend = Vec::new();
    let mut clicks = Vec::new();
    let mut leads = Vec::new();
    for month in 0..HISTORY_MONTHS {
        let is_running = month >= first_month;
        let age = month as f64 - first_month as f64;
        let rising = 0.55 + age * 0.15;
        let ramp = rising.min(1.0);
        let maturity = age.max(0.0);
        let drawn = random.next();
        let noise = 0.9 + drawn * 0.2;
        let scale = scale_of(is_running, ramp, noise);
        let spend_growth = 1.0 + maturity * 0.006;
        let click_growth = 1.0 + maturity * 0.014;
        let lead_growth = 1.0 + maturity * 0.022;
        let month_spend = campaign.monthly_spend * scale * spend_growth;
        let month_clicks = campaign.monthly_clicks * scale * click_growth;
        let month_leads = campaign.monthly_leads * scale * lead_growth;
        spend.push(month_spend.round());
        clicks.push(month_clicks.round());
        leads.push(month_leads.round());
    }
    CampaignMonths {
        spend,
        clicks,
        leads,
    }
}

/// The months of each campaign, in the order of `CAMPAIGNS`.
static CAMPAIGN_MONTHS: LazyLock<Vec<CampaignMonths>> = LazyLock::new(|| {
    let mut months = Vec::new();
    for (index, campaign) in CAMPAIGNS.iter().enumerate() {
        months.push(campaign_months_of(campaign, index));
    }
    months
});

fn sum_of(values: &[f64]) -> f64 {
    let mut total = 0.0;
    for value in values {
        total += value;
    }
    total
}

/// The months a period holds, counted back from the last one: [first, end).
fn window_of(months: usize, shift: usize) -> (usize, usize) {
    let end = HISTORY_MONTHS - shift;
    let first = end - months;
    (first, end)
}

fn months_sum_of(series: &[f64], months: usize, shift: usize) -> f64 {
    let (first, end) = window_of(months, shift);
    sum_of(&series[first..end])
}

fn day_range_of(months: usize, shift: usize) -> (usize, usize) {
    let (first, end) = window_of(months, shift);
    (MONTH_STARTS[first], MONTH_STARTS[end])
}

/// The average of the days that fall in each of `count` equal parts of a span, so any period
/// gives the same number of points.
fn buckets_of(days: &[f64], count: usize) -> Vec<f64> {
    let length = days.len();
    let mut buckets = Vec::new();
    for bucket in 0..count {
        let start = bucket * length / count;
        let raw_end = (bucket + 1) * length / count;
        let end = raw_end.max(start + 1);
        let part = &days[start..end];
        let total = sum_of(part);
        let size = part.len() as f64;
        let average = total / size;
        buckets.push(average);
    }
    buckets
}

#[derive(Clone, Debug, PartialEq)]
pub struct BarSlot {
    pub label: &'static str,
    pub is_present: bool,
    /// The clicks of each channel, in the order of `CHANNELS`.
    pub values: Vec<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoalResult {
    pub actual: f64,
    pub target: f64,
    pub share: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CampaignTotals {
    pub spend: f64,
    pub clicks: f64,
    pub leads: f64,
    pub cost_per_lead: f64,
}

fn cost_per_lead_of(spend: f64, leads: f64) -> f64 {
    if leads == 0.0 {
        return 0.0;
    }
    spend / leads
}

fn totals_of(spend: f64, clicks: f64, leads: f64) -> CampaignTotals {
    let cost_per_lead = cost_per_lead_of(spend, leads);
    CampaignTotals {
        spend,
        clicks,
        leads,
        cost_per_lead,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PeriodData {
    pub months: usize,
    pub range_label: String,
    pub total_visits: f64,
    pub visits_change: String,
    pub traffic: Vec<f64>,
    pub previous_traffic: Vec<f64>,
    pub bucket_labels: Vec<String>,
    pub bars: Vec<BarSlot>,
    pub largest_bar: f64,
    pub leads: Vec<f64>,
    pub total_leads: f64,
    pub leads_change: String,
    pub goals: Vec<GoalResult>,
    pub funnel: Vec<f64>,
    /// The totals of each campaign, in the order of `CAMPAIGNS`.
    campaigns: Vec<CampaignTotals>,
    /// The totals of each channel, in the order of `CHANNELS`.
    groups: Vec<CampaignTotals>,
}

impl PeriodData {
    pub fn campaign_totals(&self, id: &str) -> CampaignTotals {
        let index = CAMPAIGNS.iter().position(|campaign| campaign.id == id);
        let index = index.unwrap_or(0);
        self.campaigns[index]
    }

    pub fn group_totals(&self, channel: ChannelId) -> CampaignTotals {
        let index = CHANNELS
            .iter()
            .position(|candidate| candidate.id == channel);
        let index = index.unwrap_or(0);
        self.groups[index]
    }
}

/// The share of each stage that moves on to the next one, by period.
const FUNNEL_RATES: [[f64; 3]; 3] = [[0.49, 0.38, 0.34], [0.45, 0.35, 0.31], [0.41, 0.32, 0.28]];

const DEMO_SHARE: [f64; 3] = [0.2, 0.18, 0.16];

const SIGNUP_SHARE: [f64; 3] = [0.074, 0.068, 0.06];

fn bars_of(months: usize) -> Vec<BarSlot> {
    let first_slot_month = HISTORY_MONTHS - BAR_SLOTS;
    let first_present = BAR_SLOTS - months;
    let mut bars = Vec::new();
    for slot in 0..BAR_SLOTS {
        let month = first_slot_month + slot;
        let is_present = slot >= first_present;
        let mut values = Vec::new();
        for channel in &CHANNELS {
            let clicks = clicks_of(channel.id);
            values.push(clicks[month]);
        }
        bars.push(BarSlot {
            label: month_label_of(month),
            is_present,
            values,
        });
    }
    bars
}

fn largest_of(values: &[f64]) -> f64 {
    let mut largest = 0.0_f64;
    for value in values {
        largest = largest.max(*value);
    }
    largest
}

fn range_label_of(months: usize) -> String {
    let first = HISTORY_MONTHS - months;
    let last = HISTORY_MONTHS - 1;
    let first_month = month_label_of(first);
    let last_month = month_label_of(last);
    let first_year = year_of(first);
    let last_year = year_of(last);
    if first_year == last_year {
        return format!("{first_month} to {last_month} {last_year}");
    }
    format!("{first_month} {first_year} to {last_month} {last_year}")
}

fn actual_of(goal: GoalId, total_leads: f64, demos: f64, signups: f64) -> f64 {
    match goal {
        GoalId::Leads => total_leads,
        GoalId::Demos => demos,
        GoalId::Signups => signups,
    }
}

fn goal_results_of(
    period: usize,
    months: usize,
    total_leads: f64,
    demo_share: f64,
    signup_share: f64,
) -> Vec<GoalResult> {
    let email_series = clicks_of(ChannelId::Email);
    let email_clicks = months_sum_of(email_series, months, 0);
    let demos = total_leads * demo_share;
    let signups = email_clicks * signup_share;
    let rounded_demos = demos.round();
    let rounded_signups = signups.round();
    let mut results = Vec::new();
    for goal in &GOALS {
        let target = goal.targets[period];
        let actual = actual_of(goal.id, total_leads, rounded_demos, rounded_signups);
        let share = actual / target;
        results.push(GoalResult {
            actual,
            target,
            share,
        });
    }
    results
}

fn campaign_totals_of(months: usize) -> Vec<CampaignTotals> {
    let mut totals = Vec::new();
    for series in CAMPAIGN_MONTHS.iter() {
        let spend = months_sum_of(&series.spend, months, 0);
        let clicks = months_sum_of(&series.clicks, months, 0);
        let leads = months_sum_of(&series.leads, months, 0);
        totals.push(totals_of(spend, clicks, leads));
    }
    totals
}

fn group_totals_of(campaigns: &[CampaignTotals]) -> Vec<CampaignTotals> {
    let mut groups = Vec::new();
    for channel in &CHANNELS {
        let mut spend = 0.0;
        let mut clicks = 0.0;
        let mut leads = 0.0;
        for (campaign, totals) in CAMPAIGNS.iter().zip(campaigns) {
            if campaign.channel != channel.id {
                continue;
            }
            spend += totals.spend;
            clicks += totals.clicks;
            leads += totals.leads;
        }
        groups.push(totals_of(spend, clicks, leads));
    }
    groups
}

fn funnel_of(total_leads: f64, rates: &[f64]) -> Vec<f64> {
    let mut counts = vec![total_leads];
    for rate in rates {
        let before = counts[counts.len() - 1];
        let count = before * rate;
        counts.push(count.round());
    }
    counts.truncate(STAGES.len());
    counts
}

fn build_period_data(id: PeriodId) -> PeriodData {
    let months = period_of(id).months;
    let period = id.index();
    let (current_from, current_to) = day_range_of(months, 0);
    let (before_from, before_to) = day_range_of(months, months);
    let current_days = &DAILY_VISITS[current_from..current_to];
    let previous_days = &DAILY_VISITS[before_from..before_to];
    let total_visits = sum_of(current_days);
    let previous_visits = sum_of(previous_days);
    let visits_percent = percent_change_of(total_visits, previous_visits);
    let reference = format!("the {months} months before");
    let mut bucket_labels = Vec::new();
    for bucket in 0..TRAFFIC_POINTS {
        let offset = bucket * current_days.len() / TRAFFIC_POINTS;
        let day = current_from + offset;
        bucket_labels.push(day_label_of(day));
    }
    let mut leads = Vec::new();
    let mut previous_leads = 0.0;
    for series in LEADS_BY_ORIGIN.iter() {
        leads.push(months_sum_of(series, months, 0));
        previous_leads += months_sum_of(series, months, months);
    }
    let total_leads = sum_of(&leads);
    let leads_percent = percent_change_of(total_leads, previous_leads);
    let bars = bars_of(months);
    let mut present_values = Vec::new();
    for slot in &bars {
        if slot.is_present {
            present_values.extend_from_slice(&slot.values);
        }
    }
    let campaigns = campaign_totals_of(months);
    let groups = group_totals_of(&campaigns);
    PeriodData {
        months,
        range_label: range_label_of(months),
        total_visits,
        visits_change: change_words_of(visits_percent, &reference),
        traffic: buckets_of(current_days, TRAFFIC_POINTS),
        previous_traffic: buckets_of(previous_days, TRAFFIC_POINTS),
        bucket_labels,
        bars,
        largest_bar: largest_of(&present_values),
        leads,
        total_leads,
        leads_change: change_words_of(leads_percent, &reference),
        goals: goal_results_of(
            period,
            months,
            total_leads,
            DEMO_SHARE[period],
            SIGNUP_SHARE[period],
        ),
        funnel: funnel_of(total_leads, &FUNNEL_RATES[period]),
        campaigns,
        groups,
    }
}

/// The data of each period, in the order of `PERIODS`, built once.
static PERIOD_DATA: LazyLock<[PeriodData; 3]> = LazyLock::new(|| {
    [
        build_period_data(PeriodId::ThreeMonths),
        build_period_data(PeriodId::SixMonths),
        build_period_data(PeriodId::TwelveMonths),
    ]
});

pub fn data_of(id: PeriodId) -> &'static PeriodData {
    &PERIOD_DATA[id.index()]
}
