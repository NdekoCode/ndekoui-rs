//! The two-way sync of ndekoui's Animated Beam page, as
//! `app/docs/animated-beam/animated-beam-sync.tsx` draws it.

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ServerIcon, SmartphoneIcon};

use crate::components::core::animated_beam::{AnimatedBeam, BeamNode, BeamNodeSize};

#[component]
pub fn AnimatedBeamSync() -> impl IntoView {
    let container = NodeRef::<Div>::new();
    let phone = NodeRef::<Div>::new();
    let server = NodeRef::<Div>::new();

    view! {
        <div
            node_ref=container
            role="img"
            aria-label="A phone and a server send changes to each other"
            class="relative flex w-full max-w-sm items-center justify-between px-2 py-12"
        >
            <BeamNode node_ref=phone size=BeamNodeSize::Lg>
                <SmartphoneIcon />
            </BeamNode>
            <BeamNode node_ref=server size=BeamNodeSize::Lg>
                <ServerIcon />
            </BeamNode>
            <AnimatedBeam container_ref=container from_ref=phone to_ref=server curvature=-36.0 />
            <AnimatedBeam
                container_ref=container
                from_ref=phone
                to_ref=server
                curvature=36.0
                reverse=true
                delay=1.5
            />
        </div>
    }
}
