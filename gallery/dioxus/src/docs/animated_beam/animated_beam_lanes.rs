//! The two lanes of ndekoui's Animated Beam page, as
//! `app/docs/animated-beam/animated-beam-lanes.tsx` draws them.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MonitorIcon, ServerIcon};

use crate::components::core::animated_beam::{
    AnimatedBeam, BeamNode, BeamNodeMaterial, BeamNodeSize, use_beam_anchor,
};

const NODE_HALF_WIDTH: f64 = 32.0;

const LANE_OFFSET: f64 = 10.0;

#[component]
pub fn AnimatedBeamLanes() -> Element {
    let container = use_beam_anchor();
    let app = use_beam_anchor();
    let api = use_beam_anchor();

    rsx! {
        div {
            "data-ndekoui-beam": container.mark(),
            onmounted: move |event| container.on_mounted(event),
            role: "img",
            "aria-label": "An app sends a request to the server on the upper lane and gets the answer back on the lower lane",
            class: "relative flex w-full max-w-sm items-center justify-between px-2 py-12",
            BeamNode {
                node_ref: app,
                size: BeamNodeSize::Lg,
                MonitorIcon {}
            }
            BeamNode {
                node_ref: api,
                size: BeamNodeSize::Lg,
                material: BeamNodeMaterial::Gem,
                ServerIcon {}
            }
            AnimatedBeam {
                container_ref: container,
                from_ref: app,
                to_ref: api,
                start_x_offset: NODE_HALF_WIDTH,
                end_x_offset: -NODE_HALF_WIDTH,
                start_y_offset: -LANE_OFFSET,
                end_y_offset: -LANE_OFFSET,
                duration: 2.0,
                repeat_delay: 2.0,
            }
            AnimatedBeam {
                container_ref: container,
                from_ref: app,
                to_ref: api,
                start_x_offset: NODE_HALF_WIDTH,
                end_x_offset: -NODE_HALF_WIDTH,
                start_y_offset: LANE_OFFSET,
                end_y_offset: LANE_OFFSET,
                duration: 2.0,
                repeat_delay: 2.0,
                delay: 2.0,
                reverse: true,
            }
        }
    }
}
