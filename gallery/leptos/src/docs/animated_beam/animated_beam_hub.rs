//! The hub of ndekoui's Animated Beam page, as
//! `app/docs/animated-beam/animated-beam-hub.tsx` draws it.

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CalendarIcon, DatabaseIcon, LayersIcon, MailIcon, UserIcon};

use crate::components::core::animated_beam::{
    AnimatedBeam, BeamNode, BeamNodeMaterial, BeamNodeSize,
};

#[component]
pub fn AnimatedBeamHub() -> impl IntoView {
    let container = NodeRef::<Div>::new();
    let mail = NodeRef::<Div>::new();
    let calendar = NodeRef::<Div>::new();
    let database = NodeRef::<Div>::new();
    let hub = NodeRef::<Div>::new();
    let person = NodeRef::<Div>::new();

    view! {
        <div
            node_ref=container
            role="img"
            aria-label="Mail, calendar and database sources flow into one workspace, which feeds one person"
            class="relative flex w-full max-w-md items-center justify-between px-2 py-6"
        >
            <div class="flex flex-col gap-8">
                <BeamNode node_ref=mail>
                    <MailIcon />
                </BeamNode>
                <BeamNode node_ref=calendar>
                    <CalendarIcon />
                </BeamNode>
                <BeamNode node_ref=database>
                    <DatabaseIcon />
                </BeamNode>
            </div>
            <BeamNode node_ref=hub material=BeamNodeMaterial::Gem size=BeamNodeSize::Lg>
                <LayersIcon />
            </BeamNode>
            <BeamNode node_ref=person>
                <UserIcon />
            </BeamNode>
            <AnimatedBeam container_ref=container from_ref=mail to_ref=hub curvature=-30.0 />
            <AnimatedBeam container_ref=container from_ref=calendar to_ref=hub delay=0.4 />
            <AnimatedBeam
                container_ref=container
                from_ref=database
                to_ref=hub
                curvature=30.0
                delay=0.8
            />
            <AnimatedBeam container_ref=container from_ref=hub to_ref=person delay=1.6 />
        </div>
    }
}
