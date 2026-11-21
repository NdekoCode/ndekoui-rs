//! Hover intent: the safe polygon against Base UI 1.9.0's own
//! `safePolygon`, the hover of a trigger and its popup, and the delay group
//! of a tooltip provider.

mod polygon {
    use ndekoui_core::hover_intent::PolygonVerdict::{self, Close, CloseAfter, Stay};
    use ndekoui_core::hover_intent::{PolygonMove, SafePolygon};
    use ndekoui_core::position::{PhysicalSide, Rect};

    /// What a pointer event was, as the safe polygon reads its target.
    #[derive(Clone, Copy, Debug)]
    enum Kind {
        LeaveTrigger,
        LeaveTriggerOntoPopup,
        LeavePopup,
        Move,
        MoveOverPopup,
        MoveOverTrigger,
    }
    use Kind::*;

    /// One exit from a trigger and the pointer events after it.
    struct Case {
        side: PhysicalSide,
        leave: (f64, f64),
        start: f64,
        trigger: [f64; 4],
        popup: [f64; 4],
        events: &'static [(Kind, f64, f64, f64, PolygonVerdict)],
    }

    fn rect_of(values: [f64; 4]) -> Rect {
        let [x, y, width, height] = values;
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    fn move_of(case: &Case, kind: Kind, x: f64, y: f64, now: f64) -> PolygonMove {
        let is_leave = matches!(kind, LeaveTrigger | LeaveTriggerOntoPopup | LeavePopup);
        let over_popup = matches!(kind, LeavePopup | MoveOverPopup);
        let over_trigger = matches!(kind, LeaveTrigger | LeaveTriggerOntoPopup | MoveOverTrigger);
        let onto_popup = matches!(kind, LeaveTriggerOntoPopup);
        PolygonMove {
            x,
            y,
            is_leave,
            over_popup,
            over_trigger,
            onto_popup,
            trigger: rect_of(case.trigger),
            popup: rect_of(case.popup),
            now,
        }
    }

    /// Paths generated at random and run through Base UI 1.9.0's
    /// `safePolygon` in Node, with each event's verdict.
    const CASES: [Case; 36] = [
        Case {
            side: PhysicalSide::Left,
            leave: (472.5, 177.25),
            start: 2181.0,
            trigger: [316.5, 176.75, 215.0, 72.0],
            popup: [14.75, 247.25, 293.75, 110.0],
            events: &[(LeaveTrigger, 472.5, 177.25, 2181.0, Close)],
        },
        Case {
            side: PhysicalSide::Left,
            leave: (297.5, 234.0),
            start: 2295.0,
            trigger: [254.5, 232.0, 44.0, 26.0],
            popup: [8.5, 115.5, 236.0, 130.75],
            events: &[(LeaveTrigger, 297.5, 234.0, 2295.0, Close)],
        },
        Case {
            side: PhysicalSide::Left,
            leave: (322.25, 440.5),
            start: 3267.5,
            trigger: [295.25, 375.0, 39.0, 65.0],
            popup: [4.5, 456.25, 284.0, 163.0],
            events: &[(LeaveTrigger, 322.25, 440.5, 3267.5, Close)],
        },
        Case {
            side: PhysicalSide::Left,
            leave: (166.75, 269.5),
            start: 166.5,
            trigger: [165.75, 266.0, 16.0, 36.0],
            popup: [49.25, 228.0, 107.0, 68.5],
            events: &[(LeaveTrigger, 166.75, 269.5, 166.5, Stay)],
        },
        Case {
            side: PhysicalSide::Left,
            leave: (399.5, 226.5),
            start: 1950.0,
            trigger: [401.0, 212.0, 209.0, 32.0],
            popup: [178.0, 297.25, 215.0, 177.0],
            events: &[
                (LeaveTrigger, 399.5, 226.5, 1950.0, Stay),
                (Move, 397.0, 222.0, 1983.0, Stay),
            ],
        },
        Case {
            side: PhysicalSide::Left,
            leave: (394.75, 211.0),
            start: 3617.0,
            trigger: [395.5, 157.5, 111.75, 62.75],
            popup: [99.0, 230.5, 294.5, 166.0],
            events: &[
                (LeaveTrigger, 394.75, 211.0, 3617.0, Stay),
                (MoveOverTrigger, 484.25, 160.75, 3617.0, Stay),
                (Move, 375.0, 464.25, 3621.0, Close),
            ],
        },
        Case {
            side: PhysicalSide::Bottom,
            leave: (309.5, 311.25),
            start: 4441.0,
            trigger: [189.0, 304.5, 121.0, 88.0],
            popup: [127.0, 402.5, 112.0, 139.0],
            events: &[(LeaveTrigger, 309.5, 311.25, 4441.0, Close)],
        },
        Case {
            side: PhysicalSide::Right,
            leave: (253.5, 474.75),
            start: 1676.25,
            trigger: [253.0, 446.75, 63.5, 52.0],
            popup: [327.5, 448.25, 239.25, 198.5],
            events: &[(LeaveTrigger, 253.5, 474.75, 1676.25, Close)],
        },
        Case {
            side: PhysicalSide::Left,
            leave: (211.5, 251.0),
            start: 952.5,
            trigger: [211.0, 226.0, 8.5, 25.0],
            popup: [-33.5, 322.5, 235.0, 198.0],
            events: &[
                (LeaveTrigger, 211.5, 251.0, 952.5, Stay),
                (Move, 214.0, 251.5, 953.5, Close),
            ],
        },
        Case {
            side: PhysicalSide::Right,
            leave: (484.0, 435.0),
            start: 1648.0,
            trigger: [393.0, 323.0, 191.0, 112.0],
            popup: [586.75, 226.0, 121.0, 207.75],
            events: &[
                (LeaveTrigger, 484.0, 435.0, 1648.0, CloseAfter(40)),
                (Move, 484.0, 437.0, 1656.0, Close),
            ],
        },
        Case {
            side: PhysicalSide::Bottom,
            leave: (284.0, 259.25),
            start: 1656.75,
            trigger: [183.0, 229.5, 128.0, 30.0],
            popup: [185.0, 259.75, 101.5, 109.0],
            events: &[
                (LeaveTrigger, 284.0, 259.25, 1656.75, Stay),
                (MoveOverPopup, 229.0, 344.25, 1657.75, Stay),
                (MoveOverPopup, 226.5, 342.25, 1665.75, Stay),
            ],
        },
        Case {
            side: PhysicalSide::Right,
            leave: (617.5, 454.5),
            start: 3397.0,
            trigger: [397.5, 342.0, 219.0, 118.0],
            popup: [622.0, 235.5, 306.0, 140.5],
            events: &[
                (LeaveTrigger, 617.5, 454.5, 3397.0, Stay),
                (Move, 622.5, 452.5, 3405.0, Stay),
            ],
        },
        Case {
            side: PhysicalSide::Top,
            leave: (577.5, 291.0),
            start: 560.0,
            trigger: [414.0, 289.5, 164.5, 41.0],
            popup: [372.25, 254.0, 49.0, 23.5],
            events: &[(LeaveTrigger, 577.5, 291.0, 560.0, Close)],
        },
        Case {
            side: PhysicalSide::Right,
            leave: (558.5, 268.25),
            start: 4113.0,
            trigger: [432.5, 262.25, 127.0, 87.5],
            popup: [567.75, 308.25, 189.0, 84.0],
            events: &[
                (LeaveTrigger, 558.5, 268.25, 4113.0, CloseAfter(40)),
                (MoveOverTrigger, 557.5, 267.25, 4163.0, Stay),
                (Move, 280.0, -20.0, 4163.0, Close),
            ],
        },
        Case {
            side: PhysicalSide::Bottom,
            leave: (312.75, 316.0),
            start: 4444.25,
            trigger: [192.0, 301.0, 121.0, 66.0],
            popup: [180.5, 376.25, 226.0, 197.0],
            events: &[
                (LeaveTrigger, 312.75, 316.0, 4444.25, CloseAfter(40)),
                (MoveOverPopup, 300.375, 398.875, 4460.25, Stay),
                (Move, 414.0, 511.5, 4460.25, Close),
            ],
        },
        Case {
            side: PhysicalSide::Top,
            leave: (374.0, 256.25),
            start: 4964.0,
            trigger: [321.5, 225.0, 54.0, 73.5],
            popup: [285.0, 95.0, 110.5, 128.5],
            events: &[
                (LeaveTrigger, 374.0, 256.25, 4964.0, CloseAfter(40)),
                (MoveOverTrigger, 370.5, 260.75, 5084.0, Stay),
            ],
        },
        Case {
            side: PhysicalSide::Left,
            leave: (176.75, 236.0),
            start: 565.0,
            trigger: [170.0, 199.0, 186.0, 36.0],
            popup: [-80.5, 239.75, 249.0, 31.0],
            events: &[(LeaveTrigger, 176.75, 236.0, 565.0, CloseAfter(40))],
        },
        Case {
            side: PhysicalSide::Left,
            leave: (471.75, 292.25),
            start: 4390.5,
            trigger: [324.25, 279.75, 149.0, 46.0],
            popup: [92.25, 262.75, 222.0, 102.0],
            events: &[
                (LeaveTrigger, 471.75, 292.25, 4390.5, CloseAfter(40)),
                (Move, 397.0, -20.0, 4406.5, Close),
            ],
        },
        Case {
            side: PhysicalSide::Right,
            leave: (322.0, 294.5),
            start: 564.5,
            trigger: [284.0, 288.0, 39.0, 79.0],
            popup: [331.75, 265.0, 135.0, 94.0],
            events: &[
                (LeaveTrigger, 322.0, 294.5, 564.5, Stay),
                (MoveOverPopup, 359.625, 299.25, 565.5, Stay),
                (Move, 182.5, -37.0, 566.5, Close),
            ],
        },
        Case {
            side: PhysicalSide::Bottom,
            leave: (388.75, 394.5),
            start: 586.0,
            trigger: [361.5, 393.0, 99.0, 113.0],
            popup: [377.5, 510.0, 153.25, 119.25],
            events: &[
                (LeaveTrigger, 388.75, 394.5, 586.0, CloseAfter(40)),
                (Move, 382.75, 388.5, 602.0, Close),
            ],
        },
        Case {
            side: PhysicalSide::Bottom,
            leave: (535.5, 341.75),
            start: 2688.0,
            trigger: [445.5, 226.5, 199.25, 114.25],
            popup: [491.0, 344.75, 120.25, 211.0],
            events: &[
                (LeaveTrigger, 535.5, 341.75, 2688.0, Stay),
                (MoveOverTrigger, 460.5, 231.5, 2696.0, Stay),
            ],
        },
        Case {
            side: PhysicalSide::Top,
            leave: (217.75, 462.25),
            start: 2418.0,
            trigger: [218.0, 439.0, 142.0, 78.5],
            popup: [311.0, 391.75, 79.0, 44.0],
            events: &[(LeaveTrigger, 217.75, 462.25, 2418.0, CloseAfter(40))],
        },
        Case {
            side: PhysicalSide::Right,
            leave: (458.0, 402.0),
            start: 1678.5,
            trigger: [413.5, 388.0, 45.0, 38.0],
            popup: [463.5, 399.0, 146.0, 138.0],
            events: &[(LeaveTrigger, 458.0, 402.0, 1678.5, Stay)],
        },
        Case {
            side: PhysicalSide::Top,
            leave: (407.5, 302.5),
            start: 1082.0,
            trigger: [293.0, 196.5, 116.0, 111.0],
            popup: [197.0, 151.5, 45.5, 38.0],
            events: &[
                (LeaveTrigger, 407.5, 302.5, 1082.0, CloseAfter(40)),
                (MoveOverTrigger, 312.875, 237.5, 1132.0, Stay),
                (Move, 268.3125, 198.75, 1140.0, Close),
            ],
        },
        Case {
            side: PhysicalSide::Right,
            leave: (171.75, 157.0),
            start: 997.0,
            trigger: [162.0, 157.0, 11.0, 107.5],
            popup: [176.0, 151.0, 32.5, 206.0],
            events: &[(LeaveTrigger, 171.75, 157.0, 997.0, CloseAfter(40))],
        },
        Case {
            side: PhysicalSide::Top,
            leave: (369.5, 294.75),
            start: 628.5,
            trigger: [370.5, 261.0, 113.0, 60.0],
            popup: [346.5, 147.5, 217.5, 102.0],
            events: &[
                (LeaveTrigger, 369.5, 294.75, 628.5, CloseAfter(40)),
                (LeavePopup, 373.5, 299.75, 628.5, Close),
            ],
        },
        Case {
            side: PhysicalSide::Right,
            leave: (214.5, 485.0),
            start: 3904.0,
            trigger: [158.5, 408.0, 167.0, 75.5],
            popup: [333.5, 403.0, 95.0, 115.0],
            events: &[
                (LeaveTrigger, 214.5, 485.0, 3904.0, CloseAfter(40)),
                (LeavePopup, 218.5, 486.25, 3920.0, Close),
            ],
        },
        Case {
            side: PhysicalSide::Bottom,
            leave: (275.0, 479.0),
            start: 4357.0,
            trigger: [263.0, 368.0, 207.0, 92.75],
            popup: [274.0, 463.5, 282.0, 122.5],
            events: &[(LeaveTriggerOntoPopup, 275.0, 479.0, 4357.0, Stay)],
        },
        Case {
            side: PhysicalSide::Right,
            leave: (238.25, 306.25),
            start: 479.0,
            trigger: [222.0, 305.5, 19.0, 116.0],
            popup: [241.0, 234.0, 102.5, 39.5],
            events: &[
                (LeaveTrigger, 238.25, 306.25, 479.0, CloseAfter(40)),
                (Move, 241.25, 303.75, 495.0, CloseAfter(40)),
                (LeavePopup, 270.75, 284.75, 499.0, Close),
            ],
        },
        Case {
            side: PhysicalSide::Bottom,
            leave: (253.5, 359.0),
            start: 3467.0,
            trigger: [251.5, 268.0, 10.75, 91.5],
            popup: [318.0, 362.5, 47.25, 184.0],
            events: &[
                (LeaveTrigger, 253.5, 359.0, 3467.0, Stay),
                (Move, 307.0, 284.0, 3468.0, Close),
            ],
        },
        Case {
            side: PhysicalSide::Top,
            leave: (276.25, 279.5),
            start: 2712.5,
            trigger: [275.5, 280.0, 8.5, 33.5],
            popup: [323.5, 96.5, 102.0, 176.25],
            events: &[
                (LeaveTrigger, 276.25, 279.5, 2712.5, Stay),
                (Move, 320.375, 226.5625, 2728.5, Close),
            ],
        },
        Case {
            side: PhysicalSide::Top,
            leave: (325.0, 420.0),
            start: 3150.5,
            trigger: [303.0, 408.0, 22.0, 77.5],
            popup: [202.5, 388.25, 307.0, 17.0],
            events: &[
                (LeaveTrigger, 325.0, 420.0, 3150.5, CloseAfter(40)),
                (MoveOverPopup, 461.5, 405.25, 3154.5, Stay),
                (MoveOverPopup, 406.75, 403.0, 3162.5, Stay),
            ],
        },
        Case {
            side: PhysicalSide::Bottom,
            leave: (452.75, 229.5),
            start: 296.0,
            trigger: [335.0, 190.0, 118.25, 75.0],
            popup: [340.0, 273.5, 300.5, 105.0],
            events: &[
                (LeaveTrigger, 452.75, 229.5, 296.0, CloseAfter(40)),
                (MoveOverPopup, 614.0, 363.75, 297.0, Stay),
                (MoveOverTrigger, 400.5, 251.0, 313.0, Stay),
            ],
        },
        Case {
            side: PhysicalSide::Top,
            leave: (438.0, 398.0),
            start: 4885.0,
            trigger: [395.0, 399.0, 77.25, 29.25],
            popup: [420.0, 281.5, 56.5, 113.5],
            events: &[
                (LeaveTrigger, 438.0, 398.0, 4885.0, Stay),
                (MoveOverTrigger, 439.25, 400.5, 5005.0, Stay),
            ],
        },
        Case {
            side: PhysicalSide::Bottom,
            leave: (312.25, 195.75),
            start: 922.5,
            trigger: [176.0, 174.75, 135.75, 75.0],
            popup: [58.5, 250.75, 25.0, 182.0],
            events: &[(LeaveTrigger, 312.25, 195.75, 922.5, CloseAfter(40))],
        },
        Case {
            side: PhysicalSide::Top,
            leave: (362.0, 425.5),
            start: 1486.0,
            trigger: [194.0, 418.0, 167.5, 31.25],
            popup: [183.5, 278.75, 226.0, 139.0],
            events: &[
                (LeaveTrigger, 362.0, 425.5, 1486.0, CloseAfter(40)),
                (Move, 363.0, 421.25, 1494.0, CloseAfter(40)),
                (MoveOverTrigger, 244.0, 442.5, 1502.0, Stay),
            ],
        },
    ];

    #[test]
    fn decides_as_base_ui() {
        for (index, case) in CASES.iter().enumerate() {
            let (leave_x, leave_y) = case.leave;
            let mut polygon = SafePolygon::new(case.side, leave_x, leave_y, case.start);
            for &(kind, x, y, now, expected) in case.events {
                let moved = move_of(case, kind, x, y, now);
                let verdict = polygon.moved(&moved, false);
                assert_eq!(verdict, expected, "case {index}, {kind:?} at {x}, {y}");
            }
        }
    }
}

mod intent {
    use ndekoui_core::dismiss::PointerKind;
    use ndekoui_core::hover_intent::BlockScope::{Page, Tree};
    use ndekoui_core::hover_intent::HoverAction::{
        BlockPointerEvents, ClearTimer, Close, FollowPointer, Open, StartTimer,
        StopFollowingPointer, UnblockPointerEvents,
    };
    use ndekoui_core::hover_intent::HoverTimer::{Change, Polygon, Rest};
    use ndekoui_core::hover_intent::{
        HoverIntent, HoverSettings, OpenedWith, PolygonMove, PopupState, TriggerLeave,
    };
    use ndekoui_core::position::{PhysicalSide, Rect};

