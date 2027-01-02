use gpui::{Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;

use super::blocks::{
    BOLD, Block, BlockKind, CODE, ITALIC, Span, index_of, is_marked, merge_back, number_of,
    set_kind, spans_of, split_block, toggle_mark, toggled_kind_of, units_of, write_text,
};
use super::field::{select_range, with_selection};

fn row_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .items_start()
        .gap_2()
        .py_0p5()
        .when_data("quote", |look| {
            look.border_color(theme().foreground.opacity(0.2))
                .border_l_2()
                .pl_3()
        })
}

fn field_look() -> Look {
    Look::new()
        .block()
        .w_full()
        .min_w_0()
        .flex_1()
        .bg(transparent_black())
        .p_0()
        .placeholder(|look| look.text_color(theme().muted_foreground))
}

fn drawn_look() -> Look {
    Look::new()
        .min_h_6()
        .w_full()
        .min_w_0()
        .flex_1()
        .cursor_text()
        .whitespace_normal()
}

fn mark_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_6()
        .w_4()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .text_size(px(13.0))
        .tabular()
        .select_none()
}

fn done_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .line_through()
}

fn marker_of_key(key: &str) -> Option<&'static str> {
    match key {
        "b" | "B" => Some(BOLD),
        "i" | "I" => Some(ITALIC),
        "e" | "E" => Some(CODE),
        _ => None,
    }
}

fn text_look_of(block: &Block) -> Look {
    let look = block.kind.look();
    if block.is_done {
        return cn([look, done_look()]);
    }
    look
}

