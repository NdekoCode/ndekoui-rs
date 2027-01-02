use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    BoldIcon, CodeIcon, Heading1Icon, Heading2Icon, ItalicIcon, ListChecksIcon, ListIcon,
    ListOrderedIcon, QuoteIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::toggle::{Toggle, ToggleSize};

use super::parts::block_editor::{BlockEditor, BlockRows, use_block_editor};
use super::parts::blocks::{BOLD, Block, BlockKind, CODE, ITALIC, word_count_of};
use super::parts::library::card_look;

fn title_look() -> Look {
    Look::new()
        .w_full()
        .bg(transparent_black())
        .text_xl()
        .line_height(rems(1.75))
        .font_weight(FontWeight::SEMIBOLD)
        .placeholder(|look| look.text_color(theme().muted_foreground))
}

fn toolbar_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_0p5()
        .rounded_t(theme().radius_xl)
        .p_1p5()
}

fn tool_look() -> Look {
    Look::new()
        .size_7()
        .min_w_7()
        .px_0()
        .svg_look(|look| look.size_4())
}

fn divider_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.1))
        .mx_1()
        .h_4()
        .w_px()
}

#[derive(Clone)]
struct MarkTool {
    marker: &'static str,
    label: &'static str,
}

static MARK_TOOLS: [MarkTool; 3] = [
    MarkTool {
        marker: BOLD,
        label: "Bold",
    },
    MarkTool {
        marker: ITALIC,
        label: "Italic",
    },
    MarkTool {
        marker: CODE,
        label: "Code",
    },
];

const KINDS: [BlockKind; 6] = [
    BlockKind::Heading,
    BlockKind::Subheading,
    BlockKind::Bullet,
    BlockKind::Number,
    BlockKind::Check,
    BlockKind::Quote,
];

fn first_blocks() -> Vec<Block> {
    vec![
        Block::new(
            1,
            BlockKind::Text,
            "Agreed on **two sites** and _one_ shared shed. Ilan keeps the keys.",
        ),
        Block::new(2, BlockKind::Heading, "Before the first planting"),
        Block::new(3, BlockKind::Check, "Test the soil on both plots").done(),
        Block::new(4, BlockKind::Check, "Borrow the tiller from the school"),
        Block::new(5, BlockKind::Check, "Print the watering rota"),
        Block::new(6, BlockKind::Heading, "Order of work"),
        Block::new(7, BlockKind::Number, "Mark the beds with string"),
        Block::new(8, BlockKind::Number, "Lay the compost, about `4 cm`"),
        Block::new(
            9,
            BlockKind::Quote,
            "If it rains on Saturday, we meet on Sunday at ten.",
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
        BlockKind::Bullet => ListIcon::new().into_any_element(),
        BlockKind::Number => ListOrderedIcon::new().into_any_element(),
        BlockKind::Check => ListChecksIcon::new().into_any_element(),
        _ => QuoteIcon::new().into_any_element(),
    }
}

struct Toolbar {
    key: Key,
    editor: BlockEditor,
}

component!(Toolbar);

impl Toolbar {
    #[track_caller]
    pub fn new(editor: BlockEditor) -> Self {
        Self {
            key: Key::here(),
            editor,
        }
    }
}

impl RenderOnce for Toolbar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { editor, .. } = self;

        let active = editor.active_block();
        let is_idle = active.is_none();
        let active_kind = active.map(|block| block.kind);
        div()
            .look(toolbar_look())
            .role(Role::Toolbar)
            .aria_label("Formatting")
            .children(MARK_TOOLS.iter().map(|tool| {
                Toggle::new()
                    .key(tool.label)
                    .look(tool_look())
                    .size(ToggleSize::Sm)
                    .aria_label(tool.label)
                    .disabled(is_idle)
                    .pressed(editor.is_marked(tool.marker))
                    .on_mouse_down(move |_: ClickEvent| prevent_default())
                    .on_pressed_change({
                        let editor = editor.clone();
                        let tool = tool.clone();
                        move |_| editor.mark(tool.marker)
                    })
                    .child(mark_icon_of(tool.marker))
            }))
            .child(div().look(divider_look()))
            .children(KINDS.into_iter().map(|kind| {
                Toggle::new()
                    .key(kind.label())
                    .look(tool_look())
                    .size(ToggleSize::Sm)
                    .aria_label(kind.label())
                    .disabled(is_idle)
                    .pressed(active_kind == Some(kind))
                    .on_mouse_down(move |_: ClickEvent| prevent_default())
                    .on_pressed_change({
                        let editor = editor.clone();
                        let kind = kind.clone();
                        move |_| editor.pick_kind(kind)
                    })
                    .child(kind_icon_of(kind))
            }))
    }
}

pub struct Notes03 {
    key: Key,
}

component!(Notes03);
ndekoui_gpui::default_new!(Notes03);

#[allow(dead_code)]
impl Notes03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notes03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let title = use_signal(window, cx, || "Community garden, first meeting".to_string());
        let editor = use_block_editor(window, cx, first_blocks);
        let words = word_count_of(&editor.blocks.read());
        div()
            .look(cn([card_look(), Look::new().w_full().max_w(rems(36.0))]))
            .role(Role::Region)
            .aria_label("Note editor")
            .child(Toolbar::new(editor))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3().px_5().pt_5().pb_6())
                    .child(
                        html::input()
                            .look(title_look())
                            .aria_label("Note title")
                            .placeholder("Untitled note")
                            .value(title())
                            .on_input(move |event| title.set(event.value())),
                    )
                    .child(BlockRows::new(editor).label("Note body")),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .px_5()
                            .pb_4()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().tabular())
                            .child(count_of(words, "word", None)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(
                                KbdGroup::new()
                                    .child(Kbd::new().child("Ctrl"))
                                    .child(Kbd::new().child("B")),
                            )
                            .child("bold")
                            .child(
                                KbdGroup::new()
                                    .child(Kbd::new().child("Ctrl"))
                                    .child(Kbd::new().child("I")),
                            )
                            .child("italic"),
                    ),
            )
    }
}
