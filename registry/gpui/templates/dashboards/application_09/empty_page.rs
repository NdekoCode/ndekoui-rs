use ndekoui_gpui::prelude::*;

use super::data::{EmptyPage as EmptyPageCopy, NavItem};

pub struct EmptyPage {
    key: Key,
    item: &'static NavItem,
    page: EmptyPageCopy,
}

component!(EmptyPage);

#[allow(dead_code)]
impl EmptyPage {
    #[track_caller]
    pub fn new(item: &'static NavItem, page: EmptyPageCopy) -> Self {
        Self {
            key: Key::here(),
            item,
            page,
        }
    }
}

impl RenderOnce for EmptyPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { item, page, .. } = self;

        let glyph = (item.icon)
            .draw()
            .look(Look::new().size_5())
            .into_any_element();
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .px_4()
                    .py_24()
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_10()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .child(glyph),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM)
                                    .balance(),
                            )
                            .child(page.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .max_w_80()
                                    .text_size(px(13.0))
                                    .balance(),
                            )
                            .child(page.line),
                    ),
            )
    }
}
