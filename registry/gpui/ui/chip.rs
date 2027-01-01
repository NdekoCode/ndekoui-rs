use gpui::prelude::*;
use gpui::{
    App, BoxShadow, FontWeight, Hsla, IntoElement, RenderOnce, SharedString, Window, black, div,
    linear_color_stop, linear_gradient, point, px, white,
};

use ndekoui_gpui::theme::{Theme, drop};

const DOWNWARDS: f32 = 180.0;

fn inner_line(color: Hsla) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(1.0),
        inset: true,
    }
}

#[derive(IntoElement)]
pub struct Chip {
    text: SharedString,
    color: Option<Hsla>,
}

impl Chip {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            color: None,
        }
    }

    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
}

impl RenderOnce for Chip {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let color = self.color.unwrap_or(theme.primary);
        let (top, bottom, text) = if theme.is_dark {
            let text = color.blend(white().opacity(0.38));
            (color.opacity(0.16), color.opacity(0.24), text)
        } else {
            let top = white().blend(color.opacity(0.07));
            let bottom = white().blend(color.opacity(0.17));
            let text = color.blend(black().opacity(0.28));
            (top, bottom, text)
        };
        let shadows = if theme.is_dark {
            vec![inner_line(color.opacity(0.36))]
        } else {
            vec![
                inner_line(color.opacity(0.3)),
                drop(color.opacity(0.16), px(1.0), px(1.5)),
            ]
        };
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .h(px(20.0))
            .px(px(6.0))
            .rounded(px(8.0))
            .bg(linear_gradient(
                DOWNWARDS,
                linear_color_stop(top, 0.0),
                linear_color_stop(bottom, 1.0),
            ))
            .shadow(shadows)
            .text_color(text)
            .text_size(px(12.0))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .child(self.text)
    }
}
