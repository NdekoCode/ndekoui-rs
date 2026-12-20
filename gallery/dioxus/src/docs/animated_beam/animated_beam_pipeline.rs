//! The pipeline of ndekoui's Animated Beam page, as
//! `app/docs/animated-beam/animated-beam-pipeline.tsx` draws it: the light
//! goes from step to step.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BellIcon, CpuIcon, DatabaseIcon, UploadIcon};

use crate::components::core::animated_beam::{
    AnimatedBeam, BeamNode, BeamNodeMaterial, BeamNodeSize, use_beam_anchor,
};

const STEP_DURATION: f64 = 1.4;

const SECOND_STEP_DELAY: f64 = STEP_DURATION;

const THIRD_STEP_DELAY: f64 = STEP_DURATION * 2.0;

const RELAY_PAUSE: f64 = STEP_DURATION * 2.0;

#[component]
pub fn AnimatedBeamPipeline() -> Element {
    let container = use_beam_anchor();
    let upload = use_beam_anchor();
    let process = use_beam_anchor();
    let store = use_beam_anchor();
    let notify = use_beam_anchor();

    rsx! {
        div {
            "data-ndekoui-beam": container.mark(),
            onmounted: move |event| container.on_mounted(event),
            role: "img",
            "aria-label": "A file is uploaded, processed, stored, then a notification goes out",
            class: "relative flex w-full max-w-md items-center justify-between px-2 py-10",
            BeamNode {
                node_ref: upload,
                size: BeamNodeSize::Sm,
                UploadIcon {}
            }
            BeamNode {
                node_ref: process,
                size: BeamNodeSize::Sm,
                CpuIcon {}
            }
            BeamNode {
                node_ref: store,
                size: BeamNodeSize::Sm,
                DatabaseIcon {}
            }
            BeamNode {
                node_ref: notify,
                material: BeamNodeMaterial::Gem,
                size: BeamNodeSize::Sm,
                BellIcon {}
            }
            AnimatedBeam {
                container_ref: container,
                from_ref: upload,
                to_ref: process,
                duration: STEP_DURATION,
                repeat_delay: RELAY_PAUSE,
            }
            AnimatedBeam {
                container_ref: container,
                from_ref: process,
                to_ref: store,
                duration: STEP_DURATION,
                delay: SECOND_STEP_DELAY,
                repeat_delay: RELAY_PAUSE,
            }
            AnimatedBeam {
                container_ref: container,
                from_ref: store,
                to_ref: notify,
                duration: STEP_DURATION,
                delay: THIRD_STEP_DELAY,
                repeat_delay: RELAY_PAUSE,
            }
        }
    }
}