    /// A tooltip trigger: the pointer rests 600 ms to open it.
    const TOOLTIP: HoverSettings = HoverSettings {
        mouse_only: true,
        open_delay: 0,
        close_delay: 0,
        rest_ms: 600,
        safe_polygon: true,
        block_pointer_events: false,
        popup_close_delay: 0,
    };

    /// A preview card trigger: 600 ms to open, 300 ms to close.
    const CARD: HoverSettings = HoverSettings {
        mouse_only: true,
        open_delay: 600,
        close_delay: 300,
        rest_ms: 0,
        safe_polygon: true,
        block_pointer_events: false,
        popup_close_delay: 300,
    };

    /// A submenu trigger: 100 ms to open, and the parent menu ignores the
    /// pointer while the submenu is open.
    const SUBMENU: HoverSettings = HoverSettings {
        mouse_only: true,
        open_delay: 100,
        close_delay: 0,
        rest_ms: 100,
        safe_polygon: true,
        block_pointer_events: true,
        popup_close_delay: 0,
    };

    const CLOSED: PopupState = PopupState {
        is_open: false,
        trigger: None,
        is_closing: false,
        is_mounted: false,
        has_open_child: false,
    };

    const TRIGGER: Rect = Rect {
        x: 100.0,
        y: 100.0,
        width: 80.0,
        height: 20.0,
    };

