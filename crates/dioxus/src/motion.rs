//! The shared part of the motion module that the items import: the motion
//! math of `ndekoui-core`, which gives springs, transitions, presences, the
//! style of a box that follows its content and the plan of a word roll, the
//! `Presence` part, which plays a presence on an element or on the rows of a
//! keyed list, popped out of the flow or not, the measure of an element's
//! size as it changes, the indicator that travels between the choices of a
//! group, the slide of children to their new places, the digit wheel of a
//! motion number, drag with momentum, endless keyframe loops, Base UI's
//! transition status, the dating of an element's transitions from the
//! change that began them, and the reduced motion preference, as ndekoui's
//! `usePrefersReducedMotion` gives it.

mod ancestor_activity;
mod drag;
mod entrance;
mod follow;
mod keyframe_loop;
mod morph;
mod pop;
mod presence;
mod presence_list;
mod script;
mod scroll;
mod size;
mod slide;
mod spring_value;
mod timeline;
mod transition_status;
mod travel;
mod wheel;

use dioxus::core::spawn_forever;
use dioxus::prelude::*;

pub use ancestor_activity::{AncestorActivity, use_ancestor_activity};
pub use drag::{Drag, DragArea, DragLimits, DragOptions, use_drag, use_drag_area};
pub use entrance::use_entrance;
pub use follow::{SpringValue, use_spring_value as use_spring_follow};
pub use keyframe_loop::{
    EASE_IN_OUT, KeyframeLoop, KeyframeLoopMark, LoopTiming, LoopValue, use_keyframe_loop,
};
pub use ndekoui_core::motion::{LoopTrack, Look};
pub use morph::{
    Morph, MorphGroup, MorphOptions, MorphSide, MorphSwap, use_morph, use_morph_group,
};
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
pub use presence::{Presence, PresenceRow, use_presence, use_row_presence};
pub use presence_list::{
    PresenceItem, PresenceList, use_entering_presence_list, use_presence_list, use_swap,
};
pub use script::{PageScript, RunningScript, use_page_script, use_running_script};
pub use ndekoui_core::motion::{Reveal, RevealPhase, ScrollOffset, offset_transform};
pub use scroll::{
    ElementInView, InViewOptions, ScrollContainer, offset_literal, scroll_script, spring_literal,
    use_in_view_within, use_reveal, use_scroll_container,
};
pub use size::{MeasuredElement, use_measured_size};
pub use slide::{LayoutSlide, use_layout_slide};
pub use timeline::{date_look_from_change, use_moves_mark};
pub use spring_value::use_spring_value;
pub(crate) use transition_status::render_deferred_steps;
pub use transition_status::{
    TransitionPresence, use_open_change_complete, use_transition_status, use_transition_status_then,
    use_transition_status_with,
};
pub use travel::{Travel, TravelGroup, use_position_travel, use_travel, use_travel_group};
pub use wheel::{DigitStrip, use_digit_wheel};

/// Sends the system's reduced motion setting, then sends it again each time
/// it changes. It runs for as long as the app does. A script reads it, since
/// Dioxus desktop and mobile run Rust outside the webview.
const FOLLOW_PREFERENCE: &str = r#"
const query = window.matchMedia("(prefers-reduced-motion: reduce)");
dioxus.send(query.matches);
query.addEventListener("change", (event) => {
  dioxus.send(event.matches);
});
await dioxus.recv();
"#;

/// The setting as the app last saw it.
static PREFERENCE: GlobalSignal<bool> = Signal::global(|| false);
/// Whether a component has started following the setting.
static IS_FOLLOWED: GlobalSignal<bool> = Signal::global(|| false);

/// Whether the system asks for reduced motion. It is `false` while the app
/// is first drawn, so the server's render and the hydration agree, then the
/// system's setting, followed as it changes. A component mounted later starts
/// from the setting the app already knows.
pub fn use_prefers_reduced_motion() -> ReadSignal<bool> {
    // Effects run after mount, and never on the server.
    use_effect(follow_once);
    use_hook(read_preference)
}

/// The setting, read-only. Each one is kept until its component goes away,
/// so a component makes it once rather than on every render.
fn read_preference() -> ReadSignal<bool> {
    let preference = PREFERENCE.signal();
    ReadSignal::new(preference)
}

/// Starts following the setting, once for the whole app.
fn follow_once() {
    let is_followed = *IS_FOLLOWED.peek();
    if is_followed {
        return;
    }
    *IS_FOLLOWED.write() = true;
    spawn_forever(follow_preference());
}

async fn follow_preference() {
    let mut script = document::eval(FOLLOW_PREFERENCE);
    loop {
        let received = script.recv::<bool>().await;
        let Ok(reduce) = received else {
            return;
        };
        *PREFERENCE.write() = reduce;
    }
}
