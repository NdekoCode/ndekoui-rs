use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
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

/// Block types on key cap tiles with a one line description.
#[component]
pub fn Dropdown14() -> Element {
    let class = cn(&[&button_variants(ButtonVariant::Ghost, ButtonSize::Icon)]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class, aria_label: "Add block", PlusIcon {
            } }
            DropdownMenuContent { class: "w-64",
                DropdownMenuGroup {
                    DropdownMenuGroupLabel { "Add block" }
                    for block in BLOCK_KINDS.iter() {
                        DropdownMenuItem {
                            key: "{block.title}",
                            label: "{block.title}",
                            class: "h-auto py-1.5",
                            span {
                                class: "keycap-3d flex size-8 shrink-0 items-center justify-center rounded-md",
                                aria_hidden: "true",
                                {(block.icon)(IconProps::default())}
                            }
                            span { class: "flex min-w-0 flex-col gap-0.5",
                                span { class: "font-medium", "{block.title}" }
                                span { class: "text-muted-foreground truncate text-xs",
                                    "{block.description}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