    /// Under the trigger, 6 pixels down, wider than it.
    const POPUP: Rect = Rect {
        x: 60.0,
        y: 126.0,
        width: 160.0,
        height: 100.0,
    };

    fn open_on(trigger: u32) -> PopupState {
        PopupState {
            is_open: true,
            trigger: Some(trigger),
            is_closing: false,
            is_mounted: true,
            has_open_child: false,
        }
    }

    fn fading_from(trigger: u32) -> PopupState {
        PopupState {
            is_open: false,
            trigger: Some(trigger),
            is_closing: true,
            is_mounted: true,
            has_open_child: false,
        }
    }

    fn pointer_at(x: f64, y: f64, now: f64) -> PolygonMove {
        PolygonMove {
            x,
            y,
            is_leave: false,
            over_popup: false,
            over_trigger: false,
            onto_popup: false,
            trigger: TRIGGER,
            popup: POPUP,
            now,
        }
    }

    /// The pointer leaves the trigger through its bottom edge, toward the
    /// popup.
    fn leave_toward_popup() -> TriggerLeave {
        let moved = PolygonMove {
            is_leave: true,
            over_trigger: true,
            ..pointer_at(140.0, 120.5, 1000.0)
        };
        TriggerLeave {
            onto_trigger: false,
            onto_popup: false,
            side: Some(PhysicalSide::Bottom),
            moved: Some(moved),
        }
    }

