use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    Heading1Icon, Heading2Icon, Icon, IconProps, MinusIcon, PlusIcon, TextQuoteIcon, TypeIcon,
};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel, DropdownMenuItem,
    DropdownMenuTrigger,
};

struct BlockKind {
    title: &'static str,
    description: &'static str,
    icon: Icon,
}

const BLOCK_KINDS: &[BlockKind] = &[
    BlockKind {
        title: "Text",
        description: "Start writing with plain text",
        icon: TypeIcon,
    },
    BlockKind {
        title: "Quote",
        description: "Capture a quote",
        icon: TextQuoteIcon,
    },
    BlockKind {
        title: "Divider",
        description: "Visually divide blocks",
        icon: MinusIcon,
    },
    BlockKind {
        title: "Heading 1",
        description: "Big section heading",
        icon: Heading1Icon,
    },
    BlockKind {
        title: "Heading 2",
        description: "Medium section subheading",
        icon: Heading2Icon,
    },
];

fn block_of(block: &'static BlockKind) -> impl IntoView + use<> {
    let label = block.title;
    let glyph = (block.icon)(IconProps::builder().build());
    let text = block.title;
    let text_2 = block.description;
    view! {
        <DropdownMenuItem label=label class="h-auto py-1.5">
            <span
                class="keycap-3d flex size-8 shrink-0 items-center justify-center rounded-md"
                aria-hidden="true"
            >
                {glyph}
            </span>
            <span class="flex min-w-0 flex-col gap-0.5">
                <span class="font-medium">{text}</span>
                <span class="text-muted-foreground truncate text-xs">{text_2}</span>
            </span>
        </DropdownMenuItem>
    }
}

/// Block types on key cap tiles with a one line description.
#[component]
pub fn Dropdown14() -> impl IntoView {
    let block_kinds = move || {
        let block_kinds = BLOCK_KINDS.iter().map(block_of);
        block_kinds.collect_view()
    };
    let class = cn(&[&button_variants(ButtonVariant::Ghost, ButtonSize::Icon)]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=class attr:aria-label="Add block">
                <PlusIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-64">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Add block"</DropdownMenuGroupLabel>
                    {block_kinds}
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
