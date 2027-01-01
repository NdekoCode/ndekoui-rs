//! Moves: presence, swaps, travels, slides, springs, drags and morphs.
//!
//! A move hands two things. `look()` is what its style would be on the web, sampled for the
//! present draw. `.carried(move)`, last in the chain of the element, lets the move read the box
//! the layout gave it and draw it somewhere else, on that same draw. Where only the box matters,
//! `probe()` is a child that reads it.

mod ancestor_activity;
mod carry;
mod course;
mod drag;
mod entrance;
mod follow;
mod keyframe_loop;
mod morph;
mod moving;
mod page_moves;
mod pose;
mod presence;
mod presence_list;
mod scroll;
mod size;
mod slide;
mod spring_value;
mod stretch;
mod transition_status;
mod travel;
mod wheel;

use gpui::{App, Window};

use crate::state::{Signal, use_signal};

pub use ancestor_activity::{AncestorActivity, use_ancestor_activity};
pub use carry::{Carried, Carry, Mover, watch};
pub use course::Course;
pub use drag::{Drag, DragArea, DragLimits, DragOptions, use_drag, use_drag_area};
pub use entrance::use_entrance;
pub use follow::{SpringValue, use_spring_value as use_spring_follow};
pub use keyframe_loop::{
    EASE_IN_OUT, KeyframeLoop, KeyframeLoopMark, LoopTiming, LoopValue, use_keyframe_loop,
};
pub use morph::{
    Morph, MorphGroup, MorphOptions, MorphSide, MorphSwap, use_morph, use_morph_group,
};
pub use moving::{use_moving_look, use_moving_value, use_size_look};
pub use ndekoui_core::motion::{
    AxisBounds, AxisElastic, BoxSides, CubicBezier, DRAG_THRESHOLD, DragAxis, DragDirection,
    DragElastic, Glide, Length, Look, MORPH_TRANSITION, MeasuredSize, MorphShadow, NumberSlot,
    NumberSlotContent, NumberTrend, NumberTrendState, PageBox, PanInfo, Point, PresenceMode,
    PresenceMotion, ReorderKeyAction, ReorderKeyPress, Reveal, RevealPhase, RollTiming,
    ScrollBoost, ScrollOffset, SizeAxis, SlotPlan, Spring, SpringFollow, SpringOptions,
    SpringSample, Target, Transition, ValueVelocity, WordRollDirection, WordRollState, constrain,
    is_drawn, map_range, node_key, number_slots, number_structure, reorder_key_action, strip_text,
    without_moves, word_key, words_of_text, wrap,
};
pub use ndekoui_core::transition_status::{TransitionOptions, TransitionState, TransitionStatus};
pub use page_moves::{focus_after_draw, named_place, reveal_in, scroll_to_start, use_named_scroll};
pub use presence::{Presence, PresenceRow, use_presence, use_row_presence};
pub use presence_list::{
    PresenceItem, PresenceList, use_entering_presence_list, use_presence_list, use_swap,
};
pub use scroll::{
    ElementInView, InViewOptions, ScrollContainer, ScrollThrough, use_in_view_within, use_reveal,
    use_scroll_container, use_scroll_through,
};
pub use size::{MeasuredElement, use_measured_size};
pub use slide::{LayoutSlide, SlideItem, use_layout_slide};
pub use spring_value::use_spring_value;
pub use transition_status::{
    TransitionPresence, use_transition_status, use_transition_status_then,
    use_transition_status_with,
};
pub use travel::{Travel, TravelGroup, use_position_travel, use_travel, use_travel_group};
pub use wheel::{DigitStrip, use_digit_wheel};

/// Whether the system asks for less motion. A change of the setting draws every window again.
pub fn prefers_reduced_motion(cx: &App) -> bool {
    cx.reduce_motion()
}

/// The same as a signal, for the closures that outlive the draw.
#[track_caller]
pub fn use_prefers_reduced_motion(window: &mut Window, cx: &mut App) -> Signal<bool> {
    let now = prefers_reduced_motion(cx);
    let kept = use_signal(window, cx, || now);
    let has_changed = *kept.peek() != now;
    if has_changed {
        kept.set(now);
    }
    kept
}
