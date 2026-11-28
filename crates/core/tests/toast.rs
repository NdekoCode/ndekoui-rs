use ndekoui_core::toast::{
    Created, DEFAULT_HOTKEY, Dismissal, HasToastId, KeyPress, Swipe, SwipeAmount, SwipeDirections,
    SwipeEnd, SwipeOut, ToastClassNames, ToastHeight, ToastHistory, ToastId, ToastPlace,
    ToastPosition, ToastTimer, ToastType, ToasterTheme, ViewportOffset, add_height, class_key,
    closes_on_its_own, front_toast_height, height_index, hotkey_label, is_hotkey,
    offset_properties, region_label, remove_height, set_height, toast_duration, toast_offset,
    toast_style, toaster_style,
};

/// A toast as a flavour keeps it: an id and a title.
#[derive(Clone, Debug, PartialEq)]
struct Record {
    id: ToastId,
    title: &'static str,
}

impl HasToastId for Record {
    fn toast_id(&self) -> &ToastId {
        &self.id
    }
}

fn record(id: &ToastId, title: &'static str) -> Record {
    Record {
        id: id.clone(),
        title,
    }
}

fn create(
    history: &mut ToastHistory<Record>,
    id: &ToastId,
    title: &'static str,
) -> Created<Record> {
    history.create(id, |_| record(id, title))
}

fn titles(records: &[Record]) -> Vec<&'static str> {
    let mut titles = Vec::new();
    for record in records {
        titles.push(record.title);
    }
    titles
}

#[test]
fn ids_count_from_one_unless_the_caller_gives_one() {
    let mut history = ToastHistory::<Record>::default();
    let first = history.id_for(None);
    let given = history.id_for(Some(ToastId::from("saved")));
    let empty = history.id_for(Some(ToastId::from("")));
    let zero = history.id_for(Some(ToastId::from(0)));
    assert_eq!(first, ToastId::Number(1));
    assert_eq!(given, ToastId::from("saved"));
    assert_eq!(empty, ToastId::Number(2));
    assert_eq!(zero, ToastId::Number(0));
    assert_eq!(first.to_string(), "1");
}

#[test]
fn a_new_id_adds_a_toast_and_a_known_one_updates_it() {
    let mut history = ToastHistory::<Record>::default();
    let id = history.id_for(None);
    let added = create(&mut history, &id, "Exporting");
    assert_eq!(added.record.title, "Exporting");
    assert!(!added.cancels_dismissal);
    let updated = history.create(&id, |existing| {
        let existing = existing.expect("the toast is still shown");
        assert_eq!(existing.title, "Exporting");
        record(&id, "Exported")
    });
    assert_eq!(updated.record.title, "Exported");
    assert_eq!(titles(&history.shown()), ["Exported"]);
}

#[test]
fn dismissing_one_toast_waits_for_the_next_frame() {
    let mut history = ToastHistory::<Record>::default();
    let id = history.id_for(None);
    create(&mut history, &id, "Saved");
    let first = history.dismiss(Some(id.clone()));
    assert_eq!(
        first,
        Dismissal::Next {
            id: id.clone(),
            replaces_pending: false
        }
    );
    let again = history.dismiss(Some(id.clone()));
    assert_eq!(
        again,
        Dismissal::Next {
            id: id.clone(),
            replaces_pending: true
        }
    );
    assert!(history.shown().is_empty());
}

#[test]
fn creating_a_toast_its_dismissal_still_waits_for_keeps_it() {
    let mut history = ToastHistory::<Record>::default();
    let id = ToastId::from("copied");
    create(&mut history, &id, "Copied");
    history.dismiss(Some(id.clone()));
    let created = history.create(&id, |existing| {
        assert!(existing.is_some(), "an update of the toast still shown");
        record(&id, "Copied again")
    });
    assert!(created.cancels_dismissal);
    assert_eq!(titles(&history.shown()), ["Copied again"]);
}

#[test]
fn a_dismissed_id_starts_a_new_toast() {
    let mut history = ToastHistory::<Record>::default();
    let id = ToastId::from("copied");
    create(&mut history, &id, "Copied");
    history.dismiss(Some(id.clone()));
    history.dismissal_sent(&id);
    let created = history.create(&id, |existing| {
        assert!(existing.is_none(), "the dismissed toast is gone");
        record(&id, "Copied again")
    });
    assert!(!created.cancels_dismissal);
    assert_eq!(titles(history.all()), ["Copied again"]);
}

