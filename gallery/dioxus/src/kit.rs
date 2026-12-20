//! The primitives of the catalogue in their groups, each with the demo that
//! shows it and the room its preview takes, as `app/kit/kit-groups.ts` and
//! `app/kit/kit-catalog.ts` list them in ndekoui, and the addresses of their
//! pages, as `app/kit/kit-paths.ts` gives them. A group shows on the
//! catalogue page once the registry has one of its primitives.

mod accordion_demo;
mod actions_demos;
mod alert_dialog_demo;
mod avatar_demo;
mod brand_tile_demo;
mod breadcrumb_demo;
mod calendar_demo;
mod calendar_rac_demo;
mod call_status_demo;
mod chat_chain_of_thought_demo;
mod chat_code_block_demo;
mod chat_feedback_bar_demo;
mod chat_file_upload_demo;
mod chat_image_demo;
mod chat_loader_demo;
mod chat_markdown_demo;
mod chat_message_demo;
mod chat_motion_demo;
mod chat_prompt_input_demo;
mod chat_prompt_suggestion_demo;
mod chat_reasoning_demo;
mod chat_response_stream_demo;
mod chat_scroll_button_demo;
mod chat_source_demo;
mod chat_steps_demo;
mod chat_system_message_demo;
mod chat_thinking_bar_demo;
mod chat_tool_demo;
mod checkbox_demo;
mod checkbox_tree_demo;
mod collapsible_demo;
mod combobox_demo;
mod command_demo;
mod company_mark_demo;
mod copy_button_demo;
mod data_display_demos;
mod datefield_rac_demo;
mod dialog_demo;
mod dropdown_menu_demo;
mod feedback_demos;
mod field_demo;
mod forms_demos;
mod hover_card_demo;
mod json_view_demo;
mod kit_group;
pub mod kit_item;
mod label_demo;
mod layout_demos;
mod layout_live;
mod letter_tile_demo;
mod level_bars_demo;
mod live_duration_demo;
mod live_region_demo;
mod mesh_tile_demo;
mod morph_button_demo;
mod navigation_menu_demo;
mod otp_field_demo;
pub mod page;
mod pagination_demo;
mod popover_demo;
mod progress_demo;
mod radio_group_demo;
mod replay_button_demo;
mod scroll_area_demo;
mod segments_demo;
mod select_demo;
mod select_native_demo;
mod selected_mark_demo;
mod settle_demo;
mod sheet_demo;
mod slider_demo;
mod sonner_demo;
mod spinner_demo;
mod status_orb_demo;
mod stepper_demo;
mod switch_demo;
mod table_demo;
mod tabs_demo;
mod timeline_demo;
mod toggle_demo;
mod toggle_group_demo;
mod tooltip_demo;
mod tree_demo;
mod wash_demo;

use dioxus::prelude::*;

use self::actions_demos::ButtonDemo;
use self::data_display_demos::{BadgeDemo, ChipDemo, KbdDemo};
use self::feedback_demos::SkeletonDemo;
use self::forms_demos::{InputDemo, TextareaDemo};
use self::layout_demos::{CardDemo, SeparatorDemo};
use self::layout_live::AnimatedSizeDemo;

/// Where a primitive's own page lives, as `kitFullPagePathOf` gives it.
pub const KIT_VIEW_PREFIX: &str = "/view/kit/";

/// How much room a primitive's preview takes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PreviewWidth {
    Compact,
    Wide,
    Full,
}

/// One primitive of the catalogue.
pub struct KitUnit {
    /// The registry item it shows.
    pub name: &'static str,
    /// The room its preview takes.
    pub width: PreviewWidth,
    /// Draws its demo.
    pub demo: fn() -> Element,
}

