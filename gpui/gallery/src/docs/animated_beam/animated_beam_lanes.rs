use gpui::Role;
use ndekoui_gpui::icons::{MonitorIcon, ServerIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::animated_beam::{
    AnimatedBeam, BeamNode, BeamNodeMaterial, BeamNodeSize, use_beam_anchor,
};

const NODE_HALF_WIDTH: f64 = 32.0;

const LANE_OFFSET: f64 = 10.0;

pub struct AnimatedBeamLanes {
    key: Key,
}

component!(AnimatedBeamLanes);
ndekoui_gpui::default_new!(AnimatedBeamLanes);

#[allow(dead_code)]
impl AnimatedBeamLanes {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AnimatedBeamLanes {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let container = use_beam_anchor(window, cx);
        let app = use_beam_anchor(window, cx);
        let api = use_beam_anchor(window, cx);

        div()
            .look(
                Look::new()
                    .relative()
                    .flex()
                    .w_full()
                    .max_w_96()
                    .items_center()
                    .justify_between()
                    .px_2()
                    .py_12(),
            )
            .role(Role::Image)
            .aria_label(
                "An app sends a request to the server on the upper lane and gets the answer back on the lower lane",
            )
            .child(
                BeamNode::new()
                    .node_ref(app)
                    .size(BeamNodeSize::Lg)
                    .child(MonitorIcon::new()),
            )
            .child(
                BeamNode::new()
                    .node_ref(api)
                    .size(BeamNodeSize::Lg)
                    .material(BeamNodeMaterial::Gem)
                    .child(ServerIcon::new()),
            )
            .child(
                AnimatedBeam::new()
                    .container_ref(container)
                    .from_ref(app)
                    .to_ref(api)
                    .start_x_offset(NODE_HALF_WIDTH)
                    .end_x_offset(-NODE_HALF_WIDTH)
                    .start_y_offset(-LANE_OFFSET)
                    .end_y_offset(-LANE_OFFSET)
                    .duration(2.0)
                    .repeat_delay(2.0),
            )
            .child(
                AnimatedBeam::new()
                    .container_ref(container)
                    .from_ref(app)
                    .to_ref(api)
                    .start_x_offset(NODE_HALF_WIDTH)
                    .end_x_offset(-NODE_HALF_WIDTH)
                    .start_y_offset(LANE_OFFSET)
                    .end_y_offset(LANE_OFFSET)
                    .duration(2.0)
                    .repeat_delay(2.0)
                    .delay(2.0)
                    .reverse(true),
            )
            .child(container.probe())
    }
}