    /// A card open on trigger 1 by a hover, the pointer gone toward it.
    fn card_left_toward_popup() -> HoverIntent {
        let mut intent = HoverIntent::new();
        intent.pointer_seen(PointerKind::Mouse);
        intent.opened(OpenedWith::Hover);
        let actions = intent.trigger_left(1, leave_toward_popup(), CARD, open_on(1));
        assert_eq!(
            actions,
            [ClearTimer(Rest), FollowPointer, ClearTimer(Polygon)]
        );
        intent
    }

    #[test]
    fn opens_once_the_pointer_rests() {
        let mut intent = HoverIntent::new();
        intent.pointer_seen(PointerKind::Mouse);
        let entered = intent.trigger_entered(1, TOOLTIP, CLOSED);
        assert_eq!(entered, [ClearTimer(Change)]);
        let moved = intent.trigger_moved(1, 4.0, 0.0, TOOLTIP, CLOSED);
        assert_eq!(moved, [ClearTimer(Rest), StartTimer(Rest, 600)]);
        let rested = intent.timer_ended(Rest, TOOLTIP, CLOSED);
        assert_eq!(rested, [Open(1)]);
    }

    #[test]
    fn a_small_move_keeps_resting_on_the_popup_s_trigger() {
        let mut intent = HoverIntent::new();
        intent.pointer_seen(PointerKind::Mouse);
        let fading = fading_from(1);
        intent.trigger_entered(1, TOOLTIP, fading);
        intent.trigger_moved(1, 4.0, 0.0, TOOLTIP, fading);
        let small = intent.trigger_moved(1, 1.0, 0.0, TOOLTIP, fading);
        assert_eq!(small, []);
        let elsewhere = intent.trigger_moved(2, 1.0, 0.0, TOOLTIP, fading);
        assert_eq!(elsewhere, [ClearTimer(Rest), StartTimer(Rest, 600)]);
    }

