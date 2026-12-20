use std::sync::LazyLock;

use ndekoui_dioxus::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};

use super::data::{BASE_CURVE, COHORTS, CohortSeed, DisplayMode, WEEK_COUNT};

#[derive(Clone, Copy, PartialEq)]
pub struct CohortCell {
    pub week: usize,
    pub retained: u32,
    pub rate: f64,
}

#[derive(PartialEq)]
pub struct Cohort {
    pub id: &'static str,
    pub label: &'static str,
    pub size: u32,
    pub cells: Vec<CohortCell>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct WeekAverage {
    pub rate: f64,
    pub customers: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub cohort_index: usize,
    pub week: usize,
}

const SHADE_FLOOR: f64 = 6.0;

const SHADE_RANGE: f64 = 64.0;

/// Later cohorts keep a little more, and each week wobbles a point or two, so the grid reads like
/// real data.
fn drift_of(cohort_index: usize, week: usize) -> f64 {
    let lift = cohort_index as f64 * 0.012;
    let seed = (cohort_index * 7 + week * 13) % 9;
    let wobble = (seed as f64 - 4.0) / 250.0;
    lift + wobble
}

fn rate_of(cohort_index: usize, week: usize) -> f64 {
    if week == 0 {
        return 1.0;
    }
    let drift = drift_of(cohort_index, week);
    let drifted = BASE_CURVE[week] + drift;
    drifted.clamp(0.0, 1.0)
}

fn weeks_available_of(cohort_index: usize) -> usize {
    WEEK_COUNT - cohort_index
}

fn cell_at(seed: &CohortSeed, cohort_index: usize, week: usize) -> CohortCell {
    let rate = rate_of(cohort_index, week);
    let size = f64::from(seed.size);
    let retained = (size * rate).round();
    CohortCell {
        week,
        retained: retained as u32,
        rate: retained / size,
    }
}

fn cohort_of(cohort_index: usize, seed: &'static CohortSeed) -> Cohort {
    let available = weeks_available_of(cohort_index);
    let weeks = 0..available;
    let cells = weeks.map(|week| cell_at(seed, cohort_index, week));
    Cohort {
        id: seed.id,
        label: seed.label,
        size: seed.size,
        cells: cells.collect(),
    }
}

fn cohort_rows_of() -> Vec<Cohort> {
    let seeds = COHORTS.iter().enumerate();
    let rows = seeds.map(|(cohort_index, seed)| cohort_of(cohort_index, seed));
    rows.collect()
}

pub static COHORT_ROWS: LazyLock<Vec<Cohort>> = LazyLock::new(cohort_rows_of);

fn average_of(week: usize) -> WeekAverage {
    let mut retained = 0.0;
    let mut size = 0.0;
    let mut cohort_count = 0.0;
    for cohort in COHORT_ROWS.iter() {
        let Some(cell) = cohort.cells.get(week) else {
            continue;
        };
        retained += f64::from(cell.retained);
        size += f64::from(cohort.size);
        cohort_count += 1.0;
    }
    let per_cohort = retained / cohort_count;
    WeekAverage {
        rate: retained / size,
        customers: per_cohort.round() as u32,
    }
}

fn week_averages_of() -> Vec<WeekAverage> {
    let weeks = 0..WEEK_COUNT;
    let averages = weeks.map(average_of);
    averages.collect()
}

pub static WEEK_AVERAGES: LazyLock<Vec<WeekAverage>> = LazyLock::new(week_averages_of);

/// A count as `Intl.NumberFormat('en-US')` writes it, such as `1,180`.
pub fn format_count(value: u32) -> String {
    let options = NumberFormatOptions::new();
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    let number = f64::from(value);
    format.format(number)
}

pub fn percent_of(rate: f64) -> i32 {
    let percent = rate * 100.0;
    percent.round() as i32
}

pub fn cell_text_of(mode: DisplayMode, rate: f64, customers: u32) -> String {
    if mode == DisplayMode::Customers {
        return format_count(customers);
    }
    let percent = percent_of(rate);
    format!("{percent}%")
}

/// One hue, deeper as more of the cohort stays. Capped so the label keeps its contrast in both
/// themes.
fn shade_of(rate: f64) -> String {
    let mix = SHADE_FLOOR + rate * SHADE_RANGE;
    let rounded = mix.round() as i32;
    format!("color-mix(in oklab, var(--primary) {rounded}%, transparent)")
}

/// The shade of `rate` as an inline background.
pub fn shade_style_of(rate: f64) -> String {
    let shade = shade_of(rate);
    format!("background-color:{shade}")
}

pub fn week_label_of(week: usize) -> String {
    if week == 0 {
        return "Sign-up week".to_string();
    }
    format!("Week {week}")
}

pub fn cell_of(selection: Selection) -> (&'static Cohort, CohortCell) {
    let cohort = &COHORT_ROWS[selection.cohort_index];
    let cell = cohort.cells[selection.week];
    (cohort, cell)
}

fn clamp_week(cohort_index: usize, week: i64) -> usize {
    let available = weeks_available_of(cohort_index);
    let last_week = available as i64 - 1;
    let clamped = week.clamp(0, last_week);
    clamped as usize
}

fn clamp_cohort(cohort_index: i64) -> usize {
    let last_cohort = COHORT_ROWS.len() as i64 - 1;
    let clamped = cohort_index.clamp(0, last_cohort);
    clamped as usize
}

/// The cohort and week the key points to, before they are kept on the grid.
fn raw_target_of(selection: Selection, key: &str) -> Option<(i64, i64)> {
    let cohort_index = selection.cohort_index as i64;
    let week = selection.week as i64;
    match key {
        "ArrowRight" => Some((cohort_index, week + 1)),
        "ArrowLeft" => Some((cohort_index, week - 1)),
        "Home" => Some((cohort_index, 0)),
        "End" => Some((cohort_index, WEEK_COUNT as i64)),
        "ArrowDown" => Some((cohort_index + 1, week)),
        "ArrowUp" => Some((cohort_index - 1, week)),
        _ => None,
    }
}

/// Moves the selection the way the key points, staying on weeks that already happened.
pub fn moved_selection(selection: Selection, key: &str) -> Option<Selection> {
    let (raw_cohort, raw_week) = raw_target_of(selection, key)?;
    let cohort_index = clamp_cohort(raw_cohort);
    let week = clamp_week(cohort_index, raw_week);
    Some(Selection { cohort_index, week })
}

pub fn cell_key_of(selection: Selection) -> String {
    format!("{}-{}", selection.cohort_index, selection.week)
}
