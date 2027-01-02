use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::letter_tile::LetterTile;

#[derive(Clone, Copy)]
struct Choice {
    letter: &'static str,
    text: &'static str,
}

const CHOICES: [Choice; 3] = [
    Choice {
        letter: "A",
        text: "Ship on Friday",
    },
    Choice {
        letter: "B",
        text: "Ship after the review",
    },
    Choice {
        letter: "C",
        text: "Hold the release",
    },
];

pub struct LetterTileDemo {
    key: Key,
}

component!(LetterTileDemo);
ndekoui_gpui::default_new!(LetterTileDemo);

#[allow(dead_code)]
impl LetterTileDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LetterTileDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_2().text_size(px(13.0)))
            .role(Role::List)
            .children(CHOICES.into_iter().map(|choice| {
                div()
                    .id(choice.letter)
                    .look(Look::new().flex().items_center().gap_2())
                    .child(LetterTile::new().initial(choice.letter))
                    .child(choice.text)
            }))
    }
}
