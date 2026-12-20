//! The hub of ndekoui's Animated Beam page, as
//! `app/docs/animated-beam/animated-beam-hub.tsx` draws it.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CalendarIcon, DatabaseIcon, LayersIcon, MailIcon, UserIcon};

use crate::components::core::animated_beam::{
    AnimatedBeam, BeamNode, BeamNodeMaterial, BeamNodeSize, use_beam_anchor,
};

#[component]
pub fn AnimatedBeamHub() -> Element {
    let container = use_beam_anchor();
    let mail = use_beam_anchor();
    let calendar = use_beam_anchor();
    let database = use_beam_anchor();
    let hub = use_beam_anchor();
    let person = use_beam_anchor();

    rsx! {
        div {
            "data-ndekoui-beam": container.mark(),
            onmounted: move |event| container.on_mounted(event),
            role: "img",
            "aria-label": "Mail, calendar and database sources flow into one workspace, which feeds one person",
            class: "relative flex w-full max-w-md items-center justify-between px-2 py-6",
            div { class: "flex flex-col gap-8",
                BeamNode { node_ref: mail,
                    MailIcon {}
                }
                BeamNode { node_ref: calendar,
                    CalendarIcon {}
                }
                BeamNode { node_ref: database,
                    DatabaseIcon {}
                }
            }
            BeamNode {
                node_ref: hub,
                material: BeamNodeMaterial::Gem,
                size: BeamNodeSize::Lg,
                LayersIcon {}
            }
            BeamNode { node_ref: person,
                UserIcon {}
            }
            AnimatedBeam { container_ref: container, from_ref: mail, to_ref: hub, curvature: -30.0 }
            AnimatedBeam { container_ref: container, from_ref: calendar, to_ref: hub, delay: 0.4 }
            AnimatedBeam {
                container_ref: container,
                from_ref: database,
                to_ref: hub,
                curvature: 30.0,
                delay: 0.8,
            }
            AnimatedBeam { container_ref: container, from_ref: hub, to_ref: person, delay: 1.6 }
        }
    }
}
