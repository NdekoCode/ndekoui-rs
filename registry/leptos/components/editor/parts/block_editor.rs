#![allow(dead_code, reason = "an item uses only some of the actions")]

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::{cn, use_id};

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

#[derive(Clone, Copy)]
pub struct BlockEditor {
    pub blocks: RwSignal<Vec<Block>>,
    pub active: RwSignal<Option<u32>>,
    pub selection: RwSignal<(usize, usize)>,
    prefix: StoredValue<String>,
}

pub fn use_block_editor(first_blocks: impl FnOnce() -> Vec<Block>) -> BlockEditor {
    BlockEditor {
        blocks: RwSignal::new(first_blocks()),
        active: RwSignal::new(None),
        selection: RwSignal::new((0, 0)),
        prefix: StoredValue::new(use_id()),
    }
}

impl BlockEditor {
    pub fn field_id(&self, id: u32) -> String {
        let prefix = self.prefix.get_value();
        format!("{prefix}-block-{id}")
    }

    pub fn active_block(&self) -> Option<Block> {
        let id = self.active.get()?;
        self.blocks
            .with(|blocks| blocks.iter().find(|block| block.id == id).cloned())
    }

    fn block_now(&self, id: u32) -> Option<Block> {
        self.blocks
            .with_untracked(|blocks| blocks.iter().find(|block| block.id == id).cloned())
    }

    fn active_now(&self) -> Option<Block> {
        let id = self.active.get_untracked()?;
        self.block_now(id)
    }

    fn change<Out>(&self, edit: impl FnOnce(&mut Vec<Block>) -> Out) -> Out {
        let mut blocks = self.blocks.write();
        edit(&mut blocks)
    }

    fn set_active(&self, id: Option<u32>) {
        self.active.set(id);
    }

    fn set_selection(&self, start: usize, end: usize) {
        self.selection.set((start, end));
    }

    fn selection_now(&self) -> (usize, usize) {
        self.selection.get_untracked()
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
        self.blocks
            .with_untracked(|blocks| neighbour_in(blocks, id, is_up))
    }

    pub fn is_marked(&self, marker: &str) -> bool {
        let (start, end) = self.selection.get();
        let block = self.active_block();
        block.is_some_and(|block| is_marked(&block.text, start, end, marker))
    }

    fn press_key(&self, id: u32, event: &ev::KeyboardEvent) {
        let has_command = event.ctrl_key() || event.meta_key();
        let key = event.key();
        let is_plain_enter = key == "Enter" && !event.shift_key();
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

fn span_view(span: super::blocks::Span) -> impl IntoView {
    let class = span.class();
    view! { <span class=class>{span.text}</span> }
}

#[component]
pub fn DrawnText(#[prop(into)] text: Signal<String>) -> impl IntoView {
    move || {
        let spans = text.with(|text| spans_of(text));
        spans.into_iter().map(span_view).collect_view()
    }
}

#[component]
fn BlockMark(
    editor: BlockEditor,
    id: u32,
    kind: Memo<BlockKind>,
    is_done: Memo<bool>,
) -> impl IntoView {
    let number = move || editor.blocks.with(|blocks| number_of(blocks, id));
    move || match kind.get() {
        BlockKind::Bullet => view! {
            <span class=MARK aria-hidden="true">
                <span class="bg-foreground/60 size-1.5 rounded-full"></span>
            </span>
        }
        .into_any(),
        BlockKind::Number => view! {
            <span class=MARK aria-hidden="true">
                {number}
                "."
            </span>
        }
        .into_any(),
        BlockKind::Check => view! {
            <span class="flex h-6 w-4 shrink-0 items-center">
                <Checkbox
                    checked=is_done
                    on_checked_change=move |_: bool| editor.toggle_done(id)
                    attr:aria-label="Mark as done"
                />
            </span>
        }
        .into_any(),
        _ => ().into_any(),
    }
}

#[component]
fn BlockRow(
    editor: BlockEditor,
    id: u32,
    on_key: Option<Callback<ev::KeyboardEvent, bool>>,
    layer: Option<ViewFn>,
) -> impl IntoView {
    let block = Memo::new(move |_| {
        let found = editor
            .blocks
            .with(|blocks| blocks.iter().find(|block| block.id == id).cloned());
        found.unwrap_or_default()
    });
    let kind = Memo::new(move |_| block.with(|block| block.kind));
    let is_done = Memo::new(move |_| block.with(|block| block.is_done));
    let text = Signal::derive(move || block.with(|block| block.text.clone()));
    let is_active = Memo::new(move |_| editor.active.get() == Some(id));
    let is_quote = move || kind.get() == BlockKind::Quote;
    let field_classes = move || block.with(|block| cn(&[FIELD, &text_class_of(block)]));
    let drawn_classes = move || block.with(|block| cn(&[DRAWN, &text_class_of(block)]));
    let press_key = move |event: ev::KeyboardEvent| {
        let is_taken = on_key.is_some_and(|on_key| on_key.run(event.clone()));
        if is_taken {
            event.prevent_default();
            return;
        }
        editor.press_key(id, &event);
    };
    let leave = move |_| {
        let is_still_active = editor.active.get_untracked() == Some(id);
        if is_still_active {
            editor.set_active(None);
        }
    };
    let layer = StoredValue::new(layer);
    let shown_layer = move || layer.get_value().map(|layer| layer.run());
    let drawn = move || {
        view! {
            <div
                role="textbox"
                tabindex="0"
                aria-label=move || kind.get().label()
                class=drawn_classes
                on:focus=move |_| editor.focus_end(id)
            >
                <Show
                    when=move || text.with(String::is_empty)
                    fallback=move || view! { <DrawnText text=text /> }
                >
                    <span class="text-muted-foreground">
                        {move || placeholder_of(kind.get())}
                    </span>
                </Show>
            </div>
        }
    };
    view! {
        <div class=ROW data-quote=move || is_quote().then_some("true")>
            <BlockMark editor=editor id=id kind=kind is_done=is_done />
            <Show when=move || is_active.get() fallback=drawn>
                <textarea
                    id=editor.field_id(id)
                    rows="1"
                    aria-label=move || kind.get().label()
                    placeholder=move || placeholder_of(kind.get())
                    class=field_classes
                    prop:value=text
                    on:input=move |event| editor.write(id, &event_target_value(&event))
                    on:select=move |_| editor.read_selection(id)
                    on:keyup=move |_| editor.read_selection(id)
                    on:click=move |_| editor.read_selection(id)
                    on:keydown=press_key
                    on:blur=leave
                >
                    {text.get_untracked()}
                </textarea>
                {shown_layer}
            </Show>
        </div>
    }
}

#[component]
pub fn BlockRows(
    editor: BlockEditor,
    #[prop(into)] label: String,
    #[prop(into, optional)] on_key: Option<Callback<ev::KeyboardEvent, bool>>,
    #[prop(into, optional)] layer: Option<ViewFn>,
) -> impl IntoView {
    let ids = move || {
        editor
            .blocks
            .with(|blocks| blocks.iter().map(|block| block.id).collect::<Vec<u32>>())
    };
    view! {
        <div role="group" aria-label=label class="flex flex-col gap-1">
            <For each=ids key=|id| *id let:id>
                <BlockRow editor=editor id=id on_key=on_key layer=layer.clone() />
            </For>
        </div>
    }
}
