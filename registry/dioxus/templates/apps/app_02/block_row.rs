use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ArrowDownIcon, ArrowUpIcon, CheckIcon, GripVerticalIcon, Heading2Icon, Icon, IconProps,
    ListChecksIcon, ListIcon, TrashIcon, TypeIcon,
};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

use super::dom::{Caret, block_field, focus_later, has_command, hold_typing, with_caret};
use super::model::{BLOCK_KINDS, Block, BlockKind, kind_name_of};
use super::store::{Store, act};

const FIELD: &str = "col-start-1 row-start-1 min-w-0 break-words whitespace-pre-wrap";

pub fn kind_icon_of(kind: BlockKind) -> Icon {
    match kind {
        BlockKind::Text => TypeIcon,
        BlockKind::Heading => Heading2Icon,
        BlockKind::Todo => ListChecksIcon,
        BlockKind::Bullet => ListIcon,
    }
}

fn type_of(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Heading => "pt-3 pb-0.5 text-lg leading-7 font-semibold",
        BlockKind::Text => "py-1 text-[15px] leading-6",
        BlockKind::Todo | BlockKind::Bullet => "py-0.5 text-[15px] leading-6",
    }
}

fn lead_place_of(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Heading => "pt-3",
        BlockKind::Text => "pt-0.5",
        BlockKind::Todo | BlockKind::Bullet => "pt-0",
    }
}

fn done_tone_of(is_done: bool) -> &'static str {
    if is_done {
        return "text-muted-foreground line-through decoration-foreground/30";
    }
    "text-foreground"
}

fn hint_of(kind: BlockKind) -> &'static str {
    match kind {
        BlockKind::Text => "Write something, or start with # - []",
        BlockKind::Heading => "Heading",
        BlockKind::Todo => "To do",
        BlockKind::Bullet => "List item",
    }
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

fn split_at_caret(store: Store, id: u32, event: &KeyboardEvent) {
    event.prevent_default();
    with_caret(event, move |caret| {
        let mut target = id;
        act(store, |notebook| target = notebook.split(id, caret));
        go_to(Some(target), Caret::Start);
    });
}

fn cross_edge(store: Store, id: u32, is_down: bool, event: &KeyboardEvent) {
    with_caret(event, move |caret| {
        let notebook = store.peek();
        let text = notebook.block(id).map(|block| block.text.clone());
        let length = text.unwrap_or_default().encode_utf16().count();
        let is_at_edge = match is_down {
            true => caret >= length,
            false => caret == 0,
        };
        if is_at_edge {
            go_to(notebook.neighbour(id, is_down), Caret::End);
        }
    });
}

fn press_key(store: Store, block: &Block, event: &KeyboardEvent) {
    hold_typing(event);
    if event.is_composing() {
        return;
    }
    let id = block.id;
    let modifiers = event.modifiers();
    let is_moving = modifiers.alt();
    let is_marking = has_command(event);
    match event.key() {
        Key::Enter if is_marking => act(store, |notebook| notebook.toggle_done(id)),
        Key::Enter if !modifiers.shift() => split_at_caret(store, id, event),
        Key::Backspace if block.text.is_empty() => {
            event.prevent_default();
            let mut target = None;
            act(store, |notebook| target = notebook.erase(id));
            go_to(target, Caret::End);
        }
        Key::ArrowUp if is_moving => carry(store, id, true),
        Key::ArrowDown if is_moving => carry(store, id, false),
        Key::ArrowUp => cross_edge(store, id, false, event),
        Key::ArrowDown => cross_edge(store, id, true, event),
        _ => {}
    }
}

#[component]
fn BlockMenu(store: Store, id: u32, kind: BlockKind) -> Element {
    let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                class: cn(&[
                    &trigger,
                    "text-muted-foreground size-6 rounded-md opacity-0 transition-opacity duration-150 group-focus-within/block:opacity-100 group-hover/block:opacity-100 aria-expanded:opacity-100 pointer-coarse:opacity-60",
                ]),
                aria_label: "Change this {kind_name_of(kind)} block",
                GripVerticalIcon { class: "size-3.5" }
            }
            DropdownMenuContent { class: "w-48",
                for choice in BLOCK_KINDS {
                    DropdownMenuItem {
                        key: "{kind_name_of(choice)}",
                        onclick: move |_| act(store, |notebook| notebook.change_kind(id, choice)),
                        {(kind_icon_of(choice))(IconProps::default())}
                        span { class: "flex-1", {kind_name_of(choice)} }
                        if choice == kind {
                            CheckIcon {}
                        }
                    }
                }
                DropdownMenuSeparator {}
                DropdownMenuItem { onclick: move |_| act(store, |notebook| notebook.move_block(id, true)),
                    ArrowUpIcon {}
                    "Move up"
                }
                DropdownMenuItem { onclick: move |_| act(store, |notebook| notebook.move_block(id, false)),
                    ArrowDownIcon {}
                    "Move down"
                }
                DropdownMenuSeparator {}
                DropdownMenuItem {
                    variant: DropdownMenuItemVariant::Destructive,
                    onclick: move |_| {
                        act(store, |notebook| {
                            notebook.remove_block(id);
                        });
                    },
                    TrashIcon {}
                    "Delete block"
                }
            }
        }
    }
}

#[component]
pub fn BlockRow(store: Store, block: Block, is_locked: bool) -> Element {
    let id = block.id;
    let kind = block.kind;
    let is_struck = block.is_done && kind == BlockKind::Todo;
    let text = block.text.clone();
    let press = move |event: KeyboardEvent| press_key(store, &block, &event);
    rsx! {
        li { class: "group/block -ms-7 flex items-start gap-1",
            span { class: cn(&["flex w-6 shrink-0", lead_place_of(kind)]),
                if !is_locked {
                    BlockMenu { store, id, kind }
                }
            }
            if kind == BlockKind::Todo {
                span { class: "flex h-7 shrink-0 items-center pe-1.5",
                    Checkbox {
                        checked: is_struck,
                        disabled: is_locked,
                        aria_label: "Mark as done: {text}",
                        on_checked_change: move |_: bool| act(store, |notebook| notebook.toggle_done(id)),
                    }
                }
            }
            if kind == BlockKind::Bullet {
                span { "aria-hidden": "true", class: "flex h-7 w-5 shrink-0 items-center justify-center",
                    span { class: "bg-foreground/60 size-1.5 rounded-full" }
                }
            }
            div { class: "grid min-w-0 flex-1",
                span { "aria-hidden": "true", class: cn(&[FIELD, "invisible", type_of(kind)]), "{text} " }
                textarea {
                    "data-block-field": "{id}",
                    rows: "1",
                    readonly: is_locked,
                    aria_label: kind_name_of(kind),
                    placeholder: hint_of(kind),
                    class: cn(&[
                        FIELD,
                        "placeholder:text-muted-foreground h-full w-full resize-none overflow-hidden bg-transparent outline-none transition-colors duration-150 not-focus:placeholder:text-transparent",
                        type_of(kind),
                        done_tone_of(is_struck),
                    ]),
                    value: "{text}",
                    oninput: move |event| act(store, |notebook| notebook.write(id, event.value())),
                    onkeydown: press,
                }
            }
        }
    }
}
