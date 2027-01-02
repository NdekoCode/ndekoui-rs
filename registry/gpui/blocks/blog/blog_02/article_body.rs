use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::focus_ring;
use crate::components::ui::avatar::Avatar;

use super::data::{ArticleBlock, SECTIONS, Section};
use super::heading_id_of;

fn heading_look() -> Look {
    Look::new()
        .rounded(theme().radius_sm)
        .text_xl()
        .line_height(rems(1.75))
        .font_weight(FontWeight::SEMIBOLD)
        .balance()
}

fn block_of(block: &'static ArticleBlock) -> AnyElement {
    match block {
        ArticleBlock::Quote { text, person, role } => div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_5(),
            )
            .child(
                div()
                    .look(Look::new().text_lg().line_height(rems(2.0)))
                    .child(*text),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_2p5()
                            .text_size(px(13.0)),
                    )
                    .child(
                        Avatar::new()
                            .look(Look::new().size_6())
                            .seed((*person).to_string()),
                    )
                    .child(
                        html::sentence()
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(*person),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(format!(", {role}")),
                            ),
                    ),
            )
            .into_any_element(),
        ArticleBlock::List { items } => div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .text_base()
                    .line_height(rems(1.75)),
            )
            .role(Role::List)
            .children(items.iter().map(|item| {
                div()
                    .id(*item)
                    .look(Look::new().flex().items_baseline().gap_3())
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.3))
                                .size_1p5()
                                .flex_shrink_0()
                                .using(|look, vars| look.translate_y(vars.em(-0.15)))
                                .rounded_full(),
                        ),
                    )
                    .child(*item)
            }))
            .into_any_element(),
        ArticleBlock::Code { code, caption } => div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                html::inline()
                    .look(cn([
                        Look::new().font_family(MONO),
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .relative()
                            .overflow_x_scroll()
                            .rounded(theme().radius_xl)
                            .px_4()
                            .py_3()
                            .font_family(MONO)
                            .text_size(px(13.0))
                            .line_height(relative(1.625)),
                    ]))
                    .child(
                        div()
                            .look(Look::new().font_family(MONO).whitespace_nowrap())
                            .child(*code),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(*caption),
            )
            .into_any_element(),
        ArticleBlock::Paragraph { text } => div()
            .look(Look::new().text_base().line_height(rems(1.75)))
            .child(*text)
            .into_any_element(),
    }
}

fn section_of(part: &'static Section, base_id: &str) -> AnyElement {
    let heading_id = heading_id_of(base_id, part.id);
    let own_heading_look = cn([heading_look(), focus_ring()]);
    div()
        .id(part.id)
        .look(Look::new().flex().flex_col().gap_5())
        .child(
            html::tag()
                .look(own_heading_look)
                .id(heading_id)
                .tabindex(-1)
                .child(part.title),
        )
        .children(part.blocks.iter().map(|block| block_of(block)))
        .into_any_element()
}

pub struct ArticleBody {
    key: Key,
    base_id: String,
}

component!(ArticleBody);
ndekoui_gpui::default_new!(ArticleBody);

#[allow(dead_code)]
impl ArticleBody {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            base_id: String::new(),
        }
    }

    pub fn base_id(mut self, base_id: impl Into<String>) -> Self {
        self.base_id = base_id.into();
        self
    }
}

impl RenderOnce for ArticleBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { base_id, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_10())
            .children(SECTIONS.iter().map(|part| section_of(part, &base_id)))
    }
}
