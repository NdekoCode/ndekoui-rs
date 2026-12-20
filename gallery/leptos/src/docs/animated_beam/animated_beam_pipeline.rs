//! The pipeline of ndekoui's Animated Beam page, as
//! `app/docs/animated-beam/animated-beam-pipeline.tsx` draws it: the light
//! goes from step to step.

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{BellIcon, CpuIcon, DatabaseIcon, UploadIcon};

use crate::components::core::animated_beam::{
    AnimatedBeam, BeamNode, BeamNodeMaterial, BeamNodeSize,
};

const STEP_DURATION: f64 = 1.4;

const SECOND_STEP_DELAY: f64 = STEP_DURATION;

const THIRD_STEP_DELAY: f64 = STEP_DURATION * 2.0;

const RELAY_PAUSE: f64 = STEP_DURATION * 2.0;

#[component]
pub fn AnimatedBeamPipeline() -> impl IntoView {
    let container = NodeRef::<Div>::new();
    let upload = NodeRef::<Div>::new();
    let process = NodeRef::<Div>::new();
    let store = NodeRef::<Div>::new();
    let notify = NodeRef::<Div>::new();

    view! {
        <div
            node_ref=container
            role="img"
            aria-label="A file is uploaded, processed, stored, then a notification goes out"
            class="relative flex w-full max-w-md items-center justify-between px-2 py-10"
        >
            <BeamNode node_ref=upload size=BeamNodeSize::Sm>
                <UploadIcon />
            </BeamNode>
            <BeamNode node_ref=process size=BeamNodeSize::Sm>
                <CpuIcon />
            </BeamNode>
            <BeamNode node_ref=store size=BeamNodeSize::Sm>
                <DatabaseIcon />
            </BeamNode>
            <BeamNode node_ref=notify material=BeamNodeMaterial::Gem size=BeamNodeSize::Sm>
                <BellIcon />
            </BeamNode>
            <AnimatedBeam
                container_ref=container
                from_ref=upload
                to_ref=process
                duration=STEP_DURATION
                repeat_delay=RELAY_PAUSE
            />
            <AnimatedBeam
                container_ref=container
                from_ref=process
                to_ref=store
                duration=STEP_DURATION
                delay=SECOND_STEP_DELAY
                repeat_delay=RELAY_PAUSE
            />
            <AnimatedBeam
                container_ref=container
                from_ref=store
                to_ref=notify
                duration=STEP_DURATION
                delay=THIRD_STEP_DELAY
                repeat_delay=RELAY_PAUSE
            />
        </div>
    }
}
