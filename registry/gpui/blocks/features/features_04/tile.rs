use ndekoui_gpui::prelude::*;

use super::data::TileCopy;

impl PartialEq for TileCopy {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

pub struct Tile {
    key: Key,
    copy: &'static TileCopy,
    stage_look_name: Option<Look>,
    children: Vec<AnyElement>,
}

component!(Tile);

#[allow(dead_code)]
impl Tile {
    #[track_caller]
    pub fn new(copy: &'static TileCopy) -> Self {
        Self {
            key: Key::here(),
            copy,
            stage_look_name: None,
            children: Vec::new(),
        }
    }

    pub fn stage_look_name(mut self, stage_look_name: Look) -> Self {
        self.stage_look_name = Some(stage_look_name);
        self
    }
}

impl ParentElement for Tile {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Tile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            copy,
            stage_look_name,
            children,
            ..
        } = self;

        let look = cn([
            Look::new()
                .bg(theme().foreground.opacity(0.04))
                .relative()
                .flex()
                .min_h(rems(13.0))
                .flex_1()
                .flex_col()
                .justify_center()
                .rounded(theme().radius_2xl + px(-8.0))
                .p_4(),
            stage_look_name.unwrap_or_default(),
        ]);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .min_w_0()
                    .flex_1()
                    .flex_col()
                    .gap_4()
                    .rounded(theme().radius_2xl)
                    .p_2()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .child(div().look(look).children(children))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1().px_2().pb_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(copy.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(copy.text),
                    ),
            )
    }
}