fn placeholder_of(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Text => "Write something",
        _ => kind.label(),
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct BlockEditor {
    pub blocks: Signal<Vec<Block>>,
    pub active: Signal<Option<u32>>,
    pub selection: Signal<(usize, usize)>,
    prefix: Signal<String>,
}

#[track_caller]
pub fn use_block_editor(
    window: &mut Window,
    cx: &mut App,
    first_blocks: impl FnOnce() -> Vec<Block>,
) -> BlockEditor {
    let prefix = use_id(window, cx);
    BlockEditor {
        blocks: use_signal(window, cx, first_blocks),
        active: use_signal(window, cx, || None),
        selection: use_signal(window, cx, || (0, 0)),
        prefix: use_signal(window, cx, || prefix),
    }
}

impl BlockEditor {
    pub fn field_id(&self, id: u32) -> String {
        let prefix = self.prefix.peek();
        format!("{prefix}-block-{id}")
    }

    pub fn active_block(&self) -> Option<Block> {
        let id = (self.active)()?;
        let blocks = self.blocks.read();
        blocks.iter().find(|block| block.id == id).cloned()
    }

    fn block_now(&self, id: u32) -> Option<Block> {
        let blocks = self.blocks.peek();
        blocks.iter().find(|block| block.id == id).cloned()
    }

    fn active_now(&self) -> Option<Block> {
        let id = (*self.active.peek())?;
        self.block_now(id)
    }

    fn change<Out>(&self, edit: impl FnOnce(&mut Vec<Block>) -> Out) -> Out {
        let blocks = self.blocks;
        blocks.with_mut(edit)
    }

    fn set_active(&self, id: Option<u32>) {
        let active = self.active;
        active.set(id);
    }

    fn set_selection(&self, start: usize, end: usize) {
        let selection = self.selection;
        selection.set((start, end));
    }

    fn selection_now(&self) -> (usize, usize) {
        *self.selection.peek()
    }

    pub fn focus(&self, id: u32, start: usize, end: usize) {
        self.set_active(Some(id));
        self.set_selection(start, end);
        select_range(&self.field_id(id), start, end);
    }

    fn focus_end(&self, id: u32) {
        let block = self.block_now(id);
        let caret = block.map_or(0, |block| units_of(&block.text));
        self.focus(id, caret, caret);
    }

    fn read_selection(&self, id: u32) {
        let editor = *self;
        with_selection(&self.field_id(id), move |start, end| {
            editor.set_selection(start, end);
        });
    }

    pub fn write(&self, id: u32, text: &str) {
        let has_changed_kind = self.change(|blocks| write_text(blocks, id, text));
        if has_changed_kind {
            self.focus(id, 0, 0);
            return;
        }
        self.read_selection(id);
    }

    pub fn pick_kind(&self, picked: BlockKind) {
        let Some(block) = self.active_now() else {
            return;
        };
        let kind = toggled_kind_of(block.kind, picked);
        let (start, end) = self.selection_now();
        self.change(|blocks| set_kind(blocks, block.id, kind));
        self.focus(block.id, start, end);
    }

    pub fn replace_active(&self, text: &str, kind: BlockKind) {
        let Some(block) = self.active_now() else {
            return;
        };
        self.change(|blocks| {
            let _ = write_text(blocks, block.id, text);
            set_kind(blocks, block.id, kind);
        });
        self.focus_end(block.id);
    }

    pub fn toggle_done(&self, id: u32) {
        self.change(|blocks| {
            let found = blocks.iter_mut().find(|block| block.id == id);
            if let Some(block) = found {
                block.is_done = !block.is_done;
            }
        });
    }

    pub fn mark(&self, marker: &'static str) {
        let Some(block) = self.active_now() else {
            return;
        };
        let editor = *self;
        with_selection(&self.field_id(block.id), move |start, end| {
            let edit = toggle_mark(&block.text, start, end, marker);
            editor.change(|blocks| write_text(blocks, block.id, &edit.text));
            editor.focus(block.id, edit.start, edit.end);
        });
    }

    fn split(&self, id: u32) {
        let editor = *self;
        with_selection(&self.field_id(id), move |start, end| {
            let new_id = editor.change(|blocks| split_block(blocks, id, start, end));
            if let Some(new_id) = new_id {
                editor.focus(new_id, 0, 0);
            }
        });
    }

    fn step_back(&self, id: u32) {
        let editor = *self;
        with_selection(&self.field_id(id), move |start, end| {
            let is_at_start = start == 0 && end == 0;
            if !is_at_start {
                return;
            }
            let merged = editor.change(|blocks| merge_back(blocks, id));
            if let Some((target, caret)) = merged {
                editor.focus(target, caret, caret);
            }
        });
    }

    fn step(&self, id: u32, is_up: bool) {
        let Some(block) = self.block_now(id) else {
            return;
        };
        let last = units_of(&block.text);
        let editor = *self;
        with_selection(&self.field_id(id), move |start, _end| {
            let is_at_edge = match is_up {
                true => start == 0,
                false => start == last,
            };
            let Some(target) = editor.neighbour_of(id, is_up).filter(|_| is_at_edge) else {
                return;
            };
            editor.focus_end(target);
        });
    }

    fn neighbour_of(&self, id: u32, is_up: bool) -> Option<u32> {
        let blocks = self.blocks.peek();
        neighbour_in(&blocks, id, is_up)
    }

    pub fn is_marked(&self, marker: &str) -> bool {
        let (start, end) = (self.selection)();
        let block = self.active_block();
        block.is_some_and(|block| is_marked(&block.text, start, end, marker))
    }

    fn press_key(&self, id: u32, event: &KeyDownEvent) {
        let modifiers = event.keystroke.modifiers;
        let has_command = modifiers.control || modifiers.platform;
        let key = html::key_of(&event).to_string();
        let is_plain_enter = key == "Enter" && !modifiers.shift;
        if is_plain_enter {
            prevent_default();
            self.split(id);
            return;
        }
        let marker = marker_of_key(&key).filter(|_| has_command);
        if let Some(marker) = marker {
            prevent_default();
            self.mark(marker);
            return;
        }
        match key.as_str() {
            "Backspace" => self.step_back(id),
            "ArrowUp" => self.step(id, true),
            "ArrowDown" => self.step(id, false),
            _ => {}
        }
    }
}

fn neighbour_in(blocks: &[Block], id: u32, is_up: bool) -> Option<u32> {
    let index = index_of(blocks, id)?;
    let target = match is_up {
        true => index.checked_sub(1)?,
        false => index + 1,
    };
    blocks.get(target).map(|block| block.id)
}

pub struct DrawnText {
    key: Key,
    text: String,
}

component!(DrawnText);
ndekoui_gpui::default_new!(DrawnText);

#[allow(dead_code)]
impl DrawnText {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for DrawnText {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { text, .. } = self;

        html::sentence()
            .children(spans_of(&text).iter().flat_map(Span::words))
            .into_any_element()
    }
}

struct BlockMark {
    key: Key,
    editor: BlockEditor,
    block: Block,
    number: usize,
}

component!(BlockMark);

impl BlockMark {
    #[track_caller]
    pub fn new(editor: BlockEditor, block: Block) -> Self {
        Self {
            key: Key::here(),
            editor,
            block,
            number: 0,
        }
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = number;
        self
    }
}

impl RenderOnce for BlockMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            editor,
            block,
            number,
            ..
        } = self;

        let id = block.id;
        match block.kind {
            BlockKind::Bullet => div()
                .look(mark_look())
                .data("aria-hidden", true)
                .child(
                    div().look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.6))
                            .size_1p5()
                            .rounded_full(),
                    ),
                )
                .into_any_element(),
            BlockKind::Number => div()
                .look(mark_look())
                .data("aria-hidden", true)
                .child(format!("{number}."))
                .into_any_element(),
            BlockKind::Check => div()
                .look(
                    Look::new()
                        .flex()
                        .h_6()
                        .w_4()
                        .flex_shrink_0()
                        .items_center(),
                )
                .child(
                    Checkbox::new()
                        .checked(block.is_done)
                        .on_checked_change(move |_| editor.toggle_done(id))
                        .aria_label("Mark as done"),
                )
                .into_any_element(),
            _ => Empty.into_any_element(),
        }
    }
}

