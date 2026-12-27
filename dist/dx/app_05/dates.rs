const DAYS_TO_1970: i32 = 719_468;

const DAYS_PER_ERA: i32 = 146_097;

const FIRST_MONDAY: i32 = 20_773;

const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CivilDate {
    pub year: i32,
    pub month: usize,
    pub day: i32,
}

pub fn date_of(day: i32) -> CivilDate {
    let shifted = day + FIRST_MONDAY + DAYS_TO_1970;
    let era = shifted.div_euclid(DAYS_PER_ERA);
    let day_of_era = shifted.rem_euclid(DAYS_PER_ERA);
    let leap_shift = day_of_era / 1460 - day_of_era / 36_524 + day_of_era / 146_096;
    let year_of_era = (day_of_era - leap_shift) / 365;
    let days_before = 365 * year_of_era + year_of_era / 4 - year_of_era / 100;
    let day_of_year = day_of_era - days_before;
    let march_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * march_month + 2) / 5 + 1;
    let month = (march_month + 2) % 12;
    let is_after_december = month < 2;
    let year = year_of_era + era * 400 + i32::from(is_after_december);
    CivilDate {
        year,
        month: month as usize,
        day,
    }
}

pub fn weekday_of(day: i32) -> usize {
    day.rem_euclid(7) as usize
}

pub fn week_start_of(day: i32) -> i32 {
    day - day.rem_euclid(7)
}

pub fn weekday_name_of(day: i32) -> &'static str {
    WEEKDAYS[weekday_of(day)]
}

pub fn short_weekday_of(day: i32) -> &'static str {
    let name = weekday_name_of(day);
    &name[..3]
}

pub fn month_title_of(day: i32) -> String {
    let date = date_of(day);
    format!("{} {}", MONTHS[date.month], date.year)
}

pub fn short_date_of(day: i32) -> String {
    let date = date_of(day);
    let month = &MONTHS[date.month][..3];
    format!("{} {} {month}", short_weekday_of(day), date.day)
}

pub fn long_date_of(day: i32) -> String {
    let date = date_of(day);
    let month = MONTHS[date.month];
    format!("{} {} {month}", weekday_name_of(day), date.day)
}

pub fn month_start_of(day: i32) -> i32 {
    day - date_of(day).day + 1
}

pub fn month_cells(day: i32) -> Vec<i32> {
    let first = week_start_of(month_start_of(day));
    (first..first + 42).collect()
}

pub fn next_month_of(day: i32) -> i32 {
    month_start_of(month_start_of(day) + 31)
}

pub fn previous_month_of(day: i32) -> i32 {
    month_start_of(month_start_of(day) - 1)
}

pub fn clock_of(minutes: u16) -> String {
    let hours = minutes / 60;
    let rest = minutes % 60;
    format!("{hours:02}:{rest:02}")
}

pub fn minutes_from(clock: &str) -> Option<u16> {
    let (hours, rest) = clock.split_once(':')?;
    let hours = hours.parse::<u16>().ok()?;
    let rest = rest.get(..2)?.parse::<u16>().ok()?;
    let is_real = hours < 24 && rest < 60;
    is_real.then_some(hours * 60 + rest)
}