    #[test]
    fn moves_before_entering_do_not_open() {
        let mut intent = HoverIntent::new();
        intent.pointer_seen(PointerKind::Mouse);
        intent.trigger_moved(1, 4.0, 0.0, TOOLTIP, CLOSED);
        let rested = intent.timer_ended(Rest, TOOLTIP, CLOSED);
        assert_eq!(rested, []);
    }

    #[test]
    fn a_finger_does_not_open_a_mouse_only_popup() {
        let mut intent = HoverIntent::new();
        intent.pointer_seen(PointerKind::Touch);
        let entered = intent.trigger_entered(1, TOOLTIP, CLOSED);
        assert_eq!(entered, [ClearTimer(Change)]);
        let moved = intent.trigger_moved(1, 4.0, 0.0, TOOLTIP, CLOSED);
        assert_eq!(moved, []);
    }

    #[test]
    fn opens_after_the_open_delay() {
        let mut intent = HoverIntent::new();
        intent.pointer_seen(PointerKind::Mouse);
        let entered = intent.trigger_entered(1, CARD, CLOSED);
        assert_eq!(entered, [ClearTimer(Change), StartTimer(Change, 600)]);
        let ended = intent.timer_ended(Change, CARD, CLOSED);
        assert_eq!(ended, [Open(1)]);
    }

