//! The press that lets a picked day settle in, for the React Aria
//! calendars.

/// The React Aria calendar cells take no classes from outside, so the
/// press that lets a picked day settle in is applied from the calendar's
/// root.
pub const SETTLING_DAYS: &str = "[&_td>div]:transition-[color,background-color,border-radius,box-shadow,scale] [&_td>div]:ease-(--ease-out-strong) [&_td>[data-pressed]]:scale-90";
