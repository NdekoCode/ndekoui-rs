#![allow(dead_code, reason = "an item uses only some of the actions")]

use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id};

use crate::components::ui::checkbox::Checkbox;

use super::blocks::{
    BOLD, Block, BlockKind, CODE, ITALIC, index_of, is_marked, merge_back, number_of, set_kind,
    spans_of, split_block, toggle_mark, toggled_kind_of, units_of, write_text,
};
use super::field::{select_range, with_selection};

const ROW: &str = "relative flex items-start gap-2 py-0.5 data-quote:border-foreground/20 data-quote:border-l-2 data-quote:pl-3";

const FIELD: &str = "field-sizing-content block w-full min-w-0 flex-1 resize-none bg-transparent p-0 outline-none placeholder:text-muted-foreground";

const DRAWN: &str =
    "min-h-6 w-full min-w-0 flex-1 cursor-text break-words whitespace-pre-wrap outline-none";

const MARK: &str = "text-muted-foreground flex h-6 w-4 shrink-0 items-center justify-center text-[13px] tabular-nums select-none";

const DONE: &str = "text-muted-foreground line-through";

fn marker_of_key(key: &str) -> Option<&'static str> {
    match key {
        "b" | "B" => Some(BOLD),
        "i" | "I" => Some(ITALIC),
        "e" | "E" => Some(CODE),
        _ => None,
    }
}

fn text_class_of(block: &Block) -> String {
    let class = block.kind.class();
    if block.is_done {
        return cn(&[class, DONE]);
    }
    class.to_string()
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

pub fn use_block_editor(first_blocks: impl FnOnce() -> Vec<Block>) -> BlockEditor {
    let prefix = use_id();
    BlockEditor {
        blocks: use_signal(first_blocks),
        active: use_signal(|| None),
        selection: use_signal(|| (0, 0)),
        prefix: use_signal(|| prefix),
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
        let mut blocks = self.blocks;
        blocks.with_mut(edit)
    }

    fn set_active(&self, id: Option<u32>) {
        let mut active = self.active;
        active.set(id);
    }

    fn set_selection(&self, start: usize, end: usize) {
        let mut selection = self.selection;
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

    fn press_key(&self, id: u32, event: &KeyboardEvent) {
        let modifiers = event.modifiers();
        let has_command = modifiers.ctrl() || modifiers.meta();
        let key = event.key().to_string();
        let is_plain_enter = key == "Enter" && !modifiers.shift();
        if is_plain_enter {
            event.prevent_default();
            self.split(id);
            return;
        }
        let marker = marker_of_key(&key).filter(|_| has_command);
        if let Some(marker) = marker {
            event.prevent_default();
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

#[component]
pub fn DrawnText(text: String) -> Element {
    rsx! {
        for (index, span) in spans_of(&text).into_iter().enumerate() {
            span { key: "{index}", class: span.class(), "{span.text}" }
        }
    }
}

#[component]
fn BlockMark(editor: BlockEditor, block: Block, number: usize) -> Element {
    let id = block.id;
    match block.kind {
        BlockKind::Bullet => rsx! {
            span { class: MARK, aria_hidden: "true",
                span { class: "bg-foreground/60 size-1.5 rounded-full" }
            }
        },
        BlockKind::Number => rsx! {
            span { class: MARK, aria_hidden: "true", "{number}." }
        },
        BlockKind::Check => rsx! {
            span { class: "flex h-6 w-4 shrink-0 items-center",
                Checkbox {
                    checked: block.is_done,
                    on_checked_change: move |_| editor.toggle_done(id),
                    aria_label: "Mark as done",
                }
            }
        },
        _ => rsx! {},
    }
}

#[component]
fn BlockRow(
    editor: BlockEditor,
    block: Block,
    number: usize,
    is_active: bool,
    on_key: Option<Callback<KeyboardEvent, bool>>,
    children: Element,
) -> Element {
    let id = block.id;
    let is_quote = block.kind == BlockKind::Quote;
    let is_empty = block.text.is_empty();
    let field_classes = cn(&[FIELD, &text_class_of(&block)]);
    let drawn_classes = cn(&[DRAWN, &text_class_of(&block)]);
    let press_key = move |event: KeyboardEvent| {
        let is_taken = on_key.is_some_and(|on_key| on_key.call(event.clone()));
        if is_taken {
            event.prevent_default();
            return;
        }
        editor.press_key(id, &event);
    };
    let leave = move |_| {
        let is_still_active = *editor.active.peek() == Some(id);
        if is_still_active {
            editor.set_active(None);
        }
    };
    rsx! {
        div { class: ROW, "data-quote": is_quote.then_some("true"),
            BlockMark { editor, block: block.clone(), number }
            if is_active {
                textarea {
                    id: editor.field_id(id),
                    rows: "1",
                    aria_label: block.kind.label(),
                    placeholder: placeholder_of(block.kind),
                    class: field_classes,
                    value: block.text.clone(),
                    oninput: move |event| editor.write(id, &event.value()),
                    onselect: move |_| editor.read_selection(id),
                    onkeyup: move |_| editor.read_selection(id),
                    onclick: move |_| editor.read_selection(id),
                    onkeydown: press_key,
                    onblur: leave,
                }
                {children}
            } else {
                div {
                    role: "textbox",
                    tabindex: "0",
                    aria_label: block.kind.label(),
                    class: drawn_classes,
                    onfocus: move |_| editor.focus_end(id),
                    if is_empty {
                        span { class: "text-muted-foreground", {placeholder_of(block.kind)} }
                    } else {
                        DrawnText { text: block.text.clone() }
                    }
                }
            }
        }
    }
}

#[component]
pub fn BlockRows(
    editor: BlockEditor,
    #[props(into)] label: String,
    on_key: Option<Callback<KeyboardEvent, bool>>,
    layer: Option<Element>,
) -> Element {
    let active = (editor.active)();
    let blocks = (editor.blocks)();
    rsx! {
        div { role: "group", aria_label: label, class: "flex flex-col gap-1",
            for block in blocks.iter() {
                BlockRow {
                    key: "{block.id}",
                    editor,
                    block: block.clone(),
                    number: number_of(&blocks, block.id),
                    is_active: active == Some(block.id),
                    on_key,
                    {layer.clone()}
                }
            }
        }
    }
}
