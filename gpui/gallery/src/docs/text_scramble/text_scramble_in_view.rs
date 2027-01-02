use ndekoui_gpui::prelude::*;

use crate::components::core::text_scramble::TextScramble;

pub struct TextScrambleInView {
    key: Key,
}

component!(TextScrambleInView);
ndekoui_gpui::default_new!(TextScrambleInView);

#[allow(dead_code)]
impl TextScrambleInView {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextScrambleInView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w_full()
                    .max_w_80()
                    .flex_col()
                    .gap_1()
                    .rounded(theme().radius_xl)
                    .px_4()
                    .py_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                TextScramble::new()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .font_family(MONO)
                            .text_sm()
                            .line_height(rems(1.25)),
                    )
                    .text("Release 4.2 is live")
                    .start_on_view(true)
                    .stable_width(true)
                    .character_set("0123456789ABCDEF"),
            )
            .child(
                TextScramble::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .font_family(MONO)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .text("128 checks passed in 42 s")
                    .start_on_view(true)
                    .stable_width(true)
                    .delay(0.4)
                    .character_set("0123456789ABCDEF"),
            )
    }
}
