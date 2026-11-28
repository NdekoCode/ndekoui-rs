//! The plans of endless keyframe loops.

use ndekoui_core::motion::{EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue};

fn breath(delay: f64) -> LoopTiming {
    LoopTiming {
        duration: 1.2,
        ease: EASE_IN_OUT,
        delay,
    }
}

#[test]
fn opacity_eases_over_the_whole_round() {
    let values = [LoopValue::Opacity(vec![0.3, 1.0, 0.3])];
    let plan = KeyframeLoop::new(&values, breath(0.32));
    let track = &plan.tracks[0];
    assert_eq!(plan.tracks.len(), 1);
    assert_eq!(track.property, "opacity");
    assert_eq!(track.values, ["0.3", "1", "0.3"]);
    assert_eq!(track.keyframe_easing, None);
    assert_eq!(track.easing, "cubic-bezier(0.42, 0, 0.58, 1)");
    assert_eq!(track.duration_ms, 1200.0);
    assert_eq!(track.delay_ms, 320.0);
}

#[test]
fn a_scale_eases_between_each_pair_of_keyframes() {
    let values = [
        LoopValue::Opacity(vec![0.45, 1.0, 0.45]),
        LoopValue::Scale(vec![0.85, 1.0, 0.85]),
    ];
    let plan = KeyframeLoop::new(&values, breath(0.0));
    let track = &plan.tracks[1];
    assert_eq!(plan.tracks.len(), 2);
    assert_eq!(track.property, "transform");
    assert_eq!(track.values, ["scale(0.85)", "none", "scale(0.85)"]);
    let keyframe_easing = track.keyframe_easing.as_deref();
    assert_eq!(keyframe_easing, Some("cubic-bezier(0.42, 0, 0.58, 1)"));
    assert_eq!(track.easing, "linear");
}

#[test]
fn scales_join_in_one_transform_in_motions_order() {
    let values = [
        LoopValue::ScaleY(vec![0.4, 1.0]),
        LoopValue::Scale(vec![0.5, 0.5]),
    ];
    let plan = KeyframeLoop::new(&values, breath(0.0));
    let track = &plan.tracks[0];
    assert_eq!(track.values, ["scale(0.5) scaleY(0.4)", "scale(0.5)"]);
}

#[test]
fn nothing_to_move_plays_nothing() {
    let plan = KeyframeLoop::new(&[], breath(0.0));
    assert_eq!(plan, KeyframeLoop::still());
    assert_eq!(plan.script(), "[]");
}

#[test]
fn the_script_repeats_forever_and_holds_through_the_delay() {
    let values = [
        LoopValue::ScaleY(vec![0.4, 1.0, 0.4]),
        LoopValue::Opacity(vec![0.5, 1.0, 0.5]),
    ];
    let plan = KeyframeLoop::new(&values, breath(0.16));
    let script = plan.script();
    let opacity = "[[{\"opacity\":\"0.5\"},{\"opacity\":\"1\"},{\"opacity\":\"0.5\"}],{\"duration\":1200,\"delay\":160,\"easing\":\"cubic-bezier(0.42, 0, 0.58, 1)\",\"fill\":\"both\",\"iterations\":Infinity}]";
    let transform_start =
        "[[{\"transform\":\"scaleY(0.4)\",\"easing\":\"cubic-bezier(0.42, 0, 0.58, 1)\"}";
    let transform_options = "{\"duration\":1200,\"delay\":160,\"easing\":\"linear\",\"fill\":\"both\",\"iterations\":Infinity}";
    assert!(script.starts_with(&format!("[{opacity},")));
    assert!(script.contains(transform_start));
    assert!(script.ends_with(&format!("{transform_options}]]")));
}
