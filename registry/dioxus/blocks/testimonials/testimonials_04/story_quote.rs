use dioxus::prelude::*;

use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{QuotePart, Story};

/// Stories are static: two are the same when they are the same one.
impl PartialEq for Story {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

fn part_view_of(part: &'static QuotePart) -> Element {
    match part {
        QuotePart::Brand { brand, text } => rsx! {
            span { class: "whitespace-nowrap",
                BrandTile {
                    brand: *brand,
                    size: BrandTileSize::Md,
                    class: "me-1.5 align-[-0.15em]",
                }
                "{text}"
            }
        },
        QuotePart::Text(text) => rsx! { "{text}" },
    }
}

/// A customer's story in their words, with who they are below it.
#[component]
pub fn StoryQuote(story: &'static Story) -> Element {
    let person = &story.person;
    rsx! {
        figure { class: "flex flex-col gap-6",
            blockquote { class: "text-xl leading-snug font-medium text-pretty @4xl:text-[1.75rem] @4xl:leading-[1.3]",
                p {
                    for part in story.parts.iter() {
                        {part_view_of(part)}
                    }
                }
            }
            figcaption { class: "flex flex-col gap-0.5",
                span { class: "text-sm font-medium", "{person.name}" }
                span { class: "text-muted-foreground text-[13px]", "{person.role}, {person.company}" }
            }
        }
    }
}
