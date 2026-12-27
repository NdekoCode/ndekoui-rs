use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    Heading1Icon, Heading2Icon, ListChecksIcon, ListIcon, ListOrderedIcon, QuoteIcon, TypeIcon,
};

use crate::components::recipes::MENU_ITEM;
use crate::components::kbd::Kbd;

use self::parts::block_editor::{BlockEditor, BlockRows, use_block_editor};
use self::parts::blocks::{Block, BlockKind};
use self::parts::surface::{CARD, LAYER};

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
        let mut index = self.index;
        index.set(0);
        self.editor.replace_active("", kind);
    }

    fn dismiss(&self) {
        let mut dismissed = self.dismissed;
        dismissed.set(self.editor.active_block().map(|block| block.text));
    }

    fn press_key(&self, event: &KeyboardEvent) -> bool {
        let Some(kinds) = self.choices() else {
            return false;
        };
        let mut index = self.index;
        let current = index().min(kinds.len().saturating_sub(1));
        match event.key() {
            Key::ArrowDown => index.set(stepped(current, kinds.len(), true)),
            Key::ArrowUp => index.set(stepped(current, kinds.len(), false)),
            Key::Escape => self.dismiss(),
            Key::Enter | Key::Tab => {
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

fn kind_icon_of(kind: BlockKind) -> Element {
    match kind {
        BlockKind::Text => rsx! { TypeIcon {} },
        BlockKind::Heading => rsx! { Heading1Icon {} },
        BlockKind::Subheading => rsx! { Heading2Icon {} },
        BlockKind::Bullet => rsx! { ListIcon {} },
        BlockKind::Number => rsx! { ListOrderedIcon {} },
        BlockKind::Check => rsx! { ListChecksIcon {} },
        BlockKind::Quote => rsx! { QuoteIcon {} },
    }
}

#[component]
fn MenuLayer(menu: SlashMenu) -> Element {
    let Some(kinds) = menu.choices() else {
        return rsx! {};
    };
    let mut index = menu.index;
    let current = index().min(kinds.len().saturating_sub(1));
    rsx! {
        div { class: cn(&[LAYER, MENU]),
            if kinds.is_empty() {
                p { class: "text-muted-foreground px-2 py-3 text-[13px]", "No block has this name." }
            }
            div { role: "listbox", aria_label: "Turn the line into", class: "flex flex-col",
                for (position, kind) in kinds.into_iter().enumerate() {
                    div {
                        key: "{kind.label()}",
                        role: "option",
                        aria_selected: "{position == current}",
                        class: cn(&[MENU_ITEM, "h-auto py-1"]),
                        "data-highlighted": (position == current).then_some("true"),
                        onmouseenter: move |_| index.set(position),
                        onmousedown: move |event| {
                            event.prevent_default();
                            menu.pick(kind);
                        },
                        span { class: GLYPH, {kind_icon_of(kind)} }
                        span { class: "flex min-w-0 flex-col",
                            span { class: "truncate text-[13px]", {kind.label()} }
                            span { class: "text-muted-foreground truncate text-xs", {kind.hint()} }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Editor02() -> Element {
    let editor = use_block_editor(first_blocks);
    let menu = SlashMenu {
        editor,
        index: use_signal(|| 0),
        dismissed: use_signal(|| None),
    };
    rsx! {
        section { aria_label: "Page with a slash menu", class: cn(&[CARD, "flex min-h-[27rem] w-full max-w-lg flex-col gap-5 px-6 pt-6 pb-4"]),
            BlockRows {
                editor,
                label: "Page text",
                on_key: move |event: KeyboardEvent| menu.press_key(&event),
                layer: rsx! {
                    MenuLayer { menu }
                },
            }
            p { class: "text-muted-foreground mt-auto flex items-center gap-1.5 text-xs",
                Kbd { "/" }
                "opens the menu,"
                Kbd { "Esc" }
                "keeps the slash as text"
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
