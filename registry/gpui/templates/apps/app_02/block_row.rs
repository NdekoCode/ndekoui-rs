use gpui::KeyDownEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    ArrowDownIcon, ArrowUpIcon, CheckIcon, GripVerticalIcon, Heading2Icon, Icon, ListChecksIcon,
    ListIcon, TrashIcon, TypeIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

use super::dom::{Caret, block_field, focus_later, has_command, hold_typing, with_caret};
use super::model::{BLOCK_KINDS, Block, BlockKind, kind_name_of};
use super::store::{Store, act};

fn field_look() -> Look {
    Look::new()
        .col_start(1)
        .row_start(1)
        .min_w_0()
        .whitespace_normal()
}

pub fn kind_icon_of(kind: BlockKind) -> Icon {
    match kind {
        BlockKind::Text => TypeIcon,
        BlockKind::Heading => Heading2Icon,
        BlockKind::Todo => ListChecksIcon,
        BlockKind::Bullet => ListIcon,
    }
}

fn type_of(kind: BlockKind) -> Look {
    match kind {
        BlockKind::Heading => Look::new()
            .pt_3()
            .pb_0p5()
            .text_lg()
            .line_height(rems(1.75))
            .font_weight(FontWeight::SEMIBOLD),
        BlockKind::Text => Look::new()
            .py_1()
            .text_size(px(15.0))
            .line_height(rems(1.5)),
        BlockKind::Todo | BlockKind::Bullet => Look::new()
            .py_0p5()
            .text_size(px(15.0))
            .line_height(rems(1.5)),
    }
}

fn lead_place_of(kind: BlockKind) -> Look {
    match kind {
        BlockKind::Heading => Look::new().pt_3(),
        BlockKind::Text => Look::new().pt_0p5(),
        BlockKind::Todo | BlockKind::Bullet => Look::new().pt_0(),
    }
}

fn done_tone_of(is_done: bool) -> Look {
    if is_done {
        return Look::new().text_color(theme().muted_foreground);
    }
    Look::new().text_color(theme().foreground)
}

/// The field cannot strike its own words: the copy that gives it its height draws the line.
fn copy_look_of(is_done: bool) -> Look {
    if is_done {
        return Look::new()
            .text_color(transparent_black())
            .line_through()
            .text_decoration_color(theme().foreground.opacity(0.3));
    }
    Look::new().invisible()
}

/// The space keeps the height of an empty last line. A struck text goes without it: the line
/// would run past the words.
fn copied_text_of(text: &str, is_struck: bool) -> String {
    let needs_space = text.is_empty() || text.ends_with('\n');
    if is_struck && !needs_space {
        return text.to_string();
    }
    format!("{text} ")
}

fn hint_of(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Text => "Write something, or start with # - []",
        BlockKind::Heading => "Heading",
        BlockKind::Todo => "To do",
        BlockKind::Bullet => "List item",
    }
}

/// An empty block says what it takes only while it is written in.
fn shown_hint_of(kind: BlockKind, is_focused: bool) -> &'static str {
    if is_focused {
        return hint_of(kind);
    }
    ""
}

fn go_to(id: Option<u32>, caret: Caret) {
    if let Some(id) = id {
        focus_later(block_field(id), caret);
    }
}

fn carry(store: Store, id: u32, is_up: bool) {
    act(store, |notebook| notebook.move_block(id, is_up));
    go_to(Some(id), Caret::Kept);
}

fn text_of(store: Store, id: u32) -> String {
    let notebook = store.peek();
    let block = notebook.block(id);
    block.map(|block| block.text.clone()).unwrap_or_default()
}

fn split_at_caret(store: Store, id: u32) {
    prevent_default();
    with_caret(id, text_of(store, id), move |caret| {
        let mut target = id;
        act(store, |notebook| target = notebook.split(id, caret));
        go_to(Some(target), Caret::Start);
    });
}

fn cross_edge(store: Store, id: u32, is_down: bool) {
    let text = text_of(store, id);
    let length = text.encode_utf16().count();
    with_caret(id, text, move |caret| {
        let is_at_edge = match is_down {
            true => caret >= length,
            false => caret == 0,
        };
        if is_at_edge {
            let neighbour = store.peek().neighbour(id, is_down);
            go_to(neighbour, Caret::End);
        }
    });
}

fn press_key(store: Store, block: &Block, event: &KeyDownEvent) {
    hold_typing(event);
    if html::is_composing(&event) {
        return;
    }
    let id = block.id;
    let modifiers = event.keystroke.modifiers;
    let is_moving = modifiers.alt;
    let is_marking = has_command(event);
    match html::key_of(&event) {
        WebKey::Enter if is_marking => act(store, |notebook| notebook.toggle_done(id)),
        WebKey::Enter if !modifiers.shift => split_at_caret(store, id),
        WebKey::Backspace if block.text.is_empty() => {
            prevent_default();
            let mut target = None;
            act(store, |notebook| target = notebook.erase(id));
            go_to(target, Caret::End);
        }
        WebKey::ArrowUp if is_moving => carry(store, id, true),
        WebKey::ArrowDown if is_moving => carry(store, id, false),
        WebKey::ArrowUp => cross_edge(store, id, false),
        WebKey::ArrowDown => cross_edge(store, id, true),
        _ => {}
    }
}

struct BlockMenu {
    key: Key,
    store: Store,
    id: u32,
    kind: BlockKind,
}

component!(BlockMenu);

impl BlockMenu {
    #[track_caller]
    pub fn new(store: Store, kind: BlockKind) -> Self {
        Self {
            key: Key::here(),
            store,
            id: 0,
            kind,
        }
    }

