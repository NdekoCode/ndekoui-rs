use gpui::Role;
use ndekoui_gpui::icons::{ServerIcon, SmartphoneIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::animated_beam::{
    AnimatedBeam, BeamNode, BeamNodeSize, use_beam_anchor,
};

pub struct AnimatedBeamSync {
    key: Key,
}

component!(AnimatedBeamSync);
ndekoui_gpui::default_new!(AnimatedBeamSync);

#[allow(dead_code)]
impl AnimatedBeamSync {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AnimatedBeamSync {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let container = use_beam_anchor(window, cx);
        let phone = use_beam_anchor(window, cx);
        let server = use_beam_anchor(window, cx);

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
            .aria_label("A phone and a server send changes to each other")
            .child(
                BeamNode::new()
                    .node_ref(phone)
                    .size(BeamNodeSize::Lg)
                    .child(SmartphoneIcon::new()),
            )
            .child(
                BeamNode::new()
                    .node_ref(server)
                    .size(BeamNodeSize::Lg)
                    .child(ServerIcon::new()),
            )
            .child(
                AnimatedBeam::new()
                    .container_ref(container)
                    .from_ref(phone)
                    .to_ref(server)
                    .curvature(-36.0),
            )
            .child(
                AnimatedBeam::new()
                    .container_ref(container)
                    .from_ref(phone)
                    .to_ref(server)
                    .curvature(36.0)
                    .reverse(true)
                    .delay(1.5),
            )
            .child(container.probe())
    }
}
