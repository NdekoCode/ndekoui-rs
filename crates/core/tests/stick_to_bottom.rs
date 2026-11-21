//! A list that keeps its newest content in view, as use-stick-to-bottom
//! holds a chat to its bottom: it follows the growing content, lets go when
//! the reader scrolls up, and takes hold again near the bottom.

use ndekoui_core::stick_to_bottom::{
    FRAME_DURATION, FrameTime, RunStep, ScrollBehaviour, ScrollElement, ScrollMetrics, ScrollRun,
    ScrollSpring, StickBehaviours, StickState,
};

/// A list 200 pixels tall around 1000 pixels of content, at its top.
const LIST: ScrollMetrics = ScrollMetrics {
    scroll_top: 0.0,
    scroll_height: 1000.0,
    client_height: 200.0,
};

/// The bottom of `LIST`, a pixel short of its end.
const BOTTOM: f64 = 799.0;

/// The content inside `LIST`: its height without the list's padding.
const CONTENT_HEIGHT: f64 = 1000.0;

/// What the chat container asks for: a jump to the first height, then a
/// spring after each growth.
const FOLLOW: StickBehaviours = StickBehaviours {
    initial: ScrollBehaviour::Instant,
    resize: ScrollBehaviour::SMOOTH,
};

/// The most frames a run may take in these tests.
const FRAME_LIMIT: u32 = 600;

/// An element that scrolls as a browser at a pixel ratio of 1: within its
/// content, to whole pixels.
struct FakeList {
    metrics: ScrollMetrics,
}

impl ScrollElement for FakeList {
    fn metrics(&self) -> ScrollMetrics {
        self.metrics
    }

    fn jump_to(&mut self, scroll_top: f64) -> f64 {
        let overflow = self.metrics.scroll_height - self.metrics.client_height;
        let highest = overflow.max(0.0);
        let inside = scroll_top.clamp(0.0, highest);
        let whole = inside.round();
        self.metrics.scroll_top = whole;
        whole
    }
}

fn list_at(scroll_top: f64) -> FakeList {
    let metrics = ScrollMetrics { scroll_top, ..LIST };
    FakeList { metrics }
}

/// The frame `index` frames after the start, with the wall clock along.
fn frame_at(index: u32) -> FrameTime {
    let count = f64::from(index);
    let tick = count * FRAME_DURATION;
    FrameTime {
        now: tick,
        tick,
        is_selecting: false,
    }
}

/// Plays a run from frame `first` until it ends, and gives how it ended
/// with the frame after its last.
fn play(
    run: &mut ScrollRun,
    stick: &mut StickState,
    list: &mut FakeList,
    first: u32,
) -> (RunStep, u32) {
    let mut index = first;
    while index < first + FRAME_LIMIT {
        let time = frame_at(index);
        let step = run.frame(stick, time, ScrollBehaviour::SMOOTH, list);
        index += 1;
        let is_next = step == RunStep::Next;
        if !is_next {
            return (step, index);
        }
    }
    panic!("the run should end within {FRAME_LIMIT} frames");
}

/// Scrolls the list as a reader does, and settles the scroll event.
fn scroll_by_reader(stick: &mut StickState, list: &mut FakeList, scroll_top: f64) {
    list.metrics.scroll_top = scroll_top;
    let note = stick.note_scroll(list);
    stick.settle_scroll(note, false, list);
}

/// A list held at its bottom, with the content's first height read and
/// the scroll event of the jump down settled.
fn held_list() -> (StickState, FakeList) {
    let mut stick = StickState::new(true);
    let mut list = list_at(0.0);
    let resize = stick.resize(CONTENT_HEIGHT, FOLLOW, 0.0, &mut list);
    let mut run = resize
        .run
        .expect("the first height should scroll to the bottom");
    let (step, _) = play(&mut run, &mut stick, &mut list, 1);
    assert_eq!(step, RunStep::Done(true));
    assert_eq!(list.metrics.scroll_top, BOTTOM);
    let note = stick.note_scroll(&list);
    stick.settle_scroll(note, false, &mut list);
    stick.rest_after_run();
    (stick, list)
}