    pub fn id(mut self, id: u32) -> Self {
        self.id = id;
        self
    }
}

impl RenderOnce for BlockMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store, id, kind, ..
        } = self;

        let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(cn([
                        trigger,
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .size_6()
                            .rounded(theme().radius_md)
                            .opacity(0.0)
                            .transition(Moves::OPACITY, 150, Curve::Default)
                            .group_focus_within("block", |look| look.opacity(1.0))
                            .group_hover("block", |look| look.opacity(1.0))
                            .when_data("aria-expanded", |look| look.opacity(1.0)),
                    ]))
                    .aria_label(format!("Change this {} block", kind_name_of(kind)))
                    .child(GripVerticalIcon::new().look(Look::new().size_3p5())),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_48())
                    .children(BLOCK_KINDS.into_iter().map(|choice| {
                        DropdownMenuItem::new()
                            .key(kind_name_of(choice))
                            .on_click({
                                let choice = choice.clone();
                                let id = id.clone();
                                let store = store.clone();
                                move |_| act(store, |notebook| notebook.change_kind(id, choice))
                            })
                            .child((kind_icon_of(choice)).draw().into_any_element())
                            .child(div().look(Look::new().flex_1()).child(kind_name_of(choice)))
                            .when(choice == kind, |parent| parent.child(CheckIcon::new()))
                    }))
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .on_click({
                                let id = id.clone();
                                let store = store.clone();
                                move |_| act(store, |notebook| notebook.move_block(id, true))
                            })
                            .child(ArrowUpIcon::new())
                            .child("Move up"),
                    )
                    .child(
                        DropdownMenuItem::new()
                            .on_click({
                                let id = id.clone();
                                let store = store.clone();
                                move |_| act(store, |notebook| notebook.move_block(id, false))
                            })
                            .child(ArrowDownIcon::new())
                            .child("Move down"),
                    )
                    .child(DropdownMenuSeparator::new())
                    .child(
                        DropdownMenuItem::new()
                            .variant(DropdownMenuItemVariant::Destructive)
                            .on_click(move |_| {
                                act(store, |notebook| {
                                    notebook.remove_block(id);
                                });
                            })
                            .child(TrashIcon::new())
                            .child("Delete block"),
                    ),
            )
    }
}

pub struct BlockRow {
    key: Key,
    store: Store,
    block: Block,
    is_locked: bool,
}

component!(BlockRow);

#[allow(dead_code)]
impl BlockRow {
    #[track_caller]
    pub fn new(store: Store, block: Block) -> Self {
        Self {
            key: Key::here(),
            store,
            block,
            is_locked: false,
        }
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }
}

impl RenderOnce for BlockRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            store,
            block,
            is_locked,
            ..
        } = self;

        let id = block.id;
        let kind = block.kind;
        let is_struck = block.is_done && kind == BlockKind::Todo;
        let text = block.text.clone();
        let copied_text = copied_text_of(&text, is_struck);
        let is_focused = use_signal(window, cx, || false);
        let hint = shown_hint_of(kind, is_focused());
        let press = {
            let store = store.clone();
            move |event: KeyDownEvent| press_key(store, &block, &event)
        };
        div()
            .look(
                Look::new()
                    .group("block")
                    .ml_neg_7()
                    .flex()
                    .items_start()
                    .gap_1(),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().flex().w_6().flex_shrink_0(),
                        lead_place_of(kind),
                    ]))
                    .when(!is_locked, |parent| {
                        parent.child(BlockMenu::new(store, kind).id(id))
                    }),
            )
            .when(kind == BlockKind::Todo, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .h_7()
                                .flex_shrink_0()
                                .items_center()
                                .pr_1p5(),
                        )
                        .child(
                            Checkbox::new()
                                .checked(is_struck)
                                .disabled(is_locked)
                                .aria_label(format!("Mark as done: {text}"))
                                .on_checked_change({
                                    let id = id.clone();
                                    let store = store.clone();
                                    move |_: bool| act(store, |notebook| notebook.toggle_done(id))
                                }),
                        ),
                )
            })
            .when(kind == BlockKind::Bullet, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .h_7()
                                .w_5()
                                .flex_shrink_0()
                                .items_center()
                                .justify_center(),
                        )
                        .data("aria-hidden", true)
                        .child(
                            div().look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.6))
                                    .size_1p5()
                                    .rounded_full(),
                            ),
                        ),
                )
            })
            .child(
                div()
                    .look(Look::new().grid().min_w_0().flex_1())
                    .child(
                        div()
                            .look(cn([field_look(), type_of(kind), copy_look_of(is_struck)]))
                            .data("aria-hidden", true)
                            .child(copied_text),
                    )
                    .child(
                        html::textarea()
                            .look(cn([
                                field_look(),
                                Look::new()
                                    .h_full()
                                    .w_full()
                                    .overflow_hidden()
                                    .bg(transparent_black())
                                    .transition(Moves::COLORS, 150, Curve::Default)
                                    .placeholder(|look| look.text_color(theme().muted_foreground)),
                                type_of(kind),
                                done_tone_of(is_struck),
                            ]))
                            .data(format!("block-field={id}"), true)
                            .rows(1)
                            .readonly(is_locked)
                            .aria_label(kind_name_of(kind))
                            .placeholder(hint)
                            .on_focus(move |_| is_focused.set(true))
                            .on_blur(move |_| is_focused.set(false))
                            .value(text)
                            .on_input(move |event| {
                                act(store, |notebook| notebook.write(id, event.value()))
                            })
                            .on_key_down(press),
                    ),
            )
    }
}
