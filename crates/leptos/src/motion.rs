//! The shared part of the motion module that the items import: the motion
//! math of `ndekoui-core`, which gives springs, transitions, presences, the
//! style of a box that follows its content and the plan of a word roll, the
//! `Presence` part, which plays a presence on an element or on the rows of a
//! keyed list, popped out of the flow or not, the measure of an element's
//! size as it changes, the indicator that travels between the choices of a
//! group, the slide of children to their new places, the digit wheel of a
//! motion number, drag with momentum, endless keyframe loops, Base UI's transition status, the
//! dating of an element's transitions from the change that began them, and the
//! reduced motion preference, as ndekoui's `usePrefersReducedMotion` gives
//! it.

mod ancestor_activity;
mod drag;
mod entrance;
mod follow;
mod frame_loop;
mod in_view;
mod keyframe_loop;
mod morph;
mod page;
mod pop;
mod presence;
mod presence_list;
mod scroll;
mod size;
mod slide;
mod spring_value;
mod timeline;
mod transition_status;
mod travel;
mod wheel;

use std::cell::OnceCell;

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;

pub use ancestor_activity::{AncestorActivity, use_ancestor_activity};
pub use drag::{Drag, DragArea, DragAreaNode, DragLimits, DragNode, DragOptions, use_drag};
pub use entrance::use_entrance;
pub use follow::{SpringValue, use_spring_value as use_spring_follow};
pub use frame_loop::use_frame_loop;
pub use in_view::{InViewOptions, use_in_view_within, use_reveal};
pub use keyframe_loop::{
    EASE_IN_OUT, KeyframeLoop, KeyframeLoopNode, LoopTiming, LoopValue, use_keyframe_loop,
};
pub use morph::{
    MorphGroup, MorphNode, MorphOptions, MorphSide, MorphSwap, use_morph, use_morph_group,
};
pub use ndekoui_core::motion::{LoopTrack, Look};
pub use ndekoui_core::motion::{MORPH_TRANSITION, MorphShadow, without_moves};
pub use ndekoui_core::motion::{
    BoxSides, CssTiming, CubicBezier, DragAxis, DragDirection, DragElastic, Glide, Length, MeasuredSize,
    NumberSlot, NumberSlotContent, NumberTrend, NumberTrendState, PanInfo, Point, PresenceMode,
    PresenceMotion, ReorderKeyAction, ReorderKeyPress, RollTiming, SizeAxis, SlotPlan, Spring,
    SpringOptions, SpringSample, Target, Transition, ValueVelocity, WordRollDirection, WordRollState, is_drawn,
    node_key, number_slots, number_structure, reorder_key_action, size_style, strip_text, word_key,
    words_of_text,
};
pub use ndekoui_core::transition_status::{TransitionOptions, TransitionState, TransitionStatus};
pub use page::{
    PlayTiming, PlayedKeyframes, listen, observe_screen, observe_size, register_property,
};
pub use presence::{Presence, PresenceNode, PresenceRow, use_presence, use_row_presence};
pub use presence_list::{
    PresenceItem, PresenceList, use_entering_presence_list, use_presence_list, use_swap,
};
pub use ndekoui_core::motion::{
    Reveal, RevealPhase, ScrollBoost, ScrollOffset, map_range, offset_transform, scale_transform,
    wrap,
};
pub use scroll::{
    ElementNode, ScrollPosition, use_scroll, use_scroll_progress, use_spring,
};
pub use size::{MeasuredElement, MeasuredNode, use_measured_size};
pub use slide::{LayoutSlide, LayoutSlideItem, LayoutSlideNode, use_layout_slide};
pub use timeline::date_from_change;
pub use spring_value::use_spring_value;
pub(crate) use transition_status::render_deferred_steps;
pub use transition_status::{
    TransitionPresence, TransitionPresenceNode, use_open_change_complete, use_transition_status,
    use_transition_status_then, use_transition_status_with,
};
pub use travel::{
    BothNodes, Travel, TravelGroup, TravelNode, use_position_travel, use_travel, use_travel_group,
};
pub use wheel::{DigitStrip, DigitStripNode, use_digit_wheel};

/// The system's reduced motion setting, as a media query.
const REDUCED_MOTION_QUERY: &str = "(prefers-reduced-motion: reduce)";

thread_local! {
    /// The setting as the page last saw it, once a component has mounted.
    /// One listener follows it for the whole page.
    static PAGE_PREFERENCE: OnceCell<ArcRwSignal<bool>> = const { OnceCell::new() };
}

/// Whether the system asks for reduced motion. It is `false` while the page
/// is first drawn, so the server's render and the hydration agree, then the
/// system's setting, followed as it changes. A component mounted later starts
/// from the setting the page already knows.
pub fn use_prefers_reduced_motion() -> Signal<bool> {
    let known = known_preference();
    let (prefers, set_prefers) = signal(known);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let page_preference = page_preference();
        let reduce = page_preference.get();
        set_prefers.set(reduce);
    });
    prefers.into()
}

/// The setting, when a component of the page has already read it.
fn known_preference() -> bool {
    PAGE_PREFERENCE.with(|cell| {
        let preference = cell.get();
        preference.is_some_and(|preference| preference.get_untracked())
    })
}

/// The page's setting, read and followed from the first call on.
fn page_preference() -> ArcRwSignal<bool> {
    PAGE_PREFERENCE.with(|cell| {
        let preference = cell.get_or_init(follow_preference);
        preference.clone()
    })
}

/// Reads the setting, then follows it for as long as the page lives.
fn follow_preference() -> ArcRwSignal<bool> {
    let preference = ArcRwSignal::new(false);
    let window = window();
    let matched = window.match_media(REDUCED_MOTION_QUERY);
    let query = matched.ok().flatten();
    let Some(query) = query else {
        return preference;
    };
    let reduce = query.matches();
    preference.set(reduce);

    let follower = preference.clone();
    let watched = query.clone();
    let on_change = Closure::<dyn Fn()>::new(move || {
        let reduce = watched.matches();
        follower.set(reduce);
    });
    let listener = on_change.as_ref().unchecked_ref();
    let _ = query.add_event_listener_with_callback("change", listener);
    on_change.forget();
    preference
}
