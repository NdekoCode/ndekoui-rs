//! A media player's clock, as ndekoui's `media-clock`: the time shown, and
//! the same time read aloud.

/// The clock shown: 0:07, 1:04, 12:30. Seconds are whole, cut down, and
/// never below zero.
pub fn format_clock(milliseconds: f64) -> String {
    let (minutes, seconds) = minutes_and_seconds_of(milliseconds);
    format!("{minutes}:{seconds:02}")
}

/// The clock read aloud: 7 seconds, 1 minute 4 seconds.
pub fn spoken_clock_of(milliseconds: f64) -> String {
    let (minutes, seconds) = minutes_and_seconds_of(milliseconds);
    let seconds_word = plural_of(seconds, "second");
    if minutes == 0 {
        return format!("{seconds} {seconds_word}");
    }
    let minutes_word = plural_of(minutes, "minute");
    format!("{minutes} {minutes_word} {seconds} {seconds_word}")
}

/// Whole minutes and the seconds left, from whole seconds never below zero.
fn minutes_and_seconds_of(milliseconds: f64) -> (u64, u64) {
    let whole_seconds = (milliseconds / 1000.0).floor();
    let bounded = whole_seconds.max(0.0);
    let total_seconds = bounded as u64;
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    (minutes, seconds)
}

fn plural_of(count: u64, word: &str) -> String {
    if count == 1 {
        return word.to_string();
    }
    format!("{word}s")
}
