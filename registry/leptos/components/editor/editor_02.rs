use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    Heading1Icon, Heading2Icon, ListChecksIcon, ListIcon, ListOrderedIcon, QuoteIcon, TypeIcon,
};

use crate::components::lib::recipes::MENU_ITEM;
use crate::components::ui::kbd::Kbd;

use super::parts::block_editor::{BlockEditor, BlockRows, use_block_editor};
use super::parts::blocks::{Block, BlockKind};
use super::parts::surface::{CARD, LAYER};

const MENU: &str =
    "top-full left-0 mt-1.5 flex max-h-80 w-64 max-w-full origin-top-left flex-col overflow-y-auto";

const GLYPH: &str = "bg-foreground/5 text-muted-foreground flex size-7 shrink-0 items-center justify-center rounded-md [&_svg]:size-4";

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

#[derive(Clone, Copy)]
struct SlashMenu {
    editor: BlockEditor,
    index: RwSignal<usize>,
    dismissed: RwSignal<Option<String>>,
}

impl SlashMenu {
    fn choices(&self) -> Option<Vec<BlockKind>> {
        let text = self.editor.active_block()?.text;
        let is_dismissed = self.dismissed.get().as_ref() == Some(&text);
        if is_dismissed {
            return None;
        }
        kinds_for(&text)
    }

    fn pick(&self, kind: BlockKind) {
        self.index.set(0);
        self.editor.replace_active("", kind);
    }

    fn dismiss(&self) {
        let text = self.editor.active_block().map(|block| block.text);
        self.dismissed.set(text);
    }

    fn press_key(&self, event: &ev::KeyboardEvent) -> bool {
        let Some(kinds) = untrack(|| self.choices()) else {
            return false;
        };
        let last = kinds.len().saturating_sub(1);
        let current = self.index.get_untracked().min(last);
        match event.key().as_str() {
            "ArrowDown" => self.index.set(stepped(current, kinds.len(), true)),
            "ArrowUp" => self.index.set(stepped(current, kinds.len(), false)),
            "Escape" => untrack(|| self.dismiss()),
            "Enter" | "Tab" => {
                let Some(kind) = kinds.get(current) else {
                    return false;
                };
                self.pick(*kind);
            }
            _ => {
                self.index.set(0);
                return false;
            }
        }
        true
    }
}

fn kind_icon_of(kind: BlockKind) -> AnyView {
    match kind {
        BlockKind::Text => view! { <TypeIcon /> }.into_any(),
        BlockKind::Heading => view! { <Heading1Icon /> }.into_any(),
        BlockKind::Subheading => view! { <Heading2Icon /> }.into_any(),
        BlockKind::Bullet => view! { <ListIcon /> }.into_any(),
        BlockKind::Number => view! { <ListOrderedIcon /> }.into_any(),
        BlockKind::Check => view! { <ListChecksIcon /> }.into_any(),
        BlockKind::Quote => view! { <QuoteIcon /> }.into_any(),
    }
}

fn option_view(menu: SlashMenu, position: usize, kind: BlockKind, last: usize) -> impl IntoView {
    let is_current = move || menu.index.get().min(last) == position;
    let press = move |event: ev::MouseEvent| {
        event.prevent_default();
        menu.pick(kind);
    };
    view! {
        <div
            role="option"
            aria-selected=move || is_current().to_string()
            class=cn(&[MENU_ITEM, "h-auto py-1"])
            data-highlighted=move || is_current().then_some("true")
            on:mouseenter=move |_| menu.index.set(position)
            on:mousedown=press
        >
            <span class=GLYPH>{kind_icon_of(kind)}</span>
            <span class="flex min-w-0 flex-col">
                <span class="truncate text-[13px]">{kind.label()}</span>
                <span class="text-muted-foreground truncate text-xs">{kind.hint()}</span>
            </span>
        </div>
    }
}

#[component]
fn MenuLayer(menu: SlashMenu) -> impl IntoView {
    let choices = Memo::new(move |_| menu.choices());
    let is_open = Memo::new(move |_| choices.with(Option::is_some));
    let kinds = Memo::new(move |_| choices.get().unwrap_or_default());
    let menu_class = StoredValue::new(cn(&[LAYER, MENU]));
    let options = move || {
        let kinds = kinds.get();
        let last = kinds.len().saturating_sub(1);
        let numbered = kinds.into_iter().enumerate();
        numbered
            .map(|(position, kind)| option_view(menu, position, kind, last))
            .collect_view()
    };
    view! {
        <Show when=move || is_open.get()>
            <div class=menu_class.get_value()>
                <Show when=move || kinds.with(Vec::is_empty)>
                    <p class="text-muted-foreground px-2 py-3 text-[13px]">
                        "No block has this name."
                    </p>
                </Show>
                <div role="listbox" aria-label="Turn the line into" class="flex flex-col">
                    {options}
                </div>
            </div>
        </Show>
    }
}

#[component]
pub fn Editor02() -> impl IntoView {
    let editor = use_block_editor(first_blocks);
    let menu = SlashMenu {
        editor,
        index: RwSignal::new(0),
        dismissed: RwSignal::new(None),
    };
    let section_class = cn(&[
        CARD,
        "flex min-h-[27rem] w-full max-w-lg flex-col gap-5 px-6 pt-6 pb-4",
    ]);
    view! {
        <section aria-label="Page with a slash menu" class=section_class>
            <BlockRows
                editor=editor
                label="Page text"
                on_key=move |event: ev::KeyboardEvent| menu.press_key(&event)
                layer=move || view! { <MenuLayer menu=menu /> }
            />
            <p class="text-muted-foreground mt-auto flex items-center gap-1.5 text-xs">
                <Kbd>"/"</Kbd>
                "opens the menu,"
                <Kbd>"Esc"</Kbd>
                "keeps the slash as text"
            </p>
        </section>
    }
}
