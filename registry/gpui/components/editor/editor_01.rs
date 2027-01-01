use gpui::{ClickEvent, Empty, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{BoldIcon, CodeIcon, Heading1Icon, Heading2Icon, ItalicIcon, QuoteIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::toggle::{Toggle, ToggleSize};

use super::parts::block_editor::{BlockEditor, BlockRows, use_block_editor};
use super::parts::blocks::{BOLD, Block, BlockKind, CODE, ITALIC, word_count_of};
use super::parts::surface::{card_look, layer_look};

fn tool_look() -> Look {
    Look::new()
        .size_7()
        .min_w_7()
        .px_0()
        .svg_look(|look| look.size_4())
}

const MARKS: [(&str, &str); 3] = [(BOLD, "Bold"), (ITALIC, "Italic"), (CODE, "Code")];

const KINDS: [BlockKind; 3] = [BlockKind::Heading, BlockKind::Subheading, BlockKind::Quote];

fn first_blocks() -> Vec<Block> {
    vec![
        Block::new(1, BlockKind::Heading, "A letter to new volunteers"),
        Block::new(
            2,
            BlockKind::Text,
            "Thank you for giving us your **Saturday mornings**. The first hour is slow on purpose: we walk the rows, we name the plants, and nobody carries anything heavy.",
        ),
        Block::new(
            3,
            BlockKind::Text,
            "Select a few words in this paragraph and the toolbar opens above it. Press `Ctrl B` or `Ctrl I` if you would rather keep your hands on the keyboard.",
        ),
        Block::new(
            4,
            BlockKind::Quote,
            "Bring gloves. We have _two_ spare pairs, and they are always the first to go.",
        ),
    ]
}

fn mark_icon_of(marker: &str) -> AnyElement {
    match marker {
        BOLD => BoldIcon::new().into_any_element(),
        ITALIC => ItalicIcon::new().into_any_element(),
        _ => CodeIcon::new().into_any_element(),
    }
}

fn kind_icon_of(kind: BlockKind) -> AnyElement {
    match kind {
        BlockKind::Heading => Heading1Icon::new().into_any_element(),
        BlockKind::Subheading => Heading2Icon::new().into_any_element(),
        _ => QuoteIcon::new().into_any_element(),
    }
}

struct FloatingToolbar {
    key: Key,
    editor: BlockEditor,
}

component!(FloatingToolbar);

impl FloatingToolbar {
    #[track_caller]
    pub fn new(editor: BlockEditor) -> Self {
        Self {
            key: Key::here(),
            editor,
        }
    }
}

impl RenderOnce for FloatingToolbar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { editor, .. } = self;

        let (start, end) = (editor.selection)();
        let kind = editor.active_block().map(|block| block.kind);
        if start == end {
            return Empty.into_any_element();
        }
        div()
            .look(cn([
                layer_look(),
                Look::new()
                    .bottom_full()
                    .left_0()
                    .mb_1p5()
                    .flex()
                    .origin(0.0, 1.0)
                    .items_center()
                    .gap_0p5(),
            ]))
            .role(Role::Toolbar)
            .aria_label("Format the selection")
            .children(MARKS.into_iter().map(|(marker, label)| {
                Toggle::new()
                    .key(label)
                    .look(tool_look())
                    .size(ToggleSize::Sm)
                    .aria_label(label)
                    .pressed(editor.is_marked(marker))
                    .on_mouse_down(move |_: ClickEvent| prevent_default())
                    .on_pressed_change({
                        let editor = editor.clone();
                        let marker = marker;
                        move |_| editor.mark(marker)
                    })
                    .child(mark_icon_of(marker))
            }))
            .child(
                div().look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.1))
                        .mx_1()
                        .h_4()
                        .w_px(),
                ),
            )
            .children(KINDS.into_iter().map(|choice| {
                Toggle::new()
                    .key(choice.label())
                    .look(tool_look())
                    .size(ToggleSize::Sm)
                    .aria_label(choice.label())
                    .pressed(kind == Some(choice))
                    .on_mouse_down(move |_: ClickEvent| prevent_default())
                    .on_pressed_change({
                        let choice = choice.clone();
                        let editor = editor.clone();
                        move |_| editor.pick_kind(choice)
                    })
                    .child(kind_icon_of(choice))
            }))
            .into_any_element()
    }
}

pub struct Editor01 {
    key: Key,
}

component!(Editor01);
ndekoui_gpui::default_new!(Editor01);

#[allow(dead_code)]
impl Editor01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Editor01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let editor = use_block_editor(window, cx, first_blocks);
        let words = word_count_of(&editor.blocks.read());
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(36.0))
                    .flex_col()
                    .gap_6()
                    .px_6()
                    .pt_8()
                    .pb_4(),
            ]))
            .role(Role::Region)
            .aria_label("Letter")
            .child(
                BlockRows::new(editor)
                    .label("Letter text")
                    .layer(move || FloatingToolbar::new(editor).into_any_element()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(count_of(words, "word", None)),
            )
    }
}
