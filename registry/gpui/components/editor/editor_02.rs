use gpui::{Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    Heading1Icon, Heading2Icon, ListChecksIcon, ListIcon, ListOrderedIcon, QuoteIcon, TypeIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::menu_item;
use crate::components::ui::kbd::Kbd;

use super::parts::block_editor::{BlockEditor, BlockRows, use_block_editor};
use super::parts::blocks::{Block, BlockKind};
use super::parts::surface::{card_look, layer_look};

fn menu_look() -> Look {
    Look::new()
        .top_full()
        .left_0()
        .mt_1p5()
        .flex()
        .max_h_80()
        .w_64()
        .max_w_full()
        .origin(0.0, 0.0)
        .flex_col()
        .overflow_y_scroll()
}

fn glyph_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .text_color(theme().muted_foreground)
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .svg_look(|look| look.size_4())
}

const KINDS: [BlockKind; 7] = [
    BlockKind::Text,
    BlockKind::Heading,
    BlockKind::Subheading,
    BlockKind::Bullet,
    BlockKind::Number,
    BlockKind::Check,
    BlockKind::Quote,
];

fn first_blocks() -> Vec<Block> {
    vec![
        Block::new(1, BlockKind::Heading, "Recipe card"),
        Block::new(
            2,
            BlockKind::Text,
            "Start an empty line with a slash to choose what it becomes.",
        ),
        Block::new(3, BlockKind::Check, "Toast the walnuts").done(),
        Block::new(4, BlockKind::Check, "Slice the pears, not too thin"),
        Block::new(5, BlockKind::Text, ""),
    ]
}

fn kinds_for(text: &str) -> Option<Vec<BlockKind>> {
    let query = text.strip_prefix('/')?.trim().to_lowercase();
    let kinds = KINDS.into_iter();
    let found = kinds.filter(|kind| kind.label().to_lowercase().contains(&query));
    Some(found.collect())
}

fn stepped(index: usize, count: usize, is_down: bool) -> usize {
    let most = count.max(1);
    match is_down {
        true => (index + 1) % most,
        false => (index + most - 1) % most,
    }
}

#[derive(Clone, Copy, PartialEq)]
struct SlashMenu {
    editor: BlockEditor,
    index: Signal<usize>,
    dismissed: Signal<Option<String>>,
}

impl SlashMenu {
    fn choices(&self) -> Option<Vec<BlockKind>> {
        let text = self.editor.active_block()?.text;
        let is_dismissed = self.dismissed.read().as_ref() == Some(&text);
        if is_dismissed {
            return None;
        }
        kinds_for(&text)
    }

    fn pick(&self, kind: BlockKind) {
        let index = self.index;
        index.set(0);
        self.editor.replace_active("", kind);
    }

    fn dismiss(&self) {
        let dismissed = self.dismissed;
        dismissed.set(self.editor.active_block().map(|block| block.text));
    }

    fn press_key(&self, event: &KeyDownEvent) -> bool {
        let Some(kinds) = self.choices() else {
            return false;
        };
        let index = self.index;
        let current = index().min(kinds.len().saturating_sub(1));
        match html::key_of(&event) {
            WebKey::ArrowDown => index.set(stepped(current, kinds.len(), true)),
            WebKey::ArrowUp => index.set(stepped(current, kinds.len(), false)),
            WebKey::Escape => self.dismiss(),
            WebKey::Enter | WebKey::Tab => {
                let Some(kind) = kinds.get(current) else {
                    return false;
                };
                self.pick(*kind);
            }
            _ => {
                index.set(0);
                return false;
            }
        }
        true
    }
}

fn kind_icon_of(kind: BlockKind) -> AnyElement {
    match kind {
        BlockKind::Text => TypeIcon::new().into_any_element(),
        BlockKind::Heading => Heading1Icon::new().into_any_element(),
        BlockKind::Subheading => Heading2Icon::new().into_any_element(),
        BlockKind::Bullet => ListIcon::new().into_any_element(),
        BlockKind::Number => ListOrderedIcon::new().into_any_element(),
        BlockKind::Check => ListChecksIcon::new().into_any_element(),
        BlockKind::Quote => QuoteIcon::new().into_any_element(),
    }
}

struct MenuLayer {
    key: Key,
    menu: SlashMenu,
}

component!(MenuLayer);

impl MenuLayer {
    #[track_caller]
    pub fn new(menu: SlashMenu) -> Self {
        Self {
            key: Key::here(),
            menu,
        }
    }
}

impl RenderOnce for MenuLayer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { menu, .. } = self;

        let Some(kinds) = menu.choices() else {
            return Empty.into_any_element();
        };
        let index = menu.index;
        let current = index().min(kinds.len().saturating_sub(1));
        div()
            .look(cn([layer_look(), menu_look()]))
            .when(kinds.is_empty(), |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .px_2()
                                .py_3()
                                .text_size(px(13.0)),
                        )
                        .child("No block has this name."),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::ListBox)
                    .aria_label("Turn the line into")
                    .children(kinds.into_iter().enumerate().map(|(position, kind)| {
                        html::tag()
                            .key(kind.label())
                            .look(cn([menu_item(), Look::new().h_auto().py_1()]))
                            .role(Role::ListBoxOption)
                            .aria_selected(position == current)
                            .data("highlighted", position == current)
                            .on_mouse_enter({
                                let index = index.clone();
                                move |_| index.set(position)
                            })
                            .on_mouse_down({
                                let kind = kind.clone();
                                let menu = menu.clone();
                                move |_| {
                                    prevent_default();
                                    menu.pick(kind);
                                }
                            })
                            .child(div().look(glyph_look()).child(kind_icon_of(kind)))
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col())
                                    .child(
                                        div()
                                            .look(Look::new().truncate().text_size(px(13.0)))
                                            .child(kind.label()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(kind.hint()),
                                    ),
                            )
                    })),
            )
            .into_any_element()
    }
}

pub struct Editor02 {
    key: Key,
}

component!(Editor02);
ndekoui_gpui::default_new!(Editor02);

#[allow(dead_code)]
impl Editor02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Editor02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let editor = use_block_editor(window, cx, first_blocks);
        let menu = SlashMenu {
            editor,
            index: use_signal(window, cx, || 0),
            dismissed: use_signal(window, cx, || None),
        };
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .flex()
                    .min_h(rems(27.0))
                    .w_full()
                    .max_w(rems(32.0))
                    .flex_col()
                    .gap_5()
                    .px_6()
                    .pt_6()
                    .pb_4(),
            ]))
            .role(Role::Region)
            .aria_label("Page with a slash menu")
            .child(
                BlockRows::new(editor)
                    .label("Page text")
                    .on_key({
                        let menu = menu.clone();
                        move |event: KeyDownEvent| menu.press_key(&event)
                    })
                    .layer(move || MenuLayer::new(menu).into_any_element()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_auto()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(Kbd::new().child("/"))
                    .child("opens the menu,")
                    .child(Kbd::new().child("Esc"))
                    .child("keeps the slash as text"),
            )
    }
}