#[test]
fn dismissing_every_toast_names_the_shown_ones() {
    let mut history = ToastHistory::<Record>::default();
    let first = history.id_for(None);
    let second = history.id_for(None);
    create(&mut history, &first, "First");
    create(&mut history, &second, "Second");
    history.dismiss(Some(first.clone()));
    let dismissal = history.dismiss(None);
    assert_eq!(dismissal, Dismissal::All(vec![second]));
    assert!(history.shown().is_empty());
}

#[test]
fn the_history_drops_old_dismissed_toasts_past_a_hundred() {
    let mut history = ToastHistory::<Record>::default();
    let kept = history.id_for(None);
    create(&mut history, &kept, "Kept");
    let dropped = history.id_for(None);
    create(&mut history, &dropped, "Dropped");
    history.dismiss(Some(dropped));
    for _ in 0..99 {
        let id = history.id_for(None);
        create(&mut history, &id, "Later");
    }
    assert_eq!(history.all().len(), 100);
    let still_kept = history.all()[0].title;
    let next = history.all()[1].title;
    assert_eq!(still_kept, "Kept");
    assert_eq!(next, "Later");
}

#[test]
fn types_name_their_classes() {
    assert_eq!(class_key(None), "default");
    assert_eq!(class_key(Some(ToastType::Success)), "success");
    assert_eq!(ToastType::Loading.as_str(), "loading");
}

#[test]
fn positions_split_into_an_edge_and_a_side() {
    let position = ToastPosition::named("bottom-right").expect("a position");
    assert_eq!(position, ToastPosition::default());
    assert_eq!(position.y(), "bottom");
    assert_eq!(position.x(), "right");
    assert_eq!(ToastPosition::TopCenter.as_str(), "top-center");
    assert_eq!(ToastPosition::named("middle"), None);
}

#[test]
fn a_stack_swipes_toward_its_edge_and_its_side() {
    let corner = SwipeDirections::of_position(ToastPosition::BottomRight);
    let centred = SwipeDirections::of_position(ToastPosition::TopCenter);
    let expected_corner = SwipeDirections {
        top: false,
        bottom: true,
        left: false,
        right: true,
    };
    let expected_centred = SwipeDirections {
        top: true,
        bottom: false,
        left: false,
        right: false,
    };
    assert_eq!(corner, expected_corner);
    assert_eq!(centred, expected_centred);
}

fn height(id: u64, value: f64) -> ToastHeight {
    ToastHeight {
        id: ToastId::from(id),
        height: value,
        position: None,
    }
}

#[test]
fn heights_list_the_newest_toast_first() {
    let mut heights = Vec::new();
    add_height(&mut heights, height(1, 66.0));
    add_height(&mut heights, height(2, 52.5));
    set_height(&mut heights, height(1, 70.0));
    set_height(&mut heights, height(3, 40.0));
    let ids: Vec<String> = heights.iter().map(|height| height.id.to_string()).collect();
    assert_eq!(ids, ["3", "2", "1"]);
    assert_eq!(heights[2].height, 70.0);
    remove_height(&mut heights, &ToastId::from(2));
    assert_eq!(heights.len(), 2);
    assert_eq!(front_toast_height(&heights), 40.0);
    assert_eq!(front_toast_height(&[]), 0.0);
}

#[test]
fn an_open_stack_places_each_toast_after_the_newer_ones_and_their_gaps() {
    let heights = vec![height(3, 40.0), height(2, 52.5), height(1, 66.0)];
    let newest = height_index(&heights, &ToastId::from(3));
    let oldest = height_index(&heights, &ToastId::from(1));
    let unmeasured = height_index(&heights, &ToastId::from(9));
    assert_eq!(newest, 0);
    assert_eq!(oldest, 2);
    assert_eq!(unmeasured, -1);
    assert_eq!(toast_offset(&heights, newest, 8.0), 0.0);
    assert_eq!(toast_offset(&heights, oldest, 8.0), 108.5);
    assert_eq!(toast_offset(&heights, unmeasured, 8.0), -8.0);
}

#[test]
fn a_stack_style_takes_the_caller_width_in_place() {
    let offsets = offset_properties(&ViewportOffset::Default, &ViewportOffset::Default);
    let style = toaster_style(66.0, 8.0, Some("--width: 22rem"), &offsets);
    let expected = [
        "--front-toast-height:66px",
        "--width:22rem",
        "--gap:8px",
        "--offset-top:24px",
        "--offset-right:24px",
        "--offset-bottom:24px",
        "--offset-left:24px",
        "--mobile-offset-top:16px",
        "--mobile-offset-right:16px",
        "--mobile-offset-bottom:16px",
        "--mobile-offset-left:16px",
    ];
    assert_eq!(style, expected.join(";"));
}

