use gpui::Role;
use ndekoui_gpui::icons::{
    CalendarIcon, CloudIcon, CodeIcon, DatabaseIcon, FileTextIcon, Icon, LayersIcon, MailIcon,
    MessageCircleIcon, ServerIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::orbiting_circles::OrbitingCircles;

const INNER: [Icon; 3] = [MailIcon, CalendarIcon, DatabaseIcon];

const OUTER: [Icon; 5] = [
    CloudIcon,
    CodeIcon,
    FileTextIcon,
    MessageCircleIcon,
    ServerIcon,
];

fn tile_of(icon: Icon) -> AnyElement {
    let icon = icon.draw().look(Look::new().size_4()).into_any_element();

    div()
        .look(
            Look::new()
                .bg(theme().muted)
                .text_color(theme().muted_foreground)
                .flex()
                .size_full()
                .items_center()
                .justify_center()
                .rounded(theme().radius_lg),
        )
        .child(icon)
        .into_any_element()
}

pub struct OrbitingCirclesIntegrations {
    key: Key,
}

component!(OrbitingCirclesIntegrations);
ndekoui_gpui::default_new!(OrbitingCirclesIntegrations);

#[allow(dead_code)]
impl OrbitingCirclesIntegrations {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for OrbitingCirclesIntegrations {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let inner = INNER.map(tile_of).into_iter().collect::<Vec<_>>();
        let outer = OUTER.map(tile_of).into_iter().collect::<Vec<_>>();

        div()
            .look(
                Look::new()
                    .relative()
                    .h(px(380.0))
                    .w_full()
                    .max_w(rems(28.0))
                    .overflow_hidden(),
            )
            .role(Role::Image)
            .aria_label("Eight sources orbiting one workspace")
            .child(
                div()
                    .look(
                        Look::new()
                            .gem_plate(theme().primary)
                            .absolute()
                            .top_1_2()
                            .left_1_2()
                            .flex()
                            .size(rems(3.5))
                            .translate(relative(-0.5), relative(-0.5))
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_2xl),
                    )
                    .child(LayersIcon::new().look(Look::new().size_6())),
            )
            .child(
                OrbitingCircles::new()
                    .items(inner)
                    .radius(78.0)
                    .duration(22.0)
                    .icon_size(36.0),
            )
            .child(
                OrbitingCircles::new()
                    .items(outer)
                    .radius(150.0)
                    .duration(36.0)
                    .icon_size(36.0)
                    .reverse(true)
                    .start_angle(-60.0),
            )
    }
}
