//! The two-way sync of ndekoui's Animated Beam page, as
//! `app/docs/animated-beam/animated-beam-sync.tsx` draws it.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ServerIcon, SmartphoneIcon};

use crate::components::core::animated_beam::{
    AnimatedBeam, BeamNode, BeamNodeSize, use_beam_anchor,
};

#[component]
pub fn AnimatedBeamSync() -> Element {
    let container = use_beam_anchor();
    let phone = use_beam_anchor();
    let server = use_beam_anchor();

    rsx! {
        div {
            "data-ndekoui-beam": container.mark(),
            onmounted: move |event| container.on_mounted(event),
            role: "img",
            "aria-label": "A phone and a server send changes to each other",
            class: "relative flex w-full max-w-sm items-center justify-between px-2 py-12",
            BeamNode {
                node_ref: phone,
                size: BeamNodeSize::Lg,
                SmartphoneIcon {}
            }
            BeamNode {
                node_ref: server,
                size: BeamNodeSize::Lg,
                ServerIcon {}
            }
            AnimatedBeam {
                container_ref: container,
                from_ref: phone,
                to_ref: server,
                curvature: -36.0,
            }
            AnimatedBeam {
                container_ref: container,
                from_ref: phone,
                to_ref: server,
                curvature: 36.0,
                reverse: true,
                delay: 1.5,
            }
        }
    }
}