#[test]
fn offsets_take_one_value_or_one_per_edge() {
    let all = ViewportOffset::All("32px".to_string());
    let edges = ViewportOffset::Edges {
        top: None,
        right: Some("10px".to_string()),
        bottom: None,
        left: None,
    };
    let properties = offset_properties(&all, &edges);
    let values: Vec<&str> = properties.iter().map(|(_, value)| value.as_str()).collect();
    assert_eq!(
        values,
        [
            "32px", "32px", "32px", "32px", "16px", "10px", "16px", "16px"
        ]
    );
}

#[test]
fn a_toast_style_places_it_in_its_stack() {
    let place = ToastPlace {
        index: 1,
        count: 3,
        offset: 74.0,
        initial_height: Some(52.5),
    };
    let style = toast_style(place, &[]);
    let expected = "--index:1;--toasts-before:1;--z-index:2;--offset:74px;--initial-height:52.5px";
    assert_eq!(style, expected);
    let open = ToastPlace {
        initial_height: None,
        ..place
    };
    let styled = toast_style(open, &["--offset: 0px; color: red"]);
    let expected_open =
        "--index:1;--toasts-before:1;--z-index:2;--offset:0px;--initial-height:auto;color:red";
    assert_eq!(styled, expected_open);
}

#[test]
fn a_toast_lasts_its_own_duration_then_its_stack() {
    assert_eq!(toast_duration(None, None), 4000.0);
    assert_eq!(toast_duration(Some(0.0), Some(6000.0)), 6000.0);
    assert_eq!(toast_duration(Some(2000.0), Some(6000.0)), 2000.0);
    assert_eq!(toast_duration(Some(f64::INFINITY), None), f64::INFINITY);
}

#[test]
fn loading_and_endless_toasts_stay() {
    assert!(closes_on_its_own(Some(ToastType::Success), None));
    assert!(closes_on_its_own(None, Some(2000.0)));
    assert!(!closes_on_its_own(Some(ToastType::Loading), None));
    assert!(!closes_on_its_own(None, Some(f64::INFINITY)));
}

#[test]
fn the_timer_pauses_with_the_time_left() {
    let mut timer = ToastTimer::new(4000.0);
    let first = timer.start(1000.0);
    assert_eq!(first, Some(4000.0));
    timer.pause(2500.0);
    assert_eq!(timer.remaining(), 2500.0);
    timer.pause(3000.0);
    assert_eq!(timer.remaining(), 2500.0, "a second pause takes nothing");
    let resumed = timer.start(9000.0);
    assert_eq!(resumed, Some(2500.0));
    timer.set_duration(6000.0);
    assert_eq!(timer.remaining(), 6000.0);
}

#[test]
fn a_toast_added_while_the_stack_is_open_keeps_its_whole_time() {
    let mut timer = ToastTimer::new(4000.0);
    timer.pause(500.0);
    assert_eq!(timer.remaining(), 4000.0);
    let started = timer.start(800.0);
    assert_eq!(started, Some(4000.0));
}

#[test]
fn an_endless_timer_never_starts() {
    let mut timer = ToastTimer::new(f64::INFINITY);
    assert_eq!(timer.start(0.0), None);
}

const CORNER: SwipeDirections = SwipeDirections {
    top: false,
    bottom: true,
    left: false,
    right: true,
};

#[test]
fn the_move_that_locks_the_axis_moves_nothing() {
    let mut swipe = Swipe::default();
    swipe.press(100.0, 100.0, 0.0, false);
    assert!(swipe.is_swiping());
    let locking = swipe.drag(130.0, 102.0, CORNER, false);
    assert_eq!(locking, Some(SwipeAmount::default()));
    assert!(!swipe.is_swiped());
    let following = swipe.drag(150.0, 104.0, CORNER, false);
    assert_eq!(following, Some(SwipeAmount { x: 50.0, y: 0.0 }));
    assert!(swipe.is_swiped());
}

#[test]
fn a_move_toward_a_side_not_allowed_is_dampened() {
    let mut swipe = Swipe::default();
    swipe.press(100.0, 100.0, 0.0, false);
    swipe.drag(90.0, 100.0, CORNER, false);
    let moved = swipe.drag(60.0, 100.0, CORNER, false).expect("a swipe");
    let dampening = 1.0 / (1.5 + 2.0);
    let expected = -40.0 * dampening;
    assert_eq!(moved.x, expected);
    assert_eq!(moved.x_value(), format!("{expected}px"));
}

