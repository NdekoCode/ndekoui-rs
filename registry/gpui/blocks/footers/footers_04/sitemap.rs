use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};

use super::data::CATEGORIES;

fn link_look() -> Look {
    Look::new()
        .text_color(theme().foreground.opacity(0.8))
        .rounded(theme().radius_sm)
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

/// The line of a link is as high as a line of the page, as on the web.
fn link_line_look() -> Look {
    Look::new().flex().min_h_6().items_center()
}

pub struct Sitemap {
    key: Key,
}

component!(Sitemap);
ndekoui_gpui::default_new!(Sitemap);

#[allow(dead_code)]
impl Sitemap {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sitemap {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new())
            .role(Role::Navigation)
            .aria_label("Footer")
            .child(
                Accordion::new()
                    .look(Look::new().sm(|look| look.hidden()))
                    .children(CATEGORIES.iter().map(|category| {
                        AccordionItem::new()
                            .key(category.title)
                            .value(category.title)
                            .child(AccordionTrigger::new().child(category.title))
                            .child(
                                AccordionContent::new().child(
                                    div()
                                        .look(Look::new().flex().flex_col().gap_2p5().pb_1())
                                        .role(Role::List)
                                        .children(category.links.iter().map(|link| {
                                            div().id(link.label).child(
                                                html::anchor()
                                                    .look(link_look())
                                                    .href(link.href)
                                                    .child(link.label),
                                            )
                                        })),
                                ),
                            )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hidden()
                            .gap_x_6()
                            .gap_y_10()
                            .sm(|look| look.grid().grid_cols(3))
                            .lg(|look| look.grid_cols(5)),
                    )
                    .children(CATEGORIES.iter().map(|category| {
                        div()
                            .id(category.title)
                            .look(Look::new().flex().flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(category.title),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_2())
                                    .role(Role::List)
                                    .children(category.links.iter().map(|link| {
                                        div().id(link.label).look(link_line_look()).child(
                                            html::anchor()
                                                .look(link_look())
                                                .href(link.href)
                                                .child(link.label),
                                        )
                                    })),
                            )
                    })),
            )
    }
}
