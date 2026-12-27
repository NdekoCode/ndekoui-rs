use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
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
use super::model::{BLOCK_KINDS, BlockKind, kind_name_of};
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

fn split_at_caret(store: Store, id: u32, event: &ev::KeyboardEvent) {
    event.prevent_default();
    with_caret(event, move |caret| {
        let mut target = id;
        act(store, |notebook| target = notebook.split(id, caret));
        go_to(Some(target), Caret::Start);
    });
}

fn cross_edge(store: Store, id: u32, is_down: bool, event: &ev::KeyboardEvent) {
    with_caret(event, move |caret| {
        let notebook = store.read_untracked();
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

fn press_key(store: Store, id: u32, event: &ev::KeyboardEvent) {
    hold_typing(event);
    if event.is_composing() {
        return;
    }
    let text = store.with_untracked(|notebook| notebook.block(id).map(|block| block.text.clone()));
    let is_empty = text.unwrap_or_default().is_empty();
    let is_moving = event.alt_key();
    let is_marking = has_command(event);
    match event.key().as_str() {
        "Enter" if is_marking => act(store, |notebook| notebook.toggle_done(id)),
        "Enter" if !event.shift_key() => split_at_caret(store, id, event),
        "Backspace" if is_empty => {
            event.prevent_default();
            let mut target = None;
            act(store, |notebook| target = notebook.erase(id));
            go_to(target, Caret::End);
        }
        "ArrowUp" if is_moving => carry(store, id, true),
        "ArrowDown" if is_moving => carry(store, id, false),
        "ArrowUp" => cross_edge(store, id, false, event),
        "ArrowDown" => cross_edge(store, id, true, event),
        _ => {}
    }
}

fn kind_item(
    store: Store,
    id: u32,
    kind: Memo<BlockKind>,
    choice: BlockKind,
) -> impl IntoView + use<> {
    let icon = kind_icon_of(choice);
    view! {
        <DropdownMenuItem on_click=move |_: ev::MouseEvent| {
            act(store, |notebook| notebook.change_kind(id, choice));
        }>
            {icon(IconProps::builder().build())}
            <span class="flex-1">{kind_name_of(choice)}</span>
            <Show when=move || kind.get() == choice>
                <CheckIcon />
            </Show>
        </DropdownMenuItem>
    }
}

#[component]
fn BlockMenu(store: Store, id: u32, kind: Memo<BlockKind>) -> impl IntoView {
    let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[
        &trigger,
        "text-muted-foreground size-6 rounded-md opacity-0 transition-opacity duration-150 group-focus-within/block:opacity-100 group-hover/block:opacity-100 aria-expanded:opacity-100 pointer-coarse:opacity-60",
    ]);
    let trigger_label = move || format!("Change this {} block", kind_name_of(kind.get()));
    let choices = move || {
        let choices = BLOCK_KINDS.into_iter();
        let choices = choices.map(move |choice| kind_item(store, id, kind, choice));
        choices.collect_view()
    };
    let move_up = move |_: ev::MouseEvent| act(store, |notebook| notebook.move_block(id, true));
    let move_down = move |_: ev::MouseEvent| act(store, |notebook| notebook.move_block(id, false));
    let remove = move |_: ev::MouseEvent| {
        act(store, |notebook| {
            notebook.remove_block(id);
        });
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class attr:aria-label=trigger_label>
                <GripVerticalIcon class="size-3.5" />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-48">
                {choices}
                <DropdownMenuSeparator />
                <DropdownMenuItem on_click=move_up>
                    <ArrowUpIcon />
                    "Move up"
                </DropdownMenuItem>
                <DropdownMenuItem on_click=move_down>
                    <ArrowDownIcon />
                    "Move down"
                </DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=DropdownMenuItemVariant::Destructive on_click=remove>
                    <TrashIcon />
                    "Delete block"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
pub fn BlockRow(store: Store, id: u32, #[prop(into)] is_locked: Signal<bool>) -> impl IntoView {
    let block = Memo::new(move |_| store.with(|notebook| notebook.block(id).cloned()));
    let kind = Memo::new(move |_| {
        let kind = block.with(|block| block.as_ref().map(|block| block.kind));
        kind.unwrap_or(BlockKind::Text)
    });
    let text = Memo::new(move |_| {
        let text = block.with(|block| block.as_ref().map(|block| block.text.clone()));
        text.unwrap_or_default()
    });
    let is_struck = Memo::new(move |_| {
        let is_done = block.with(|block| block.as_ref().is_some_and(|block| block.is_done));
        is_done && kind.get() == BlockKind::Todo
    });
    let field_class = move || {
        cn(&[
            FIELD,
            "placeholder:text-muted-foreground h-full w-full resize-none overflow-hidden bg-transparent outline-none transition-colors duration-150 not-focus:placeholder:text-transparent",
            type_of(kind.get()),
            done_tone_of(is_struck.get()),
        ])
    };
    let write = move |event: ev::Event| {
        let text = event_target_value(&event);
        act(store, |notebook| notebook.write(id, text));
    };
    view! {
        <li class="group/block -ms-7 flex items-start gap-1">
            <span class=move || cn(&["flex w-6 shrink-0", lead_place_of(kind.get())])>
                <Show when=move || !is_locked.get()>
                    <BlockMenu store=store id=id kind=kind />
                </Show>
            </span>
            <Show when=move || kind.get() == BlockKind::Todo>
                <span class="flex h-7 shrink-0 items-center pe-1.5">
                    <Checkbox
                        checked=is_struck
                        disabled=is_locked
                        attr:aria-label=move || format!("Mark as done: {}", text.get())
                        on_checked_change=move |_: bool| {
                            act(store, |notebook| notebook.toggle_done(id));
                        }
                    />
                </span>
            </Show>
            <Show when=move || kind.get() == BlockKind::Bullet>
                <span aria-hidden="true" class="flex h-7 w-5 shrink-0 items-center justify-center">
                    <span class="bg-foreground/60 size-1.5 rounded-full"></span>
                </span>
            </Show>
            <div class="grid min-w-0 flex-1">
                <span
                    aria-hidden="true"
                    class=move || cn(&[FIELD, "invisible", type_of(kind.get())])
                >
                    {move || text.get()}
                    " "
                </span>
                <textarea
                    data-block-field=id.to_string()
                    rows="1"
                    readonly=move || is_locked.get()
                    aria-label=move || kind_name_of(kind.get())
                    placeholder=move || hint_of(kind.get())
                    class=field_class
                    prop:value=move || text.get()
                    on:input=write
                    on:keydown=move |event| press_key(store, id, &event)
                ></textarea>
            </div>
        </li>
    }
}
