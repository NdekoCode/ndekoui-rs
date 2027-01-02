use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{PencilIcon, RedoIcon, TextQuoteIcon, UndoIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::textarea::Textarea;

use super::format::plain_text_of;
use super::model::{Block, BlockKind, Studio};

fn block_look() -> Look {
    Look::new()
        .group("group")
        .relative()
        .mx_neg_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_1p5()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_within(|look| look.bg(theme().foreground.opacity(0.03)))
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn block_tools_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .absolute()
        .right_2()
        .top_neg_4()
        .z(10)
        .flex()
        .rounded_full()
        .p_0p5()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_focus_within("group", |look| look.opacity(1.0))
        .group_hover("group", |look| look.opacity(1.0))
}

fn text_look_of(kind: BlockKind, is_first: bool) -> Look {
    if is_first {
        return Look::new()
            .text_xl()
            .line_height(rems(1.75))
            .font_weight(FontWeight::SEMIBOLD)
            .balance();
    }
    match kind {
        BlockKind::Heading => Look::new()
            .pt_2()
            .text_base()
            .line_height(rems(1.5))
            .font_weight(FontWeight::SEMIBOLD)
            .balance(),
        BlockKind::Text => Look::new().text_size(px(15.0)).line_height(relative(1.625)),
        BlockKind::Point => Look::new()
            .flex()
            .gap_2p5()
            .text_size(px(15.0))
            .line_height(relative(1.625))
            .before(|look| {
                look.bg(theme().foreground.opacity(0.4))
                    .mt_2p5()
                    .size_1p5()
                    .flex_shrink_0()
                    .rounded_full()
            }),
    }
}

struct BlockEditor {
    key: Key,
    studio: Signal<Studio>,
}

component!(BlockEditor);

impl BlockEditor {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for BlockEditor {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let text = studio.read().edit_text.clone();
        let is_empty = text.trim().is_empty();
        div()
            .look(Look::new().flex().flex_col().gap_2().py_2())
            .child(
                Textarea::new()
                    .value(text)
                    .aria_label("Edit this passage")
                    .rows(4)
                    .on_value_change({
                        let studio = studio.clone();
                        move |text: String| studio.write().edit_text = text
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_2())
                    .child(
                        Button::new()
                            .size(ButtonSize::Sm)
                            .disabled(is_empty)
                            .on_click({
                                let studio = studio.clone();
                                move |_| studio.write().save_editing()
                            })
                            .child("Save version"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| studio.write().stop_editing())
                            .child("Cancel"),
                    ),
            )
    }
}

struct BlockView {
    key: Key,
    block: Block,
    index: usize,
    studio: Signal<Studio>,
}

component!(BlockView);

impl BlockView {
    #[track_caller]
    pub fn new(block: Block, studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            block,
            index: 0,
            studio,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for BlockView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            block,
            index,
            studio,
            ..
        } = self;

        let studio = studio;
        let look = text_look_of(block.kind, index == 0);
        let is_streaming = studio.read().is_streaming();
        div()
            .look(block_look())
            .child(div().look(look).child(block.text.clone()))
            .child(
                div()
                    .look(block_tools_look())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Ask about this passage")
                            .on_click({
                                let index = index.clone();
                                let studio = studio.clone();
                                move |_| studio.write().ask_about(index)
                            })
                            .child(TextQuoteIcon::new()),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Edit this passage")
                            .data(format!("passage={index}"), true)
                            .disabled(is_streaming)
                            .on_click(move |_| studio.write().start_editing(index))
                            .child(PencilIcon::new()),
                    ),
            )
    }
}

pub struct Canvas {
    key: Key,
    studio: Signal<Studio>,
}

roots!(Canvas);

#[allow(dead_code)]
impl Canvas {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderRoots for Canvas {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { studio, .. } = self;

        let studio = studio;
        let blocks = studio.read().canvas_blocks();
        let text = plain_text_of(&blocks);
        let line = studio.read().canvas_line();
        let editing = studio.read().editing;
        let has_older = studio.read().has_older();
        let has_newer = studio.read().has_newer();
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_12()
                            .flex_shrink_0()
                            .items_center()
                            .gap_1()
                            .px_4(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Canvas"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(line),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Older version")
                            .disabled(!has_older)
                            .on_click({
                                let studio = studio.clone();
                                move |_| studio.write().show_older()
                            })
                            .child(UndoIcon::new()),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Newer version")
                            .disabled(!has_newer)
                            .on_click({
                                let studio = studio.clone();
                                move |_| studio.write().show_newer()
                            })
                            .child(RedoIcon::new()),
                    )
                    .child(CopyButton::new().text(text).label("Copy the page"))
                    .child(
                        Button::new()
                            .look(Look::new().at_container(px(1152.0), |look| look.hidden()))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Close the canvas")
                            .on_click({
                                let studio = studio.clone();
                                move |_| studio.write().is_canvas_open = false
                            })
                            .child(XIcon::new()),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_h_0()
                            .flex_1()
                            .overflow_y_scroll()
                            .px_7()
                            .pt_5()
                            .pb_12(),
                    )
                    .role(Role::Article)
                    .aria_label("Page")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(36.0))
                                    .flex_col()
                                    .gap_1p5(),
                            )
                            .children(blocks.into_iter().enumerate().map(|(index, block)| {
                                if editing == Some(index) {
                                    return BlockEditor::new(studio)
                                        .key(format!("edit-{index}"))
                                        .into_any_element();
                                }
                                BlockView::new(block, studio)
                                    .key(index)
                                    .index(index)
                                    .into_any_element()
                            })),
                    ),
            )
    }
}
