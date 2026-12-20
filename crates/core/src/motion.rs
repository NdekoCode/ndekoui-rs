//! Motion math without a DOM, as ndekoui's motion 14.9.1 does it: springs,
//! transitions with what CSS needs to play them, presences as data, for one
//! element or the rows of a keyed list, with the pins that pop leaving rows
//! out of the flow, the style of a box whose sides follow its content, the
//! start of an indicator that travels between the choices of a group, the
//! plan of a word roll, the slots and digit wheels of a motion number, a
//! drag with momentum and the keys of a list put in order, values moved
//! frame by frame, and endless keyframe loops.
//! The flavour crates re-export it next to their motion parts.

mod drag;
mod follow;
mod interactive_ancestor;
mod keyframe_loop;
mod look;
mod morph;
mod motion_number;
mod pop;
mod presence;
mod presence_list;
mod reorder_keys;
mod reveal;
mod scroll;
mod size;
mod spring;
mod spring_value;
mod still;
mod transition;
mod travel;
mod value;
mod word_roll;

pub use drag::{
    AxisBounds, AxisElastic, BoxSides, DEFAULT_ELASTIC, DRAG_AXES, DRAG_THRESHOLD, DragAxis,
    DragBounds, DragDirection, DragElastic, DragRelease, Inertia, InertiaOptions, PanHistory,
    PanInfo, PanSample, RELEASE_FRAME, Release, along, constrain, is_drag, release_path,
};
pub use follow::SpringFollow;
pub use interactive_ancestor::INTERACTIVE_ANCESTOR;
pub use keyframe_loop::{EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopTrack, LoopValue};
pub use look::Look;
pub use morph::{
    MORPH_TRANSITION, MorphCourse, MorphFade, MorphFrame, MorphPart, MorphPath, MorphShadow,
    morph_course, morph_frames,
};
pub use motion_number::{
    CELL_COUNT, DigitWheel, NumberSlot, NumberSlotContent, NumberTrend, NumberTrendState,
    WheelMove, is_drawn, number_slots, number_structure, strip_text, translate_of_cell,
    wrap_into_strip,
};
pub use pop::{Point, PopBox, PopMeasure, with_pin};
pub use presence::{
    Length, PresenceMotion, PresencePhase, PresenceReading, PresenceState, PresenceStep, Target,
};
pub use presence_list::{PresenceListEntry, PresenceListState, PresenceMode};
pub use reorder_keys::{ReorderKeyAction, ReorderKeyPress, reorder_key_action};
pub use reveal::{Reveal, RevealPhase};
pub use scroll::{
    ScrollAxis, ScrollBoost, ScrollOffset, map_range, offset_transform, scale_transform,
    scrolled_share, wrap,
};
pub use size::{MeasuredSize, SizeAxis, size_style};
pub use spring::{Spring, SpringOptions, SpringSample};
pub use spring_value::SpringValue;
pub use still::without_moves;
pub use transition::{CssTiming, CubicBezier, Transition};
pub use travel::{PageBox, TRAVEL_END, TRAVEL_ORIGIN, TravelStart, travel_start};
pub use value::{Glide, ValueVelocity};
pub use word_roll::{
    RollTiming, SlotPlan, WordRollDirection, WordRollState, node_key, plan_slots, word_key,
    words_of_text,
};
