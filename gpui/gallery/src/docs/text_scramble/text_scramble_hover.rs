use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::core::text_scramble::{TextScramble, TextScrambleAs};
use crate::components::ui::button::{Button, ButtonVariant};

const LINKS: [&str; 4] = ["Docs", "Components", "Templates", "Change log"];

pub struct TextScrambleHover {
    key: Key,
}

component!(TextScrambleHover);
ndekoui_gpui::default_new!(TextScrambleHover);

#[allow(dead_code)]
impl TextScrambleHover {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextScrambleHover {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_wrap().items_center().gap_1())
            .role(Role::Navigation)
            .aria_label("Site")
            .children(LINKS.into_iter().map(|label| {
                Button::new()
                    .key(label)
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .href("#")
                    .child(
                        TextScramble::new()
                            .text(label)
                            .r#as(TextScrambleAs::Span)
                            .trigger(false)
                            .replay_on_hover(true)
                            .stable_width(true)
                            .duration(0.4)
                            .speed(0.03),
                    )
            }))
    }
}