/// Units are told apart by the registry item they show.
impl PartialEq for KitUnit {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

/// A group of primitives, with a section of its own on the catalogue page.
pub struct KitGroup {
    /// Names the section, such as `actions`.
    pub id: &'static str,
    /// The section's heading.
    pub title: &'static str,
    /// The line under the heading.
    pub description: &'static str,
    /// Its primitives, in catalogue order.
    pub units: &'static [KitUnit],
}

/// Groups are told apart by the section they name.
impl PartialEq for KitGroup {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

/// Every primitive of ndekoui's catalogue, in catalogue order. A unit drawn
/// by `not_ported` has no Rust version yet, and the page shows no tile for
/// it, since the registry has no item of that name. Each field keeps a line
/// of its own, so units ported on separate branches merge cleanly.
#[rustfmt::skip]
pub const KIT_GROUPS: &[KitGroup] = &[
    KitGroup {
        id: "actions",
        title: "Actions",
        description: "Buttons, toggles and the menus they open.",
        units: &[
            KitUnit {
                name: "button",
                width: PreviewWidth::Full,
                demo: button_demo,
            },
            KitUnit {
                name: "toggle",
                width: PreviewWidth::Compact,
                demo: toggle_demo::render,
            },
            KitUnit {
                name: "toggle-group",
                width: PreviewWidth::Compact,
                demo: toggle_group_demo::render,
            },
            KitUnit {
                name: "dropdown-menu",
                width: PreviewWidth::Compact,
                demo: dropdown_menu_demo::render,
            },
        ],
    },
    KitGroup {
        id: "forms",
        title: "Forms",
        description: "Every way to type, pick and toggle a value, down to a date.",
        units: &[
            KitUnit {
                name: "label",
                width: PreviewWidth::Compact,
                demo: label_demo::render,
            },
            KitUnit {
                name: "input",
                width: PreviewWidth::Compact,
                demo: input_demo,
            },
            KitUnit {
                name: "textarea",
                width: PreviewWidth::Compact,
                demo: textarea_demo,
            },
            KitUnit {
                name: "field",
                width: PreviewWidth::Compact,
                demo: field_demo::render,
            },
            KitUnit {
                name: "select",
                width: PreviewWidth::Compact,
                demo: select_demo::render,
            },
            KitUnit {
                name: "select-native",
                width: PreviewWidth::Compact,
                demo: select_native_demo::render,
            },
            KitUnit {
                name: "combobox",
                width: PreviewWidth::Compact,
                demo: combobox_demo::render,
            },
            KitUnit {
                name: "checkbox",
                width: PreviewWidth::Compact,
                demo: checkbox_demo::render,
            },
            KitUnit {
                name: "checkbox-tree",
                width: PreviewWidth::Compact,
                demo: checkbox_tree_demo::render,
            },
            KitUnit {
                name: "radio-group",
                width: PreviewWidth::Compact,
                demo: radio_group_demo::render,
            },
            KitUnit {
                name: "switch",
                width: PreviewWidth::Compact,
                demo: switch_demo::render,
            },
            KitUnit {
                name: "slider",
                width: PreviewWidth::Compact,
                demo: slider_demo::render,
            },
            KitUnit {
                name: "otp-field",
                width: PreviewWidth::Compact,
                demo: otp_field_demo::render,
            },
            KitUnit {
                name: "datefield-rac",
                width: PreviewWidth::Compact,
                demo: datefield_rac_demo::render,
            },
            KitUnit {
                name: "datefield-rac",
                width: PreviewWidth::Compact,
                demo: not_ported,
            },
            KitUnit {
                name: "cropper",
                width: PreviewWidth::Compact,
                demo: not_ported,
            },
            KitUnit {
                name: "calendar",
                width: PreviewWidth::Full,
                demo: calendar_demo::render,
            },
            KitUnit {
                name: "calendar-rac",
                width: PreviewWidth::Full,
                demo: calendar_rac_demo::render,
            },
        ],
    },
    KitGroup {
        id: "overlays",
        title: "Overlays",
        description: "Layers that open above the page.",
        units: &[
            KitUnit {
                name: "tooltip",
                width: PreviewWidth::Compact,
                demo: tooltip_demo::render,
            },
            KitUnit {
                name: "popover",
                width: PreviewWidth::Compact,
                demo: popover_demo::render,
            },
            KitUnit {
                name: "hover-card",
                width: PreviewWidth::Compact,
                demo: hover_card_demo::render,
            },
            KitUnit {
                name: "dialog",
                width: PreviewWidth::Compact,
                demo: dialog_demo::render,
            },
            KitUnit {
                name: "alert-dialog",
                width: PreviewWidth::Compact,
                demo: alert_dialog_demo::render,
            },
            KitUnit {
                name: "sheet",
                width: PreviewWidth::Compact,
                demo: sheet_demo::render,
            },
            KitUnit {
                name: "command",
                width: PreviewWidth::Wide,
                demo: command_demo::render,
            },
        ],
    },
    KitGroup {
        id: "navigation",
        title: "Navigation",
        description: "Moving between pages, sections and steps.",
        units: &[
            KitUnit {
                name: "navigation-menu",
                width: PreviewWidth::Full,
                demo: navigation_menu_demo::render,
            },
            KitUnit {
                name: "stepper",
                width: PreviewWidth::Full,
                demo: stepper_demo::render,
            },
            KitUnit {
                name: "tabs",
                width: PreviewWidth::Wide,
                demo: tabs_demo::render,
            },
            KitUnit {
                name: "pagination",
                width: PreviewWidth::Wide,
                demo: pagination_demo::render,
            },
            KitUnit {
                name: "breadcrumb",
                width: PreviewWidth::Wide,
                demo: breadcrumb_demo::render,
            },
        ],
    },
    KitGroup {
        id: "data-display",
        title: "Data display",
        description: "Labels, people, lists, trees and tables.",
        units: &[
            KitUnit {
                name: "avatar",
                width: PreviewWidth::Compact,
                demo: avatar_demo::render,
            },
            KitUnit {
                name: "mesh-tile",
                width: PreviewWidth::Compact,
                demo: mesh_tile_demo::render,
            },
            KitUnit {
                name: "company-mark",
                width: PreviewWidth::Compact,
                demo: company_mark_demo::render,
            },
            KitUnit {
                name: "badge",
                width: PreviewWidth::Compact,
                demo: badge_demo,
            },
            KitUnit {
                name: "chip",
                width: PreviewWidth::Compact,
                demo: chip_demo,
            },
            KitUnit {
                name: "kbd",
                width: PreviewWidth::Compact,
                demo: kbd_demo,
            },
            KitUnit {
                name: "selected-mark",
                width: PreviewWidth::Compact,
                demo: selected_mark_demo::render,
            },
            KitUnit {
                name: "tree",
                width: PreviewWidth::Compact,
                demo: tree_demo::render,
            },
            KitUnit {
                name: "accordion",
                width: PreviewWidth::Wide,
                demo: accordion_demo::render,
            },
            KitUnit {
                name: "timeline",
                width: PreviewWidth::Wide,
                demo: timeline_demo::render,
            },
            KitUnit {
                name: "table",
                width: PreviewWidth::Full,
                demo: table_demo::render,
            },
        ],
    },
    KitGroup {
        id: "feedback",
        title: "Feedback",
        description: "What is loading, and what just happened.",
        units: &[
            KitUnit {
                name: "status-orb",
                width: PreviewWidth::Compact,
                demo: status_orb_demo::render,
            },
            KitUnit {
                name: "spinner",
                width: PreviewWidth::Compact,
                demo: spinner_demo::render,
            },
            KitUnit {
                name: "progress",
                width: PreviewWidth::Compact,
                demo: progress_demo::render,
            },
            KitUnit {
                name: "skeleton",
                width: PreviewWidth::Compact,
                demo: skeleton_demo,
            },
            KitUnit {
                name: "sonner",
                width: PreviewWidth::Compact,
                demo: sonner_demo::render,
            },
        ],
    },
    KitGroup {
        id: "layout",
        title: "Layout",
        description: "Surfaces, lines and panels that hold the rest.",
        units: &[
            KitUnit {
                name: "card",
                width: PreviewWidth::Compact,
                demo: card_demo,
            },
            KitUnit {
                name: "wash",
                width: PreviewWidth::Compact,
                demo: wash_demo::render,
            },
            KitUnit {
                name: "separator",
                width: PreviewWidth::Compact,
                demo: separator_demo,
            },
            KitUnit {
                name: "scroll-area",
                width: PreviewWidth::Compact,
                demo: scroll_area_demo::render,
            },
            KitUnit {
                name: "collapsible",
                width: PreviewWidth::Compact,
                demo: collapsible_demo::render,
            },
            KitUnit {
                name: "animated-size",
                width: PreviewWidth::Compact,
                demo: animated_size_demo,
            },
        ],
    },
    KitGroup {
        id: "chat",
        title: "Chat",
        description: "The pieces of an assistant conversation: messages, composer, reasoning and tools.",
        units: &[
            KitUnit {
                name: "chat-message",
                width: PreviewWidth::Wide,
                demo: chat_message_demo::render,
            },
            KitUnit {
                name: "chat-container",
                width: PreviewWidth::Wide,
                demo: not_ported,
            },
            KitUnit {
                name: "chat-prompt-input",
                width: PreviewWidth::Wide,
                demo: chat_prompt_input_demo::render,
            },
            KitUnit {
                name: "chat-response-stream",
                width: PreviewWidth::Wide,
                demo: chat_response_stream_demo::render,
            },
            KitUnit {
                name: "chat-markdown",
                width: PreviewWidth::Wide,
                demo: chat_markdown_demo::render,
            },
            KitUnit {
                name: "chat-code-block",
                width: PreviewWidth::Wide,
                demo: chat_code_block_demo::render,
            },
            KitUnit {
                name: "chat-tool",
                width: PreviewWidth::Wide,
                demo: chat_tool_demo::render,
            },
            KitUnit {
                name: "chat-system-message",
                width: PreviewWidth::Wide,
                demo: chat_system_message_demo::render,
            },
            KitUnit {
                name: "chat-motion",
                width: PreviewWidth::Compact,
                demo: chat_motion_demo::render,
            },
            KitUnit {
                name: "chat-loader",
                width: PreviewWidth::Compact,
                demo: chat_loader_demo::render,
            },
            KitUnit {
                name: "chat-thinking-bar",
                width: PreviewWidth::Compact,
                demo: chat_thinking_bar_demo::render,
            },
            KitUnit {
                name: "chat-reasoning",
                width: PreviewWidth::Compact,
                demo: chat_reasoning_demo::render,
            },
            KitUnit {
                name: "chat-chain-of-thought",
                width: PreviewWidth::Compact,
                demo: chat_chain_of_thought_demo::render,
            },
            KitUnit {
                name: "chat-steps",
                width: PreviewWidth::Compact,
                demo: chat_steps_demo::render,
            },
            KitUnit {
                name: "chat-source",
                width: PreviewWidth::Compact,
                demo: chat_source_demo::render,
            },
            KitUnit {
                name: "chat-image",
                width: PreviewWidth::Compact,
                demo: chat_image_demo::render,
            },
            KitUnit {
                name: "chat-file-upload",
                width: PreviewWidth::Compact,
                demo: chat_file_upload_demo::render,
            },
            KitUnit {
                name: "chat-prompt-suggestion",
                width: PreviewWidth::Compact,
                demo: chat_prompt_suggestion_demo::render,
            },
            KitUnit {
                name: "chat-feedback-bar",
                width: PreviewWidth::Compact,
                demo: chat_feedback_bar_demo::render,
            },
            KitUnit {
                name: "chat-scroll-button",
                width: PreviewWidth::Compact,
                demo: chat_scroll_button_demo::render,
            },
        ],
    },
    KitGroup {
        id: "ai",
        title: "AI",
        description: "The small pieces the AI views share: copying, a label that becomes its result, live time, segmented choices, JSON, the states of a call and the level of a voice.",
        units: &[
            KitUnit {
                name: "copy-button",
                width: PreviewWidth::Compact,
                demo: copy_button_demo::render,
            },
            KitUnit {
                name: "morph-button",
                width: PreviewWidth::Compact,
                demo: morph_button_demo::render,
            },
            KitUnit {
                name: "live-duration",
                width: PreviewWidth::Compact,
                demo: live_duration_demo::render,
            },
            KitUnit {
                name: "segments",
                width: PreviewWidth::Compact,
                demo: segments_demo::render,
            },
            KitUnit {
                name: "json-view",
                width: PreviewWidth::Compact,
                demo: json_view_demo::render,
            },
            KitUnit {
                name: "call-status",
                width: PreviewWidth::Compact,
                demo: call_status_demo::render,
            },
            KitUnit {
                name: "replay-button",
                width: PreviewWidth::Compact,
                demo: replay_button_demo::render,
            },
            KitUnit {
                name: "level-bars",
                width: PreviewWidth::Compact,
                demo: level_bars_demo::render,
            },
            KitUnit {
                name: "brand-tile",
                width: PreviewWidth::Compact,
                demo: brand_tile_demo::render,
            },
            KitUnit {
                name: "letter-tile",
                width: PreviewWidth::Compact,
                demo: letter_tile_demo::render,
            },
            KitUnit {
                name: "settle",
                width: PreviewWidth::Compact,
                demo: settle_demo::render,
            },
            KitUnit {
                name: "live-region",
                width: PreviewWidth::Compact,
                demo: live_region_demo::render,
            },
        ],
    },
];

/// The demo of a primitive with no Rust version yet: nothing.
fn not_ported() -> Element {
    rsx! {}
}

fn button_demo() -> Element {
    rsx! {
        ButtonDemo {}
    }
}

fn input_demo() -> Element {
    rsx! {
        InputDemo {}
    }
}

fn textarea_demo() -> Element {
    rsx! {
        TextareaDemo {}
    }
}

fn badge_demo() -> Element {
    rsx! {
        BadgeDemo {}
    }
}

fn chip_demo() -> Element {
    rsx! {
        ChipDemo {}
    }
}

fn kbd_demo() -> Element {
    rsx! {
        KbdDemo {}
    }
}

fn skeleton_demo() -> Element {
    rsx! {
        SkeletonDemo {}
    }
}

fn card_demo() -> Element {
    rsx! {
        CardDemo {}
    }
}

fn separator_demo() -> Element {
    rsx! {
        SeparatorDemo {}
    }
}

fn animated_size_demo() -> Element {
    rsx! {
        AnimatedSizeDemo {}
    }
}

/// The primitive called `name`, when the catalogue has a demo for it.
pub fn kit_unit_of(name: &str) -> Option<&'static KitUnit> {
    for group in KIT_GROUPS {
        let unit = group.units.iter().find(|unit| unit.name == name);
        if unit.is_some() {
            return unit;
        }
    }
    None
}

/// The address of a primitive's own page, as `kitFullPagePathOf` gives it.
pub fn kit_full_page_path_of(name: &str) -> String {
    format!("{KIT_VIEW_PREFIX}{name}")
}

/// Where the link back from a primitive's page points: its tile in the
/// catalogue, as `kitAnchorPathOf` gives it.
pub fn kit_anchor_path_of(name: &str) -> String {
    format!("/kit#{name}")
}