    #[test]
    fn moves_to_another_trigger_at_once() {
        let mut intent = HoverIntent::new();
        intent.pointer_seen(PointerKind::Mouse);
        let entered = intent.trigger_entered(2, TOOLTIP, open_on(1));
        assert_eq!(entered, [ClearTimer(Change), Open(2)]);
    }

    #[test]
    fn reopens_when_the_pointer_comes_back_while_it_fades() {
        let mut intent = HoverIntent::new();
        intent.pointer_seen(PointerKind::Mouse);
        intent.opened(OpenedWith::Hover);
        intent.closed(true);
        let fading = fading_from(1);
        let entered = intent.trigger_entered(1, TOOLTIP, fading);
        assert_eq!(entered, [ClearTimer(Change), Open(1)]);
    }

    #[test]
    fn stays_open_on_the_way_to_the_popup() {
        let mut intent = card_left_toward_popup();
        assert_eq!(intent.polygon_trigger(), Some(1));
        let gap = intent.pointer_moved(pointer_at(141.0, 124.0, 1010.0), CARD, open_on(1));
        assert_eq!(gap, [ClearTimer(Polygon)]);
        let over_popup = PolygonMove {
            over_popup: true,
            ..pointer_at(141.0, 130.0, 1020.0)
        };
        let landed = intent.pointer_moved(over_popup, CARD, open_on(1));
        assert_eq!(landed, [ClearTimer(Polygon)]);
        assert_eq!(intent.popup_entered(), [ClearTimer(Change)]);
        let gone = PolygonMove {
            is_leave: true,
            over_popup: true,
            ..pointer_at(300.0, 180.0, 1500.0)
        };
        let left = intent.popup_left(false, Some(gone), CARD, open_on(1));
        assert_eq!(
            left,
            [
                ClearTimer(Polygon),
                StopFollowingPointer,
                StartTimer(Change, 300)
            ]
        );
        let ended = intent.timer_ended(Change, CARD, open_on(1));
        assert_eq!(ended, [Close]);
    }

