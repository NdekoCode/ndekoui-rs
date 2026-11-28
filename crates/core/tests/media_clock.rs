use ndekoui_core::media_clock::{format_clock, spoken_clock_of};

#[test]
fn the_clock_pads_its_seconds() {
    assert_eq!(format_clock(7_000.0), "0:07");
    assert_eq!(format_clock(64_000.0), "1:04");
    assert_eq!(format_clock(750_000.0), "12:30");
    assert_eq!(format_clock(7_999.0), "0:07");
}

#[test]
fn the_clock_never_goes_below_zero() {
    assert_eq!(format_clock(-3_000.0), "0:00");
    assert_eq!(spoken_clock_of(-3_000.0), "0 seconds");
}

#[test]
fn the_clock_reads_aloud() {
    assert_eq!(spoken_clock_of(7_000.0), "7 seconds");
    assert_eq!(spoken_clock_of(1_000.0), "1 second");
    assert_eq!(spoken_clock_of(64_000.0), "1 minute 4 seconds");
    assert_eq!(spoken_clock_of(121_000.0), "2 minutes 1 second");
}