#[test]
fn the_bottom_is_a_pixel_short_of_the_end() {
    let near = ScrollMetrics {
        scroll_top: 730.0,
        ..LIST
    };
    assert_eq!(near.target_scroll_top(), BOTTOM);
    assert_eq!(near.scroll_difference(), 69.0);
    assert!(near.is_near_bottom());

    let far = ScrollMetrics {
        scroll_top: 700.0,
        ..LIST
    };
    assert!(!far.is_near_bottom());

    let short = ScrollMetrics {
        scroll_top: 0.0,
        scroll_height: 150.0,
        client_height: 200.0,
    };
    assert_eq!(short.target_scroll_top(), -51.0);
    assert_eq!(short.calculated_target_scroll_top(), 0.0);
    assert!(short.is_near_bottom());
}

#[test]
fn the_spring_keeps_part_of_its_speed_and_pulls_by_the_distance() {
    let spring = ScrollSpring::DEFAULT;

    let first = spring.velocity_after(0.0, 100.0);
    assert!((first - 4.0).abs() < 1e-9);

    let second = spring.velocity_after(first, 96.0);
    assert!((second - 6.08).abs() < 1e-9);
}

#[test]
fn a_list_starts_at_its_bottom_unless_told_otherwise() {
    let held = StickState::new(true);
    assert!(held.is_at_bottom());
    assert!(!held.escaped_from_lock());

    let free = StickState::new(false);
    assert!(!free.is_at_bottom());
}

#[test]
fn the_first_height_jumps_to_the_bottom_after_a_millisecond() {
    let mut stick = StickState::new(true);
    let mut list = list_at(0.0);

    let resize = stick.resize(CONTENT_HEIGHT, FOLLOW, 0.0, &mut list);
    let mut run = resize
        .run
        .expect("the first height should scroll to the bottom");
    assert_eq!(resize.difference, 0.0);

    let waiting = FrameTime {
        now: 0.5,
        tick: 0.5,
        is_selecting: false,
    };
    let step = run.frame(&mut stick, waiting, ScrollBehaviour::SMOOTH, &mut list);
    assert_eq!(step, RunStep::Next);
    assert_eq!(list.metrics.scroll_top, 0.0);

    let step = run.frame(&mut stick, frame_at(1), ScrollBehaviour::SMOOTH, &mut list);
    assert_eq!(step, RunStep::Next);
    assert_eq!(list.metrics.scroll_top, BOTTOM);

    let step = run.frame(&mut stick, frame_at(2), ScrollBehaviour::SMOOTH, &mut list);
    assert_eq!(step, RunStep::Done(true));
}

#[test]
fn a_smooth_scroll_springs_down_a_step_per_frame() {
    let mut stick = StickState::new(false);
    let mut list = list_at(0.0);

    let started = stick.scroll_to_bottom(ScrollBehaviour::SMOOTH, 0.0, &list);
    let mut run = started.expect("a scroll should start");
    assert!(stick.is_at_bottom());

    // The first frame has no time behind it, so it does not move.
    let step = run.frame(&mut stick, frame_at(0), ScrollBehaviour::SMOOTH, &mut list);
    assert_eq!(step, RunStep::Next);
    assert_eq!(list.metrics.scroll_top, 0.0);

    // 0.05 × 799 / 1.25 = 31.96, then (0.7 × 31.96 + 0.05 × 799) / 1.25.
    let step = run.frame(&mut stick, frame_at(1), ScrollBehaviour::SMOOTH, &mut list);
    assert_eq!(step, RunStep::Next);
    assert_eq!(list.metrics.scroll_top, 50.0);

    let (step, _) = play(&mut run, &mut stick, &mut list, 2);
    assert_eq!(step, RunStep::Done(true));
    assert!(list.metrics.scroll_top >= BOTTOM);
}