    #[test]
    fn closes_when_the_pointer_lingers_short_of_the_popup() {
        let mut intent = card_left_toward_popup();
        let outside_the_gap = pointer_at(95.0, 125.0, 1010.0);
        let lingering = intent.pointer_moved(outside_the_gap, CARD, open_on(1));
        assert_eq!(lingering, [ClearTimer(Polygon), StartTimer(Polygon, 40)]);
        let ended = intent.timer_ended(Polygon, CARD, open_on(1));
        assert_eq!(ended, [StopFollowingPointer, StartTimer(Change, 300)]);
    }

    #[test]
    fn a_press_keeps_it_open_when_the_pointer_leaves() {
        let mut intent = HoverIntent::new();
        intent.pointer_seen(PointerKind::Mouse);
        intent.opened(OpenedWith::Hover);
        intent.opened(OpenedWith::Press);
        let left = intent.trigger_left(1, leave_toward_popup(), CARD, open_on(1));
        assert_eq!(left, []);
    }

    #[test]
    fn an_open_child_keeps_the_polygon_open() {
        let mut intent = card_left_toward_popup();
        let outside_the_gap = pointer_at(95.0, 125.0, 1010.0);
        let with_child = PopupState {
            has_open_child: true,
            ..open_on(1)
        };
        let far = pointer_at(400.0, 400.0, 1020.0);
        let moved = intent.pointer_moved(far, CARD, with_child);
        assert_eq!(moved, [ClearTimer(Polygon)]);
        let lingering = intent.pointer_moved(outside_the_gap, CARD, open_on(1));
        assert_eq!(lingering, [ClearTimer(Polygon), StartTimer(Polygon, 40)]);
        let ended = intent.timer_ended(Polygon, CARD, with_child);
        assert_eq!(ended, []);
    }

    #[test]
    fn a_hover_opened_submenu_blocks_the_pointer_elsewhere() {
        let mut intent = HoverIntent::new();
        intent.pointer_seen(PointerKind::Mouse);
        let entered = intent.trigger_entered(1, SUBMENU, CLOSED);
        assert_eq!(entered, [ClearTimer(Change), StartTimer(Change, 100)]);
        let ended = intent.timer_ended(Change, SUBMENU, CLOSED);
        assert_eq!(ended, [Open(1)]);
        intent.opened(OpenedWith::Hover);
        let shown = intent.popup_shown(SUBMENU, open_on(1));
        assert_eq!(shown, [BlockPointerEvents(1, Tree)]);
        assert_eq!(
            intent.popup_entered(),
            [ClearTimer(Change), UnblockPointerEvents]
        );
        let shown_again = intent.popup_shown(SUBMENU, open_on(1));
        assert_eq!(shown_again, [BlockPointerEvents(1, Tree)]);
        let closed = intent.closed(true);
        assert_eq!(
            closed,
            [UnblockPointerEvents, ClearTimer(Change), ClearTimer(Rest)]
        );
    }

