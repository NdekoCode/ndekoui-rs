use ndekoui_gpui::icons::{FileTextIcon, PencilIcon, SearchIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_chain_of_thought::{
    ChainOfThought, ChainOfThoughtContent, ChainOfThoughtItem, ChainOfThoughtStep,
    ChainOfThoughtTrigger,
};

pub struct ChainOfThoughtDemo {
    key: Key,
}

component!(ChainOfThoughtDemo);
ndekoui_gpui::default_new!(ChainOfThoughtDemo);

#[allow(dead_code)]
impl ChainOfThoughtDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ChainOfThoughtDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ChainOfThought::new()
            .look(Look::new().w_full().max_w_80())
            .child(
                ChainOfThoughtStep::new()
                    .default_open(true)
                    .child(
                        ChainOfThoughtTrigger::new()
                            .left_icon(SearchIcon::new().into_any_element())
                            .child("Searched the changelog"),
                    )
                    .child(
                        ChainOfThoughtContent::new()
                            .child(
                                ChainOfThoughtItem::new()
                                    .child("Found the 2.4 entry, from March 18"),
                            )
                            .child(
                                ChainOfThoughtItem::new()
                                    .child("Three changes touch the public API"),
                            ),
                    ),
            )
            .child(
                ChainOfThoughtStep::new()
                    .child(
                        ChainOfThoughtTrigger::new()
                            .left_icon(FileTextIcon::new().into_any_element())
                            .child("Read the API reference"),
                    )
                    .child(
                        ChainOfThoughtContent::new().child(
                            ChainOfThoughtItem::new()
                                .child("Pagination still documents the page parameter"),
                        ),
                    ),
            )
            .child(
                ChainOfThoughtStep::new()
                    .child(
                        ChainOfThoughtTrigger::new()
                            .left_icon(PencilIcon::new().into_any_element())
                            .child("Drafted the edits"),
                    )
                    .child(ChainOfThoughtContent::new().child(
                        ChainOfThoughtItem::new().child("Two suggestions are ready to review"),
                    )),
            )
    }
}