#[test]
fn a_move_smaller_than_a_pixel_adds_up() {
    let mut stick = StickState::new(true);
    let mut list = list_at(790.0);
    let started = stick.scroll_to_bottom(ScrollBehaviour::SMOOTH, 0.0, &list);
    let mut run = started.expect("a scroll should start");
    let still = FrameTime {
        now: 0.0,
        tick: 0.0,
        is_selecting: false,
    };
    run.frame(&mut stick, still, ScrollBehaviour::SMOOTH, &mut list);

    // A tenth of a frame moves the list by a fraction of a pixel.
    let tenth = FRAME_DURATION / 10.0;
    let short = FrameTime {
        now: tenth,
        tick: tenth,
        is_selecting: false,
    };
    run.frame(&mut stick, short, ScrollBehaviour::SMOOTH, &mut list);
    assert_eq!(list.metrics.scroll_top, 790.0);

    // The next tenth adds to it.
    let later = FrameTime {
        now: tenth * 2.0,
        tick: tenth * 2.0,
        is_selecting: false,
    };
    run.frame(&mut stick, later, ScrollBehaviour::SMOOTH, &mut list);
    assert_eq!(list.metrics.scroll_top, 790.0);

    let full = FrameTime {
        now: tenth * 2.0 + FRAME_DURATION,
        tick: tenth * 2.0 + FRAME_DURATION,
        is_selecting: false,
    };
    run.frame(&mut stick, full, ScrollBehaviour::SMOOTH, &mut list);
    assert_eq!(list.metrics.scroll_top, 791.0);
}

#[test]
fn scrolling_up_lets_go_and_scrolling_back_near_the_bottom_takes_hold() {
    let (mut stick, mut list) = held_list();
    assert!(stick.is_at_bottom());

    scroll_by_reader(&mut stick, &mut list, 500.0);
    assert!(!stick.is_at_bottom());
    assert!(stick.escaped_from_lock());

    scroll_by_reader(&mut stick, &mut list, 600.0);
    assert!(!stick.is_at_bottom());
    assert!(!stick.escaped_from_lock());

    scroll_by_reader(&mut stick, &mut list, 760.0);
    assert!(stick.is_at_bottom());
}

#[test]
fn the_list_ignores_the_scroll_it_made() {
    let (mut stick, mut list) = held_list();
    // The browser scrolls a pixel past the bottom.
    scroll_by_reader(&mut stick, &mut list, 800.0);

    // The next resize brings it back: the scroll up that follows is the
    // list's own.
    let resize = stick.resize(CONTENT_HEIGHT, FOLLOW, 0.0, &mut list);
    stick.forget_resize(resize.difference);
    assert_eq!(list.metrics.scroll_top, BOTTOM);

    let note = stick.note_scroll(&list);
    stick.settle_scroll(note, false, &mut list);
    assert!(stick.is_at_bottom());
    assert!(!stick.escaped_from_lock());
}

#[test]
fn a_scroll_that_comes_with_a_resize_changes_nothing() {
    let (mut stick, mut list) = held_list();
    list.metrics.scroll_height = 1100.0;
    let resize = stick.resize(1100.0, FOLLOW, 0.0, &mut list);
    assert_eq!(resize.difference, 100.0);

    scroll_by_reader(&mut stick, &mut list, 500.0);
    assert!(!stick.escaped_from_lock());

    stick.forget_resize(resize.difference);
    scroll_by_reader(&mut stick, &mut list, 400.0);
    assert!(stick.escaped_from_lock());
    assert!(!stick.is_at_bottom());
}

#[test]
fn a_resize_forgotten_late_keeps_the_newer_one() {
    let (mut stick, mut list) = held_list();
    list.metrics.scroll_height = 1100.0;
    let first = stick.resize(1100.0, FOLLOW, 0.0, &mut list);
    list.metrics.scroll_height = 1150.0;
    stick.resize(1150.0, FOLLOW, 0.0, &mut list);

    stick.forget_resize(first.difference);
    scroll_by_reader(&mut stick, &mut list, 500.0);
    assert!(!stick.escaped_from_lock());
}

