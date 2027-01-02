use gpui::Role;
use ndekoui_gpui::icons::{BellIcon, CpuIcon, DatabaseIcon, UploadIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::animated_beam::{
    AnimatedBeam, BeamNode, BeamNodeMaterial, BeamNodeSize, use_beam_anchor,
};

const STEP_DURATION: f64 = 1.4;

const SECOND_STEP_DELAY: f64 = STEP_DURATION;

const THIRD_STEP_DELAY: f64 = STEP_DURATION * 2.0;

const RELAY_PAUSE: f64 = STEP_DURATION * 2.0;

pub struct AnimatedBeamPipeline {
    key: Key,
}

component!(AnimatedBeamPipeline);
ndekoui_gpui::default_new!(AnimatedBeamPipeline);

#[allow(dead_code)]
impl AnimatedBeamPipeline {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AnimatedBeamPipeline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let container = use_beam_anchor(window, cx);
        let upload = use_beam_anchor(window, cx);
        let process = use_beam_anchor(window, cx);
        let store = use_beam_anchor(window, cx);
        let notify = use_beam_anchor(window, cx);

        div()
            .look(
                Look::new()
                    .relative()
                    .flex()
                    .w_full()
                    .max_w(rems(28.0))
                    .items_center()
                    .justify_between()
                    .px_2()
                    .py_10(),
            )
            .role(Role::Image)
            .aria_label("A file is uploaded, processed, stored, then a notification goes out")
            .child(
                BeamNode::new()
                    .node_ref(upload)
                    .size(BeamNodeSize::Sm)
                    .child(UploadIcon::new()),
            )
            .child(
                BeamNode::new()
                    .node_ref(process)
                    .size(BeamNodeSize::Sm)
                    .child(CpuIcon::new()),
            )
            .child(
                BeamNode::new()
                    .node_ref(store)
                    .size(BeamNodeSize::Sm)
                    .child(DatabaseIcon::new()),
            )
            .child(
                BeamNode::new()
                    .node_ref(notify)
                    .material(BeamNodeMaterial::Gem)
                    .size(BeamNodeSize::Sm)
                    .child(BellIcon::new()),
            )
            .child(
                AnimatedBeam::new()
                    .container_ref(container)
                    .from_ref(upload)
                    .to_ref(process)
                    .duration(STEP_DURATION)
                    .repeat_delay(RELAY_PAUSE),
            )
            .child(
                AnimatedBeam::new()
                    .container_ref(container)
                    .from_ref(process)
                    .to_ref(store)
                    .duration(STEP_DURATION)
                    .delay(SECOND_STEP_DELAY)
                    .repeat_delay(RELAY_PAUSE),
            )
            .child(
                AnimatedBeam::new()
                    .container_ref(container)
                    .from_ref(store)
                    .to_ref(notify)
                    .duration(STEP_DURATION)
                    .delay(THIRD_STEP_DELAY)
                    .repeat_delay(RELAY_PAUSE),
            )
            .child(container.probe())
    }
}