    #[test]
    fn moving_over_another_trigger_of_an_open_submenu_blocks_the_pointer() {
        let mut intent = HoverIntent::new();
        intent.pointer_seen(PointerKind::Mouse);
        let moved = intent.trigger_moved(2, 3.0, 0.0, SUBMENU, open_on(1));
        assert_eq!(moved, [BlockPointerEvents(2, Page), ClearTimer(Rest)]);
        intent.trigger_entered(2, SUBMENU, open_on(1));
        let moved_again = intent.trigger_moved(2, 3.0, 0.0, SUBMENU, open_on(1));
        assert_eq!(
            moved_again,
            [BlockPointerEvents(2, Page), ClearTimer(Rest), Open(2)]
        );
    }

    #[test]
    fn a_mouse_out_cancels_a_pending_open() {
        let mut intent = HoverIntent::new();
        intent.pointer_seen(PointerKind::Mouse);
        intent.trigger_entered(1, SUBMENU, CLOSED);
        let out = intent.trigger_mouse_out();
        assert_eq!(out, [ClearTimer(Change), ClearTimer(Rest)]);
        let ended = intent.timer_ended(Change, SUBMENU, CLOSED);
        assert_eq!(ended, []);
    }

    #[test]
    fn closing_stops_the_timers_and_the_polygon() {
        let mut intent = card_left_toward_popup();
        let closed = intent.closed(false);
        assert_eq!(
            closed,
            [StopFollowingPointer, ClearTimer(Change), ClearTimer(Rest)]
        );
        assert_eq!(intent.polygon_trigger(), None);
    }
}

mod group {
    use ndekoui_core::hover_intent::GroupAction::{ClearReset, Close, SetInstant, StartReset};
    use ndekoui_core::hover_intent::{DelayGroup, GroupDelay};

    /// ndekoui's tooltip provider: 400 ms to open, forgotten 400 ms after
    /// the last tooltip closed.
    fn provider() -> DelayGroup {
        let delay = GroupDelay {
            open: Some(400),
            close: None,
        };
        DelayGroup::new(delay, 400)
    }

    #[test]
    fn the_next_tooltip_opens_at_once_and_the_first_closes() {
        let mut group = provider();
        assert_eq!(group.active(), None);
        assert_eq!(group.opened(1), [ClearReset, SetInstant(1, false)]);
        assert_eq!(group.active(), Some(1));
        let open_delay = group.delay().open;
        assert_eq!(open_delay, Some(0));
        let second = group.opened(2);
        assert_eq!(
            second,
            [
                ClearReset,
                SetInstant(2, true),
                SetInstant(1, true),
                Close(1)
            ]
        );
        assert_eq!(group.closed(1), []);
    }

    #[test]
    fn forgets_the_last_tooltip_after_the_timeout() {
        let mut group = provider();
        group.opened(1);
        assert_eq!(group.closed(1), [SetInstant(1, false), StartReset(400)]);
        assert_eq!(group.active(), Some(1));
        assert_eq!(group.reset_ended(false), [SetInstant(1, false), ClearReset]);
        assert_eq!(group.active(), None);
        let open_delay = group.delay().open;
        assert_eq!(open_delay, Some(400));
    }

    #[test]
    fn reopening_within_the_timeout_keeps_the_group() {
        let mut group = provider();
        group.opened(1);
        group.closed(1);
        let reopened = group.opened(1);
        assert_eq!(
            reopened,
            [ClearReset, SetInstant(1, false), SetInstant(1, false)]
        );
        assert_eq!(group.reset_ended(false), []);
        assert_eq!(group.active(), Some(1));
    }

    #[test]
    fn a_tooltip_removed_while_open_leaves_the_group() {
        let mut group = provider();
        group.opened(3);
        assert_eq!(group.removed(3, true), [ClearReset]);
        assert_eq!(group.active(), None);
    }
}