#[test]
fn growing_content_at_the_bottom_springs_after_it() {
    let (mut stick, mut list) = held_list();
    list.metrics.scroll_height = 1100.0;

    let resize = stick.resize(1100.0, FOLLOW, 0.0, &mut list);
    assert!(!stick.is_near_bottom());
    assert!(stick.is_at_bottom());
    let mut run = resize.run.expect("growing content should scroll down");

    let (step, _) = play(&mut run, &mut stick, &mut list, 1);
    assert_eq!(step, RunStep::Done(true));
    assert!(list.metrics.scroll_top >= 899.0);
}

#[test]
fn growing_content_away_from_the_bottom_stays_put() {
    let (mut stick, mut list) = held_list();
    scroll_by_reader(&mut stick, &mut list, 300.0);
    list.metrics.scroll_height = 1100.0;

    let resize = stick.resize(1100.0, FOLLOW, 0.0, &mut list);
    let mut run = resize
        .run
        .expect("a resize starts a run that checks the hold");
    let step = run.frame(&mut stick, frame_at(1), ScrollBehaviour::SMOOTH, &mut list);

    assert_eq!(step, RunStep::Done(false));
    assert_eq!(list.metrics.scroll_top, 300.0);
}

#[test]
fn a_resize_joins_the_scroll_that_plays() {
    let (mut stick, mut list) = held_list();
    list.metrics.scroll_height = 1100.0;
    let resize = stick.resize(1100.0, FOLLOW, 0.0, &mut list);
    let mut run = resize.run.expect("growing content should scroll down");
    run.frame(&mut stick, frame_at(1), ScrollBehaviour::SMOOTH, &mut list);

    list.metrics.scroll_height = 1200.0;
    let joined = stick.resize(1200.0, FOLLOW, 0.0, &mut list);

    assert_eq!(joined.run, None);
}

#[test]
fn a_scroll_asked_for_replaces_the_one_that_plays() {
    let (mut stick, mut list) = held_list();
    list.metrics.scroll_height = 1100.0;
    let resize = stick.resize(1100.0, FOLLOW, 0.0, &mut list);
    let mut run = resize.run.expect("growing content should scroll down");
    run.frame(&mut stick, frame_at(1), ScrollBehaviour::SMOOTH, &mut list);

    let asked = stick.scroll_to_bottom(ScrollBehaviour::SMOOTH, 0.0, &list);

    assert!(asked.is_some());
}

#[test]
fn shrinking_content_near_the_bottom_takes_hold_again() {
    let (mut stick, mut list) = held_list();
    scroll_by_reader(&mut stick, &mut list, 500.0);
    assert!(!stick.is_at_bottom());

    // 250 pixels less content brings the bottom 49 pixels below.
    list.metrics.scroll_height = 750.0;
    stick.resize(750.0, FOLLOW, 0.0, &mut list);

    assert!(stick.is_at_bottom());
    assert!(!stick.escaped_from_lock());
}

#[test]
fn shrinking_content_far_from_the_bottom_keeps_the_reader_free() {
    let (mut stick, mut list) = held_list();
    scroll_by_reader(&mut stick, &mut list, 300.0);

    list.metrics.scroll_height = 900.0;
    stick.resize(900.0, FOLLOW, 0.0, &mut list);

    assert!(!stick.is_at_bottom());
    assert!(stick.escaped_from_lock());
}

#[test]
fn turning_the_wheel_up_lets_go() {
    let (mut stick, list) = held_list();

    stick.wheel(40.0, &list);
    assert!(stick.is_at_bottom());

    stick.wheel(-40.0, &list);
    assert!(stick.escaped_from_lock());
}

#[test]
fn turning_the_wheel_up_on_a_short_list_keeps_the_hold() {
    let mut stick = StickState::new(true);
    let short = ScrollMetrics {
        scroll_top: 0.0,
        scroll_height: 200.0,
        client_height: 200.0,
    };
    let list = FakeList { metrics: short };

    stick.wheel(-40.0, &list);

    assert!(!stick.escaped_from_lock());
}

