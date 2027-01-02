use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::company_mark::CompanyMark;

use super::data::STORIES;

fn layer_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .transition(Moves::OPACITY, 500, Curve::OutStrong)
}

fn badge_look() -> Look {
    Look::new()
        .bg(theme().card.opacity(0.9))
        .ring(theme().hairline, theme().border)
        .absolute()
        .left_3()
        .bottom_3()
        .flex()
        .max_w_calc(1.0, px(-24.0))
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .py_1p5()
        .pl_1p5()
        .pr_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.06)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().popover.opacity(0.9)))
}

fn layer_tone_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.0)
}

fn layer_look_of(is_active: bool) -> Look {
    let tone = layer_tone_of(is_active);
    cn([layer_look(), tone])
}

pub struct PortraitStack {
    key: Key,
    active_id: &'static str,
}

component!(PortraitStack);
ndekoui_gpui::default_new!(PortraitStack);

#[allow(dead_code)]
impl PortraitStack {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            active_id: "",
        }
    }

    pub fn active_id(mut self, active_id: &'static str) -> Self {
        self.active_id = active_id;
        self
    }
}

impl RenderOnce for PortraitStack {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { active_id, .. } = self;

        div()
            .look(
                Look::new()
                    .relative()
                    .aspect_ratio(3.0 / 2.0)
                    .w_full()
                    .at_container(px(768.0), |look| look.aspect_ratio(4.0 / 5.0)),
            )
            .data("aria-hidden", true)
            .children(STORIES.iter().map(|story| {
                div()
                    .id(story.id)
                    .look(layer_look_of(story.id == active_id))
                    .child(
                        Avatar::new()
                            .look(Look::new().size_full().rounded(theme().radius_2xl))
                            .seed(story.person.name),
                    )
                    .child(
                        div()
                            .look(badge_look())
                            .child(CompanyMark::new().seed(story.person.company))
                            .child(
                                div()
                                    .look(Look::new().truncate())
                                    .child(story.person.company),
                            ),
                    )
            }))
    }
}
