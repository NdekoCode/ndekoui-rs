use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::CalendarIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::hover_cards::{HoverEffect, HoverEffectCard, HoverEffectCardImage};

#[derive(Clone)]
struct Project {
    title: &'static str,
    description: &'static str,
    open_tasks: u32,
    due: &'static str,
    image_src: &'static str,
    image_alt: &'static str,
}

const PROJECTS: [Project; 2] = [
    Project {
        title: "Harbour app redesign",
        description: "Design team",
        open_tasks: 14,
        due: "Due 18 Nov",
        image_src: "/images/scenes/scene-01.svg",
        image_alt: "Hills beside a wide bay",
    },
    Project {
        title: "Billing migration",
        description: "Platform team",
        open_tasks: 1,
        due: "Due 2 Dec",
        image_src: "/images/scenes/scene-07.svg",
        image_alt: "A full moon over a dark ridge",
    },
];

fn open_tasks_label(count: u32) -> String {
    if count == 1 {
        return "1 open task".to_string();
    }
    format!("{count} open tasks")
}

pub struct HoverCardsRise {
    key: Key,
}

component!(HoverCardsRise);
ndekoui_gpui::default_new!(HoverCardsRise);

#[allow(dead_code)]
impl HoverCardsRise {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for HoverCardsRise {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .grid()
                    .w_full()
                    .max_w(rems(36.0))
                    .gap_4()
                    .sm(|look| look.grid_cols(2)),
            )
            .children(PROJECTS.into_iter().map(|project| {
                HoverEffectCard::new()
                    .key(project.title)
                    .effect(HoverEffect::Rise)
                    .href("#")
                    .title(project.title)
                    .description(project.description)
                    .image(HoverEffectCardImage {
                        src: project.image_src.to_string(),
                        alt: project.image_alt.to_string(),
                    })
                    .meta(
                        Roots::new()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM)
                                            .tabular(),
                                    )
                                    .child(open_tasks_label(project.open_tasks)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .ml_auto()
                                            .flex()
                                            .items_center()
                                            .gap_1(),
                                    )
                                    .child(CalendarIcon::new().look(Look::new().size_3p5()))
                                    .child(project.due),
                            )
                            .into_any_element(),
                    )
            }))
    }
}
