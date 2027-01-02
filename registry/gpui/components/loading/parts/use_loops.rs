use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoopGate {
    pub can_loop: bool,
    pub is_still: bool,
}

#[track_caller]
pub fn use_loop_gate(window: &mut Window, cx: &mut App, is_running: bool) -> LoopGate {
    let should_reduce_motion = use_prefers_reduced_motion(window, cx);
    let is_still = should_reduce_motion();
    let can_loop = is_running && !is_still;
    LoopGate { can_loop, is_still }
}
