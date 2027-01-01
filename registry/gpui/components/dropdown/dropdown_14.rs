use ndekoui_gpui::icons::{
    Heading1Icon, Heading2Icon, Icon, MinusIcon, PlusIcon, TextQuoteIcon, TypeIcon,
};
use ndekoui_gpui::prelude::*;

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

pub struct Dropdown14 {
    key: Key,
}

component!(Dropdown14);
ndekoui_gpui::default_new!(Dropdown14);

#[allow(dead_code)]
impl Dropdown14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dropdown14 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(look)
                    .aria_label("Add block")
                    .child(PlusIcon::new()),
            )
            .child(
                DropdownMenuContent::new().look(Look::new().w_64()).child(
                    DropdownMenuGroup::new()
                        .child(DropdownMenuGroupLabel::new().child("Add block"))
                        .children(BLOCK_KINDS.iter().map(|block| {
                            DropdownMenuItem::new()
                                .key(block.title)
                                .look(Look::new().h_auto().py_1p5())
                                .label(block.title)
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .keycap_3d()
                                                .flex()
                                                .size_8()
                                                .flex_shrink_0()
                                                .items_center()
                                                .justify_center()
                                                .rounded(theme().radius_md),
                                        )
                                        .data("aria-hidden", true)
                                        .child((block.icon).draw().into_any_element()),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                                        .child(
                                            div()
                                                .look(Look::new().font_weight(FontWeight::MEDIUM))
                                                .child(block.title),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .truncate()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(block.description),
                                        ),
                                )
                        })),
                ),
            )
    }
}
