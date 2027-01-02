use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_source::{Source, SourceContent, SourceTrigger};

use super::data::SOURCES;

pub struct ReplySources {
    key: Key,
}

component!(ReplySources);
ndekoui_gpui::default_new!(ReplySources);

#[allow(dead_code)]
impl ReplySources {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ReplySources {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_y_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Sources"),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_1p5())
                    .role(Role::List)
                    .children(SOURCES.iter().map(|source| {
                        div().id(source.href).child(
                            Source::new()
                                .href(source.href)
                                .child(SourceTrigger::new().label(source.title).show_mark(true))
                                .child(
                                    SourceContent::new()
                                        .title(source.title)
                                        .description(source.description),
                                ),
                        )
                    })),
            )
    }
}
