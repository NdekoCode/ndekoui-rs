use gpui::FontWeight;
use ndekoui_gpui::control;
use ndekoui_gpui::prelude::*;

fn chip(color: Hsla) -> Look {
    Look::new()
        .chip_3d(color)
        .var("chip", color)
        .flex()
        .h_5()
        .w_fit()
        .flex_shrink_0()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .svg_default(|look| look.size_3())
}

control! {
    Chip as "chip" {
        options { color: Hsla }
    }
}

impl RenderOnce for Chip {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or(theme().primary);
        let look = cn([chip(color), self.look]);
        self.attributes.draw(look).children(self.children)
    }
}