#[test]
fn a_long_swipe_toward_an_allowed_side_dismisses() {
    let mut swipe = Swipe::default();
    swipe.press(100.0, 100.0, 0.0, false);
    swipe.drag(110.0, 100.0, CORNER, false);
    swipe.drag(150.0, 100.0, CORNER, false);
    let end = swipe.release(2000.0, CORNER);
    assert_eq!(end, SwipeEnd::Dismiss(SwipeOut::Right));
    assert_eq!(swipe.out(), Some(SwipeOut::Right));
    assert!(
        swipe.is_swiping(),
        "the swipe-out plays from the swiped place"
    );
    assert_eq!(swipe.release(2100.0, CORNER), SwipeEnd::Ignored);
}

#[test]
fn a_short_fast_swipe_dismisses() {
    let mut swipe = Swipe::default();
    swipe.press(100.0, 100.0, 0.0, false);
    swipe.drag(100.0, 105.0, CORNER, false);
    swipe.drag(100.0, 120.0, CORNER, false);
    let end = swipe.release(100.0, CORNER);
    assert_eq!(end, SwipeEnd::Dismiss(SwipeOut::Down));
}

#[test]
fn a_short_slow_swipe_springs_back() {
    let mut swipe = Swipe::default();
    swipe.press(100.0, 100.0, 0.0, false);
    swipe.drag(100.0, 105.0, CORNER, false);
    swipe.drag(100.0, 120.0, CORNER, false);
    let end = swipe.release(1000.0, CORNER);
    assert_eq!(end, SwipeEnd::Reset);
    assert_eq!(swipe.amount(), SwipeAmount::default());
    assert!(!swipe.is_swiping());
    assert!(!swipe.is_swiped());
}

#[test]
fn a_fast_flick_toward_a_side_not_allowed_springs_back() {
    let mut swipe = Swipe::default();
    swipe.press(100.0, 100.0, 0.0, false);
    swipe.drag(100.0, 95.0, CORNER, false);
    swipe.drag(100.0, 40.0, CORNER, false);
    let end = swipe.release(50.0, CORNER);
    assert_eq!(end, SwipeEnd::Reset);
}

#[test]
fn a_press_on_a_button_or_on_selected_text_starts_no_swipe() {
    let mut on_button = Swipe::default();
    on_button.press(100.0, 100.0, 0.0, true);
    assert!(!on_button.is_swiping());
    assert_eq!(on_button.drag(160.0, 100.0, CORNER, false), None);
    let mut selecting = Swipe::default();
    selecting.press(100.0, 100.0, 0.0, false);
    assert_eq!(selecting.drag(160.0, 100.0, CORNER, true), None);
}

#[test]
fn a_release_without_a_press_springs_back() {
    let mut swipe = Swipe::default();
    let end = swipe.release(100.0, CORNER);
    assert_eq!(end, SwipeEnd::Reset);
}

#[test]
fn alt_t_is_the_hotkey() {
    let press = KeyPress {
        code: "KeyT",
        alt: true,
        ..KeyPress::default()
    };
    let without_alt = KeyPress {
        code: "KeyT",
        ..KeyPress::default()
    };
    assert!(is_hotkey(&DEFAULT_HOTKEY, &press));
    assert!(!is_hotkey(&DEFAULT_HOTKEY, &without_alt));
    assert!(!is_hotkey(&[], &press));
    assert_eq!(hotkey_label(&DEFAULT_HOTKEY), "alt+T");
    assert_eq!(hotkey_label(&["shiftKey", "Digit1"]), "shift+1");
}

#[test]
fn the_region_names_its_hotkey() {
    let label = region_label(None, "Notifications", &DEFAULT_HOTKEY);
    assert_eq!(label, "Notifications alt+T");
    let custom = region_label(Some("Alerts"), "Notifications", &DEFAULT_HOTKEY);
    assert_eq!(custom, "Alerts");
}

#[test]
fn a_kind_finds_its_class() {
    let names = ToastClassNames {
        success: Some("is-success".into()),
        default: Some("is-plain".into()),
        ..ToastClassNames::default()
    };
    assert_eq!(names.of_kind(Some(ToastType::Success)), Some("is-success"));
    assert_eq!(names.of_kind(None), Some("is-plain"));
    assert_eq!(names.of_kind(Some(ToastType::Error)), None);
}

#[test]
fn a_system_theme_follows_the_system() {
    assert_eq!(ToasterTheme::Light.name(true), "light");
    assert_eq!(ToasterTheme::Dark.name(false), "dark");
    assert_eq!(ToasterTheme::System.name(true), "dark");
    assert_eq!(ToasterTheme::System.name(false), "light");
}
