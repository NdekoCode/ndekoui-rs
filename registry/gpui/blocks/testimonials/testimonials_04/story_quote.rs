use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{QuotePart, Story};

impl PartialEq for Story {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

fn part_view_of(part: &'static QuotePart) -> AnyElement {
    match part {
        QuotePart::Brand { brand, text } => html::inline()
            .look(Look::new().whitespace_nowrap())
            .child(
                BrandTile::new()
                    .look(Look::new().mr_1p5())
                    .brand(*brand)
                    .size(BrandTileSize::Md),
            )
            .child(*text)
            .into_any_element(),
        QuotePart::Text(text) => text.into_any_element(),
    }
}

pub struct StoryQuote {
    key: Key,
    story: &'static Story,
}

component!(StoryQuote);

#[allow(dead_code)]
impl StoryQuote {
    #[track_caller]
    pub fn new(story: &'static Story) -> Self {
        Self {
            key: Key::here(),
            story,
        }
    }
}

impl RenderOnce for StoryQuote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { story, .. } = self;

        let person = &story.person;
        div()
            .look(Look::new().flex().flex_col().gap_6())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_xl()
                            .line_height(relative(1.375))
                            .font_weight(FontWeight::MEDIUM)
                            .at_container(px(896.0), |look| {
                                look.text_size(rems(1.75)).line_height(relative(1.3))
                            }),
                    )
                    .child(
                        html::inline().children(story.parts.iter().map(|part| part_view_of(part))),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(person.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(format!("{}, {}", person.role, person.company)),
                    ),
            )
    }
}