struct BlockRow {
    key: Key,
    editor: BlockEditor,
    block: Block,
    number: usize,
    is_active: bool,
    on_key: Option<Callback<KeyDownEvent, bool>>,
    children: Vec<AnyElement>,
}

component!(BlockRow);

impl BlockRow {
    #[track_caller]
    pub fn new(editor: BlockEditor, block: Block) -> Self {
        Self {
            key: Key::here(),
            editor,
            block,
            number: 0,
            is_active: false,
            on_key: None,
            children: Vec::new(),
        }
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = number;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_key(mut self, on_key: impl Fn(KeyDownEvent) -> bool + 'static) -> Self {
        self.on_key = Some(Callback::new(on_key));
        self
    }
}

impl ParentElement for BlockRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for BlockRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            editor,
            block,
            number,
            is_active,
            on_key,
            children,
            ..
        } = self;

        let id = block.id;
        let is_quote = block.kind == BlockKind::Quote;
        let is_empty = block.text.is_empty();
        let field_looks = cn([field_look(), text_look_of(&block)]);
        let drawn_looks = cn([drawn_look(), text_look_of(&block)]);
        let press_key = {
            let editor = editor.clone();
            let id = id.clone();
            move |event: KeyDownEvent| {
                let heard = on_key.as_ref();
                let is_taken = heard.is_some_and(|on_key| on_key.call(event.clone()));
                if is_taken {
                    prevent_default();
                    return;
                }
                editor.press_key(id, &event);
            }
        };
        let leave = {
            let editor = editor.clone();
            let id = id.clone();
            move |_| {
                let is_still_active = *editor.active.peek() == Some(id);
                if is_still_active {
                    editor.set_active(None);
                }
            }
        };
        div()
            .look(row_look())
            .data("quote", is_quote)
            .child(BlockMark::new(editor, block.clone()).number(number))
            .map(|parent| {
                if is_active {
                    return parent
                        .child(
                            html::textarea()
                                .look(field_looks)
                                .id(editor.field_id(id))
                                .rows(1)
                                .grows_to(1000.0)
                                .aria_label(block.kind.label())
                                .placeholder(placeholder_of(block.kind))
                                .value(block.text.clone())
                                .on_input({
                                    let editor = editor.clone();
                                    let id = id.clone();
                                    move |event| editor.write(id, &event.value())
                                })
                                .on_select({
                                    let editor = editor.clone();
                                    let id = id.clone();
                                    move |_| editor.read_selection(id)
                                })
                                .on_key_up({
                                    let editor = editor.clone();
                                    let id = id.clone();
                                    move |_| editor.read_selection(id)
                                })
                                .on_click(move |_| editor.read_selection(id))
                                .on_key_down(press_key)
                                .on_blur(leave),
                        )
                        .children(children);
                }
                parent.child(
                    html::tag()
                        .look(drawn_looks)
                        .role(Role::TextInput)
                        .tabindex(0)
                        .aria_label(block.kind.label())
                        .on_focus(move |_| editor.focus_end(id))
                        .map(|parent| {
                            if is_empty {
                                return parent.child(
                                    div()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .child(placeholder_of(block.kind)),
                                );
                            }
                            parent.child(DrawnText::new().text(block.text.clone()))
                        }),
                )
            })
    }
}

pub struct BlockRows {
    key: Key,
    editor: BlockEditor,
    label: String,
    on_key: Option<Callback<KeyDownEvent, bool>>,
    layer: Option<Drawing>,
}

component!(BlockRows);

#[allow(dead_code)]
impl BlockRows {
    #[track_caller]
    pub fn new(editor: BlockEditor) -> Self {
        Self {
            key: Key::here(),
            editor,
            label: String::new(),
            on_key: None,
            layer: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn on_key(mut self, on_key: impl Fn(KeyDownEvent) -> bool + 'static) -> Self {
        self.on_key = Some(Callback::new(on_key));
        self
    }

    pub fn layer(mut self, layer: impl Into<Drawing>) -> Self {
        self.layer = Some(layer.into());
        self
    }
}

impl RenderOnce for BlockRows {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            editor,
            label,
            on_key,
            layer,
            ..
        } = self;

        let active = (editor.active)();
        let blocks = (editor.blocks)();
        div()
            .look(Look::new().flex().flex_col().gap_1())
            .role(Role::Group)
            .aria_label(label)
            .children(blocks.iter().map(|block| {
                BlockRow::new(editor, block.clone())
                    .key(block.id.to_string())
                    .number(number_of(&blocks, block.id))
                    .is_active(active == Some(block.id))
                    .when_some(on_key.clone(), |parent, on_key| {
                        parent.on_key(move |event| on_key.call(event))
                    })
                    .children(layer.clone().clone())
            }))
    }
}
