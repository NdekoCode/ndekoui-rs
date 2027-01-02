use gpui::Role;
use ndekoui_gpui::icons::{CalendarIcon, DatabaseIcon, LayersIcon, MailIcon, UserIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::animated_beam::{
    AnimatedBeam, BeamNode, BeamNodeMaterial, BeamNodeSize, use_beam_anchor,
};

pub struct AnimatedBeamHub {
    key: Key,
}

component!(AnimatedBeamHub);
ndekoui_gpui::default_new!(AnimatedBeamHub);

#[allow(dead_code)]
impl AnimatedBeamHub {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AnimatedBeamHub {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let container = use_beam_anchor(window, cx);
        let mail = use_beam_anchor(window, cx);
        let calendar = use_beam_anchor(window, cx);
        let database = use_beam_anchor(window, cx);
        let hub = use_beam_anchor(window, cx);
        let person = use_beam_anchor(window, cx);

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
                    .py_6(),
            )
            .role(Role::Image)
            .aria_label(
                "Mail, calendar and database sources flow into one workspace, which feeds one person",
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_8())
                    .child(BeamNode::new().node_ref(mail).child(MailIcon::new()))
                    .child(BeamNode::new().node_ref(calendar).child(CalendarIcon::new()))
                    .child(BeamNode::new().node_ref(database).child(DatabaseIcon::new())),
            )
            .child(
                BeamNode::new()
                    .node_ref(hub)
                    .material(BeamNodeMaterial::Gem)
                    .size(BeamNodeSize::Lg)
                    .child(LayersIcon::new()),
            )
            .child(BeamNode::new().node_ref(person).child(UserIcon::new()))
            .child(
                AnimatedBeam::new()
                    .container_ref(container)
                    .from_ref(mail)
                    .to_ref(hub)
                    .curvature(-30.0),
            )
            .child(
                AnimatedBeam::new()
                    .container_ref(container)
                    .from_ref(calendar)
                    .to_ref(hub)
                    .delay(0.4),
            )
            .child(
                AnimatedBeam::new()
                    .container_ref(container)
                    .from_ref(database)
                    .to_ref(hub)
                    .curvature(30.0)
                    .delay(0.8),
            )
            .child(
                AnimatedBeam::new()
                    .container_ref(container)
                    .from_ref(hub)
                    .to_ref(person)
                    .delay(1.6),
            )
            .child(container.probe())
    }
}