#[test]
fn selecting_text_lets_go_and_holds_the_scroll() {
    let (mut stick, mut list) = held_list();
    list.metrics.scroll_height = 1100.0;
    let resize = stick.resize(1100.0, FOLLOW, 0.0, &mut list);
    let mut run = resize.run.expect("growing content should scroll down");
    let selecting = FrameTime {
        is_selecting: true,
        ..frame_at(1)
    };
    let step = run.frame(&mut stick, selecting, ScrollBehaviour::SMOOTH, &mut list);
    assert_eq!(step, RunStep::Next);
    assert_eq!(list.metrics.scroll_top, BOTTOM);

    stick.forget_resize(resize.difference);
    list.metrics.scroll_top = 798.0;
    let note = stick.note_scroll(&list);
    stick.settle_scroll(note, true, &mut list);
    assert!(stick.escaped_from_lock());
    assert!(!stick.is_at_bottom());
}

#[test]
fn a_smooth_follow_keeps_following_for_its_duration() {
    let (mut stick, mut list) = held_list();
    list.metrics.scroll_height = 1001.0;
    let resize = stick.resize(1001.0, FOLLOW, 0.0, &mut list);
    let mut run = resize.run.expect("growing content should scroll down");
    let (_, after) = play(&mut run, &mut stick, &mut list, 1);
    let ended_at = frame_at(after).now;

    assert!(ended_at > 350.0);
    assert_eq!(list.metrics.scroll_top, 800.0);
}

#[test]
fn a_run_that_ends_short_of_the_bottom_starts_again() {
    let mut stick = StickState::new(true);
    let mut list = list_at(0.0);
    let started = stick.scroll_to_bottom(ScrollBehaviour::Instant, 0.0, &list);
    let mut run = started.expect("a scroll should start");
    run.frame(&mut stick, frame_at(0), ScrollBehaviour::SMOOTH, &mut list);
    assert_eq!(list.metrics.scroll_top, BOTTOM);

    // The content grew after the run aimed: it reached its aim, short of
    // the new bottom.
    list.metrics.scroll_height = 1100.0;
    let step = run.frame(&mut stick, frame_at(1), ScrollBehaviour::SMOOTH, &mut list);

    let RunStep::Again(mut again) = step else {
        panic!("the run should start again, not {step:?}");
    };
    let (step, _) = play(&mut again, &mut stick, &mut list, 2);
    assert_eq!(step, RunStep::Done(true));
    assert!(list.metrics.scroll_top >= 899.0);
}

#[test]
fn a_run_ends_once_the_reader_let_go() {
    let mut stick = StickState::new(true);
    let mut list = list_at(0.0);
    let started = stick.scroll_to_bottom(ScrollBehaviour::SMOOTH, 0.0, &list);
    let mut run = started.expect("a scroll should start");
    run.frame(&mut stick, frame_at(0), ScrollBehaviour::SMOOTH, &mut list);

    stick.stop_scroll();
    let step = run.frame(&mut stick, frame_at(1), ScrollBehaviour::SMOOTH, &mut list);

    assert_eq!(step, RunStep::Done(false));
    assert_eq!(list.metrics.scroll_top, 0.0);
}

#[test]
fn the_spring_rests_a_frame_after_its_run() {
    let (mut stick, mut list) = held_list();
    scroll_by_reader(&mut stick, &mut list, 0.0);

    let started = stick.scroll_to_bottom(ScrollBehaviour::SMOOTH, 0.0, &list);
    let mut run = started.expect("a scroll should start");
    let later = frame_at(100);
    run.frame(&mut stick, later, ScrollBehaviour::SMOOTH, &mut list);

    // The previous run's last tick is gone: the first frame does not move.
    assert_eq!(list.metrics.scroll_top, 0.0);
}
