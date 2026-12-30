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
mod chat_container_demo;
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
mod cropper_demo;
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
mod kit_group_nav;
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
mod timer_ring_demo;
mod toggle_demo;
mod toggle_group_demo;
mod tooltip_demo;
mod tree_demo;
mod wash_demo;

use dioxus::prelude::*;
use wasm_split_helpers::{SplitLoaderError, wasm_split};

use self::actions_demos::ButtonDemo;
use self::data_display_demos::{BadgeDemo, ChipDemo, KbdDemo};
use self::feedback_demos::SkeletonDemo;
use self::forms_demos::{InputDemo, TextareaDemo};
use self::layout_demos::{CardDemo, SeparatorDemo};
use self::layout_live::AnimatedSizeDemo;
use crate::lazy_demo::{Demo, lazy_demo};

pub const KIT_VIEW_PREFIX: &str = "/view/kit/";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PreviewWidth {
    Compact,
    Wide,
    Full,
}

pub struct KitUnit {
    pub name: &'static str,
    pub width: PreviewWidth,
    pub demo: fn() -> Element,
}

impl PartialEq for KitUnit {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

pub struct KitGroup {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub units: &'static [KitUnit],
}

impl PartialEq for KitGroup {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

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
                demo: kit_button,
            },
            KitUnit {
                name: "toggle",
                width: PreviewWidth::Compact,
                demo: kit_toggle,
            },
            KitUnit {
                name: "toggle-group",
                width: PreviewWidth::Compact,
                demo: kit_toggle_group,
            },
            KitUnit {
                name: "dropdown-menu",
                width: PreviewWidth::Compact,
                demo: kit_dropdown_menu,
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
                demo: kit_label,
            },
            KitUnit {
                name: "input",
                width: PreviewWidth::Compact,
                demo: kit_input,
            },
            KitUnit {
                name: "textarea",
                width: PreviewWidth::Compact,
                demo: kit_textarea,
            },
            KitUnit {
                name: "field",
                width: PreviewWidth::Compact,
                demo: kit_field,
            },
            KitUnit {
                name: "select",
                width: PreviewWidth::Compact,
                demo: kit_select,
            },
            KitUnit {
                name: "select-native",
                width: PreviewWidth::Compact,
                demo: kit_select_native,
            },
            KitUnit {
                name: "combobox",
                width: PreviewWidth::Compact,
                demo: kit_combobox,
            },
            KitUnit {
                name: "checkbox",
                width: PreviewWidth::Compact,
                demo: kit_checkbox,
            },
            KitUnit {
                name: "checkbox-tree",
                width: PreviewWidth::Compact,
                demo: kit_checkbox_tree,
            },
            KitUnit {
                name: "radio-group",
                width: PreviewWidth::Compact,
                demo: kit_radio_group,
            },
            KitUnit {
                name: "switch",
                width: PreviewWidth::Compact,
                demo: kit_switch,
            },
            KitUnit {
                name: "slider",
                width: PreviewWidth::Compact,
                demo: kit_slider,
            },
            KitUnit {
                name: "otp-field",
                width: PreviewWidth::Compact,
                demo: kit_otp_field,
            },
            KitUnit {
                name: "datefield-rac",
                width: PreviewWidth::Compact,
                demo: kit_datefield_rac,
            },
            KitUnit {
                name: "cropper",
                width: PreviewWidth::Compact,
                demo: kit_cropper,
            },
            KitUnit {
                name: "calendar",
                width: PreviewWidth::Full,
                demo: kit_calendar,
            },
            KitUnit {
                name: "calendar-rac",
                width: PreviewWidth::Full,
                demo: kit_calendar_rac,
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
                demo: kit_tooltip,
            },
            KitUnit {
                name: "popover",
                width: PreviewWidth::Compact,
                demo: kit_popover,
            },
            KitUnit {
                name: "hover-card",
                width: PreviewWidth::Compact,
                demo: kit_hover_card,
            },
            KitUnit {
                name: "dialog",
                width: PreviewWidth::Compact,
                demo: kit_dialog,
            },
            KitUnit {
                name: "alert-dialog",
                width: PreviewWidth::Compact,
                demo: kit_alert_dialog,
            },
            KitUnit {
                name: "sheet",
                width: PreviewWidth::Compact,
                demo: kit_sheet,
            },
            KitUnit {
                name: "command",
                width: PreviewWidth::Wide,
                demo: kit_command,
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
                demo: kit_navigation_menu,
            },
            KitUnit {
                name: "stepper",
                width: PreviewWidth::Full,
                demo: kit_stepper,
            },
            KitUnit {
                name: "tabs",
                width: PreviewWidth::Wide,
                demo: kit_tabs,
            },
            KitUnit {
                name: "pagination",
                width: PreviewWidth::Wide,
                demo: kit_pagination,
            },
            KitUnit {
                name: "breadcrumb",
                width: PreviewWidth::Wide,
                demo: kit_breadcrumb,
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
                demo: kit_avatar,
            },
            KitUnit {
                name: "mesh-tile",
                width: PreviewWidth::Compact,
                demo: kit_mesh_tile,
            },
            KitUnit {
                name: "company-mark",
                width: PreviewWidth::Compact,
                demo: kit_company_mark,
            },
            KitUnit {
                name: "badge",
                width: PreviewWidth::Compact,
                demo: kit_badge,
            },
            KitUnit {
                name: "chip",
                width: PreviewWidth::Compact,
                demo: kit_chip,
            },
            KitUnit {
                name: "kbd",
                width: PreviewWidth::Compact,
                demo: kit_kbd,
            },
            KitUnit {
                name: "selected-mark",
                width: PreviewWidth::Compact,
                demo: kit_selected_mark,
            },
            KitUnit {
                name: "tree",
                width: PreviewWidth::Compact,
                demo: kit_tree,
            },
            KitUnit {
                name: "accordion",
                width: PreviewWidth::Wide,
                demo: kit_accordion,
            },
            KitUnit {
                name: "timeline",
                width: PreviewWidth::Wide,
                demo: kit_timeline,
            },
            KitUnit {
                name: "table",
                width: PreviewWidth::Full,
                demo: kit_table,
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
                demo: kit_status_orb,
            },
            KitUnit {
                name: "spinner",
                width: PreviewWidth::Compact,
                demo: kit_spinner,
            },
            KitUnit {
                name: "progress",
                width: PreviewWidth::Compact,
                demo: kit_progress,
            },
            KitUnit {
                name: "skeleton",
                width: PreviewWidth::Compact,
                demo: kit_skeleton,
            },
            KitUnit {
                name: "sonner",
                width: PreviewWidth::Compact,
                demo: kit_sonner,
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
                demo: kit_card,
            },
            KitUnit {
                name: "wash",
                width: PreviewWidth::Compact,
                demo: kit_wash,
            },
            KitUnit {
                name: "separator",
                width: PreviewWidth::Compact,
                demo: kit_separator,
            },
            KitUnit {
                name: "scroll-area",
                width: PreviewWidth::Compact,
                demo: kit_scroll_area,
            },
            KitUnit {
                name: "collapsible",
                width: PreviewWidth::Compact,
                demo: kit_collapsible,
            },
            KitUnit {
                name: "animated-size",
                width: PreviewWidth::Compact,
                demo: kit_animated_size,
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
                demo: kit_chat_message,
            },
            KitUnit {
                name: "chat-container",
                width: PreviewWidth::Wide,
                demo: kit_chat_container,
            },
            KitUnit {
                name: "chat-prompt-input",
                width: PreviewWidth::Wide,
                demo: kit_chat_prompt_input,
            },
            KitUnit {
                name: "chat-response-stream",
                width: PreviewWidth::Wide,
                demo: kit_chat_response_stream,
            },
            KitUnit {
                name: "chat-markdown",
                width: PreviewWidth::Wide,
                demo: kit_chat_markdown,
            },
            KitUnit {
                name: "chat-code-block",
                width: PreviewWidth::Wide,
                demo: kit_chat_code_block,
            },
            KitUnit {
                name: "chat-tool",
                width: PreviewWidth::Wide,
                demo: kit_chat_tool,
            },
            KitUnit {
                name: "chat-system-message",
                width: PreviewWidth::Wide,
                demo: kit_chat_system_message,
            },
            KitUnit {
                name: "chat-motion",
                width: PreviewWidth::Compact,
                demo: kit_chat_motion,
            },
            KitUnit {
                name: "chat-loader",
                width: PreviewWidth::Compact,
                demo: kit_chat_loader,
            },
            KitUnit {
                name: "chat-thinking-bar",
                width: PreviewWidth::Compact,
                demo: kit_chat_thinking_bar,
            },
            KitUnit {
                name: "chat-reasoning",
                width: PreviewWidth::Compact,
                demo: kit_chat_reasoning,
            },
            KitUnit {
                name: "chat-chain-of-thought",
                width: PreviewWidth::Compact,
                demo: kit_chat_chain_of_thought,
            },
            KitUnit {
                name: "chat-steps",
                width: PreviewWidth::Compact,
                demo: kit_chat_steps,
            },
            KitUnit {
                name: "chat-source",
                width: PreviewWidth::Compact,
                demo: kit_chat_source,
            },
            KitUnit {
                name: "chat-image",
                width: PreviewWidth::Compact,
                demo: kit_chat_image,
            },
            KitUnit {
                name: "chat-file-upload",
                width: PreviewWidth::Compact,
                demo: kit_chat_file_upload,
            },
            KitUnit {
                name: "chat-prompt-suggestion",
                width: PreviewWidth::Compact,
                demo: kit_chat_prompt_suggestion,
            },
            KitUnit {
                name: "chat-feedback-bar",
                width: PreviewWidth::Compact,
                demo: kit_chat_feedback_bar,
            },
            KitUnit {
                name: "chat-scroll-button",
                width: PreviewWidth::Compact,
                demo: kit_chat_scroll_button,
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
                demo: kit_copy_button,
            },
            KitUnit {
                name: "morph-button",
                width: PreviewWidth::Compact,
                demo: kit_morph_button,
            },
            KitUnit {
                name: "live-duration",
                width: PreviewWidth::Compact,
                demo: kit_live_duration,
            },
            KitUnit {
                name: "segments",
                width: PreviewWidth::Compact,
                demo: kit_segments,
            },
            KitUnit {
                name: "json-view",
                width: PreviewWidth::Compact,
                demo: kit_json_view,
            },
            KitUnit {
                name: "call-status",
                width: PreviewWidth::Compact,
                demo: kit_call_status,
            },
            KitUnit {
                name: "replay-button",
                width: PreviewWidth::Compact,
                demo: kit_replay_button,
            },
            KitUnit {
                name: "timer-ring",
                width: PreviewWidth::Compact,
                demo: kit_timer_ring,
            },
            KitUnit {
                name: "level-bars",
                width: PreviewWidth::Compact,
                demo: kit_level_bars,
            },
            KitUnit {
                name: "brand-tile",
                width: PreviewWidth::Compact,
                demo: kit_brand_tile,
            },
            KitUnit {
                name: "letter-tile",
                width: PreviewWidth::Compact,
                demo: kit_letter_tile,
            },
            KitUnit {
                name: "settle",
                width: PreviewWidth::Compact,
                demo: kit_settle,
            },
            KitUnit {
                name: "live-region",
                width: PreviewWidth::Compact,
                demo: kit_live_region,
            },
        ],
    },
];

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

pub fn kit_unit_of(name: &str) -> Option<&'static KitUnit> {
    for group in KIT_GROUPS {
        let unit = group.units.iter().find(|unit| unit.name == name);
        if unit.is_some() {
            return unit;
        }
    }
    None
}

pub fn kit_full_page_path_of(name: &str) -> String {
    format!("{KIT_VIEW_PREFIX}{name}")
}

pub fn kit_anchor_path_of(name: &str) -> String {
    format!("/kit#{name}")
}

fn kit_button() -> Element {
    lazy_demo(|| Box::pin(kit_button_part()))
}

#[wasm_split(kit_button, fallible)]
fn kit_button_part() -> Result<Demo, SplitLoaderError> {
    Ok(button_demo)
}

fn kit_toggle() -> Element {
    lazy_demo(|| Box::pin(kit_toggle_part()))
}

#[wasm_split(kit_toggle, fallible)]
fn kit_toggle_part() -> Result<Demo, SplitLoaderError> {
    Ok(toggle_demo::render)
}

fn kit_toggle_group() -> Element {
    lazy_demo(|| Box::pin(kit_toggle_group_part()))
}

#[wasm_split(kit_toggle_group, fallible)]
fn kit_toggle_group_part() -> Result<Demo, SplitLoaderError> {
    Ok(toggle_group_demo::render)
}

fn kit_dropdown_menu() -> Element {
    lazy_demo(|| Box::pin(kit_dropdown_menu_part()))
}

#[wasm_split(kit_dropdown_menu, fallible)]
fn kit_dropdown_menu_part() -> Result<Demo, SplitLoaderError> {
    Ok(dropdown_menu_demo::render)
}

fn kit_label() -> Element {
    lazy_demo(|| Box::pin(kit_label_part()))
}

#[wasm_split(kit_label, fallible)]
fn kit_label_part() -> Result<Demo, SplitLoaderError> {
    Ok(label_demo::render)
}

fn kit_input() -> Element {
    lazy_demo(|| Box::pin(kit_input_part()))
}

#[wasm_split(kit_input, fallible)]
fn kit_input_part() -> Result<Demo, SplitLoaderError> {
    Ok(input_demo)
}

fn kit_textarea() -> Element {
    lazy_demo(|| Box::pin(kit_textarea_part()))
}

#[wasm_split(kit_textarea, fallible)]
fn kit_textarea_part() -> Result<Demo, SplitLoaderError> {
    Ok(textarea_demo)
}

fn kit_field() -> Element {
    lazy_demo(|| Box::pin(kit_field_part()))
}

#[wasm_split(kit_field, fallible)]
fn kit_field_part() -> Result<Demo, SplitLoaderError> {
    Ok(field_demo::render)
}

fn kit_select() -> Element {
    lazy_demo(|| Box::pin(kit_select_part()))
}

#[wasm_split(kit_select, fallible)]
fn kit_select_part() -> Result<Demo, SplitLoaderError> {
    Ok(select_demo::render)
}

fn kit_select_native() -> Element {
    lazy_demo(|| Box::pin(kit_select_native_part()))
}

#[wasm_split(kit_select_native, fallible)]
fn kit_select_native_part() -> Result<Demo, SplitLoaderError> {
    Ok(select_native_demo::render)
}

fn kit_combobox() -> Element {
    lazy_demo(|| Box::pin(kit_combobox_part()))
}

#[wasm_split(kit_combobox, fallible)]
fn kit_combobox_part() -> Result<Demo, SplitLoaderError> {
    Ok(combobox_demo::render)
}

fn kit_checkbox() -> Element {
    lazy_demo(|| Box::pin(kit_checkbox_part()))
}

#[wasm_split(kit_checkbox, fallible)]
fn kit_checkbox_part() -> Result<Demo, SplitLoaderError> {
    Ok(checkbox_demo::render)
}

fn kit_checkbox_tree() -> Element {
    lazy_demo(|| Box::pin(kit_checkbox_tree_part()))
}

#[wasm_split(kit_checkbox_tree, fallible)]
fn kit_checkbox_tree_part() -> Result<Demo, SplitLoaderError> {
    Ok(checkbox_tree_demo::render)
}

fn kit_radio_group() -> Element {
    lazy_demo(|| Box::pin(kit_radio_group_part()))
}

#[wasm_split(kit_radio_group, fallible)]
fn kit_radio_group_part() -> Result<Demo, SplitLoaderError> {
    Ok(radio_group_demo::render)
}

fn kit_switch() -> Element {
    lazy_demo(|| Box::pin(kit_switch_part()))
}

#[wasm_split(kit_switch, fallible)]
fn kit_switch_part() -> Result<Demo, SplitLoaderError> {
    Ok(switch_demo::render)
}

fn kit_slider() -> Element {
    lazy_demo(|| Box::pin(kit_slider_part()))
}

#[wasm_split(kit_slider, fallible)]
fn kit_slider_part() -> Result<Demo, SplitLoaderError> {
    Ok(slider_demo::render)
}

fn kit_otp_field() -> Element {
    lazy_demo(|| Box::pin(kit_otp_field_part()))
}

#[wasm_split(kit_otp_field, fallible)]
fn kit_otp_field_part() -> Result<Demo, SplitLoaderError> {
    Ok(otp_field_demo::render)
}

fn kit_datefield_rac() -> Element {
    lazy_demo(|| Box::pin(kit_datefield_rac_part()))
}

#[wasm_split(kit_datefield_rac, fallible)]
fn kit_datefield_rac_part() -> Result<Demo, SplitLoaderError> {
    Ok(datefield_rac_demo::render)
}

fn kit_cropper() -> Element {
    lazy_demo(|| Box::pin(kit_cropper_part()))
}

#[wasm_split(kit_cropper, fallible)]
fn kit_cropper_part() -> Result<Demo, SplitLoaderError> {
    Ok(cropper_demo::render)
}

fn kit_calendar() -> Element {
    lazy_demo(|| Box::pin(kit_calendar_part()))
}

#[wasm_split(kit_calendar, fallible)]
fn kit_calendar_part() -> Result<Demo, SplitLoaderError> {
    Ok(calendar_demo::render)
}

fn kit_calendar_rac() -> Element {
    lazy_demo(|| Box::pin(kit_calendar_rac_part()))
}

#[wasm_split(kit_calendar_rac, fallible)]
fn kit_calendar_rac_part() -> Result<Demo, SplitLoaderError> {
    Ok(calendar_rac_demo::render)
}

fn kit_tooltip() -> Element {
    lazy_demo(|| Box::pin(kit_tooltip_part()))
}

#[wasm_split(kit_tooltip, fallible)]
fn kit_tooltip_part() -> Result<Demo, SplitLoaderError> {
    Ok(tooltip_demo::render)
}

fn kit_popover() -> Element {
    lazy_demo(|| Box::pin(kit_popover_part()))
}

#[wasm_split(kit_popover, fallible)]
fn kit_popover_part() -> Result<Demo, SplitLoaderError> {
    Ok(popover_demo::render)
}

fn kit_hover_card() -> Element {
    lazy_demo(|| Box::pin(kit_hover_card_part()))
}

#[wasm_split(kit_hover_card, fallible)]
fn kit_hover_card_part() -> Result<Demo, SplitLoaderError> {
    Ok(hover_card_demo::render)
}

fn kit_dialog() -> Element {
    lazy_demo(|| Box::pin(kit_dialog_part()))
}

#[wasm_split(kit_dialog, fallible)]
fn kit_dialog_part() -> Result<Demo, SplitLoaderError> {
    Ok(dialog_demo::render)
}

fn kit_alert_dialog() -> Element {
    lazy_demo(|| Box::pin(kit_alert_dialog_part()))
}

#[wasm_split(kit_alert_dialog, fallible)]
fn kit_alert_dialog_part() -> Result<Demo, SplitLoaderError> {
    Ok(alert_dialog_demo::render)
}

fn kit_sheet() -> Element {
    lazy_demo(|| Box::pin(kit_sheet_part()))
}

#[wasm_split(kit_sheet, fallible)]
fn kit_sheet_part() -> Result<Demo, SplitLoaderError> {
    Ok(sheet_demo::render)
}

fn kit_command() -> Element {
    lazy_demo(|| Box::pin(kit_command_part()))
}

#[wasm_split(kit_command, fallible)]
fn kit_command_part() -> Result<Demo, SplitLoaderError> {
    Ok(command_demo::render)
}

fn kit_navigation_menu() -> Element {
    lazy_demo(|| Box::pin(kit_navigation_menu_part()))
}

#[wasm_split(kit_navigation_menu, fallible)]
fn kit_navigation_menu_part() -> Result<Demo, SplitLoaderError> {
    Ok(navigation_menu_demo::render)
}

fn kit_stepper() -> Element {
    lazy_demo(|| Box::pin(kit_stepper_part()))
}

#[wasm_split(kit_stepper, fallible)]
fn kit_stepper_part() -> Result<Demo, SplitLoaderError> {
    Ok(stepper_demo::render)
}

fn kit_tabs() -> Element {
    lazy_demo(|| Box::pin(kit_tabs_part()))
}

#[wasm_split(kit_tabs, fallible)]
fn kit_tabs_part() -> Result<Demo, SplitLoaderError> {
    Ok(tabs_demo::render)
}

fn kit_pagination() -> Element {
    lazy_demo(|| Box::pin(kit_pagination_part()))
}

#[wasm_split(kit_pagination, fallible)]
fn kit_pagination_part() -> Result<Demo, SplitLoaderError> {
    Ok(pagination_demo::render)
}

fn kit_breadcrumb() -> Element {
    lazy_demo(|| Box::pin(kit_breadcrumb_part()))
}

#[wasm_split(kit_breadcrumb, fallible)]
fn kit_breadcrumb_part() -> Result<Demo, SplitLoaderError> {
    Ok(breadcrumb_demo::render)
}

fn kit_avatar() -> Element {
    lazy_demo(|| Box::pin(kit_avatar_part()))
}

#[wasm_split(kit_avatar, fallible)]
fn kit_avatar_part() -> Result<Demo, SplitLoaderError> {
    Ok(avatar_demo::render)
}

fn kit_mesh_tile() -> Element {
    lazy_demo(|| Box::pin(kit_mesh_tile_part()))
}

#[wasm_split(kit_mesh_tile, fallible)]
fn kit_mesh_tile_part() -> Result<Demo, SplitLoaderError> {
    Ok(mesh_tile_demo::render)
}

fn kit_company_mark() -> Element {
    lazy_demo(|| Box::pin(kit_company_mark_part()))
}

#[wasm_split(kit_company_mark, fallible)]
fn kit_company_mark_part() -> Result<Demo, SplitLoaderError> {
    Ok(company_mark_demo::render)
}

fn kit_badge() -> Element {
    lazy_demo(|| Box::pin(kit_badge_part()))
}

#[wasm_split(kit_badge, fallible)]
fn kit_badge_part() -> Result<Demo, SplitLoaderError> {
    Ok(badge_demo)
}

fn kit_chip() -> Element {
    lazy_demo(|| Box::pin(kit_chip_part()))
}

#[wasm_split(kit_chip, fallible)]
fn kit_chip_part() -> Result<Demo, SplitLoaderError> {
    Ok(chip_demo)
}

fn kit_kbd() -> Element {
    lazy_demo(|| Box::pin(kit_kbd_part()))
}

#[wasm_split(kit_kbd, fallible)]
fn kit_kbd_part() -> Result<Demo, SplitLoaderError> {
    Ok(kbd_demo)
}

fn kit_selected_mark() -> Element {
    lazy_demo(|| Box::pin(kit_selected_mark_part()))
}

#[wasm_split(kit_selected_mark, fallible)]
fn kit_selected_mark_part() -> Result<Demo, SplitLoaderError> {
    Ok(selected_mark_demo::render)
}

fn kit_tree() -> Element {
    lazy_demo(|| Box::pin(kit_tree_part()))
}

#[wasm_split(kit_tree, fallible)]
fn kit_tree_part() -> Result<Demo, SplitLoaderError> {
    Ok(tree_demo::render)
}

fn kit_accordion() -> Element {
    lazy_demo(|| Box::pin(kit_accordion_part()))
}

#[wasm_split(kit_accordion, fallible)]
fn kit_accordion_part() -> Result<Demo, SplitLoaderError> {
    Ok(accordion_demo::render)
}

fn kit_timeline() -> Element {
    lazy_demo(|| Box::pin(kit_timeline_part()))
}

#[wasm_split(kit_timeline, fallible)]
fn kit_timeline_part() -> Result<Demo, SplitLoaderError> {
    Ok(timeline_demo::render)
}

fn kit_table() -> Element {
    lazy_demo(|| Box::pin(kit_table_part()))
}

#[wasm_split(kit_table, fallible)]
fn kit_table_part() -> Result<Demo, SplitLoaderError> {
    Ok(table_demo::render)
}

fn kit_status_orb() -> Element {
    lazy_demo(|| Box::pin(kit_status_orb_part()))
}

#[wasm_split(kit_status_orb, fallible)]
fn kit_status_orb_part() -> Result<Demo, SplitLoaderError> {
    Ok(status_orb_demo::render)
}

fn kit_spinner() -> Element {
    lazy_demo(|| Box::pin(kit_spinner_part()))
}

#[wasm_split(kit_spinner, fallible)]
fn kit_spinner_part() -> Result<Demo, SplitLoaderError> {
    Ok(spinner_demo::render)
}

fn kit_progress() -> Element {
    lazy_demo(|| Box::pin(kit_progress_part()))
}

#[wasm_split(kit_progress, fallible)]
fn kit_progress_part() -> Result<Demo, SplitLoaderError> {
    Ok(progress_demo::render)
}

fn kit_skeleton() -> Element {
    lazy_demo(|| Box::pin(kit_skeleton_part()))
}

#[wasm_split(kit_skeleton, fallible)]
fn kit_skeleton_part() -> Result<Demo, SplitLoaderError> {
    Ok(skeleton_demo)
}

fn kit_sonner() -> Element {
    lazy_demo(|| Box::pin(kit_sonner_part()))
}

#[wasm_split(kit_sonner, fallible)]
fn kit_sonner_part() -> Result<Demo, SplitLoaderError> {
    Ok(sonner_demo::render)
}

fn kit_card() -> Element {
    lazy_demo(|| Box::pin(kit_card_part()))
}

#[wasm_split(kit_card, fallible)]
fn kit_card_part() -> Result<Demo, SplitLoaderError> {
    Ok(card_demo)
}

fn kit_wash() -> Element {
    lazy_demo(|| Box::pin(kit_wash_part()))
}

#[wasm_split(kit_wash, fallible)]
fn kit_wash_part() -> Result<Demo, SplitLoaderError> {
    Ok(wash_demo::render)
}

fn kit_separator() -> Element {
    lazy_demo(|| Box::pin(kit_separator_part()))
}

#[wasm_split(kit_separator, fallible)]
fn kit_separator_part() -> Result<Demo, SplitLoaderError> {
    Ok(separator_demo)
}

fn kit_scroll_area() -> Element {
    lazy_demo(|| Box::pin(kit_scroll_area_part()))
}

#[wasm_split(kit_scroll_area, fallible)]
fn kit_scroll_area_part() -> Result<Demo, SplitLoaderError> {
    Ok(scroll_area_demo::render)
}

fn kit_collapsible() -> Element {
    lazy_demo(|| Box::pin(kit_collapsible_part()))
}

#[wasm_split(kit_collapsible, fallible)]
fn kit_collapsible_part() -> Result<Demo, SplitLoaderError> {
    Ok(collapsible_demo::render)
}

fn kit_animated_size() -> Element {
    lazy_demo(|| Box::pin(kit_animated_size_part()))
}

#[wasm_split(kit_animated_size, fallible)]
fn kit_animated_size_part() -> Result<Demo, SplitLoaderError> {
    Ok(animated_size_demo)
}

fn kit_chat_message() -> Element {
    lazy_demo(|| Box::pin(kit_chat_message_part()))
}

#[wasm_split(kit_chat_message, fallible)]
fn kit_chat_message_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_message_demo::render)
}

fn kit_chat_container() -> Element {
    lazy_demo(|| Box::pin(kit_chat_container_part()))
}

#[wasm_split(kit_chat_container, fallible)]
fn kit_chat_container_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_container_demo::render)
}

fn kit_chat_prompt_input() -> Element {
    lazy_demo(|| Box::pin(kit_chat_prompt_input_part()))
}

#[wasm_split(kit_chat_prompt_input, fallible)]
fn kit_chat_prompt_input_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_prompt_input_demo::render)
}

fn kit_chat_response_stream() -> Element {
    lazy_demo(|| Box::pin(kit_chat_response_stream_part()))
}

#[wasm_split(kit_chat_response_stream, fallible)]
fn kit_chat_response_stream_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_response_stream_demo::render)
}

fn kit_chat_markdown() -> Element {
    lazy_demo(|| Box::pin(kit_chat_markdown_part()))
}

#[wasm_split(kit_chat_markdown, fallible)]
fn kit_chat_markdown_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_markdown_demo::render)
}

fn kit_chat_code_block() -> Element {
    lazy_demo(|| Box::pin(kit_chat_code_block_part()))
}

#[wasm_split(kit_chat_code_block, fallible)]
fn kit_chat_code_block_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_code_block_demo::render)
}

fn kit_chat_tool() -> Element {
    lazy_demo(|| Box::pin(kit_chat_tool_part()))
}

#[wasm_split(kit_chat_tool, fallible)]
fn kit_chat_tool_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_tool_demo::render)
}

fn kit_chat_system_message() -> Element {
    lazy_demo(|| Box::pin(kit_chat_system_message_part()))
}

#[wasm_split(kit_chat_system_message, fallible)]
fn kit_chat_system_message_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_system_message_demo::render)
}

fn kit_chat_motion() -> Element {
    lazy_demo(|| Box::pin(kit_chat_motion_part()))
}

#[wasm_split(kit_chat_motion, fallible)]
fn kit_chat_motion_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_motion_demo::render)
}

fn kit_chat_loader() -> Element {
    lazy_demo(|| Box::pin(kit_chat_loader_part()))
}

#[wasm_split(kit_chat_loader, fallible)]
fn kit_chat_loader_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_loader_demo::render)
}

fn kit_chat_thinking_bar() -> Element {
    lazy_demo(|| Box::pin(kit_chat_thinking_bar_part()))
}

#[wasm_split(kit_chat_thinking_bar, fallible)]
fn kit_chat_thinking_bar_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_thinking_bar_demo::render)
}

fn kit_chat_reasoning() -> Element {
    lazy_demo(|| Box::pin(kit_chat_reasoning_part()))
}

#[wasm_split(kit_chat_reasoning, fallible)]
fn kit_chat_reasoning_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_reasoning_demo::render)
}

fn kit_chat_chain_of_thought() -> Element {
    lazy_demo(|| Box::pin(kit_chat_chain_of_thought_part()))
}

#[wasm_split(kit_chat_chain_of_thought, fallible)]
fn kit_chat_chain_of_thought_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_chain_of_thought_demo::render)
}

fn kit_chat_steps() -> Element {
    lazy_demo(|| Box::pin(kit_chat_steps_part()))
}

#[wasm_split(kit_chat_steps, fallible)]
fn kit_chat_steps_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_steps_demo::render)
}

fn kit_chat_source() -> Element {
    lazy_demo(|| Box::pin(kit_chat_source_part()))
}

#[wasm_split(kit_chat_source, fallible)]
fn kit_chat_source_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_source_demo::render)
}

fn kit_chat_image() -> Element {
    lazy_demo(|| Box::pin(kit_chat_image_part()))
}

#[wasm_split(kit_chat_image, fallible)]
fn kit_chat_image_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_image_demo::render)
}

fn kit_chat_file_upload() -> Element {
    lazy_demo(|| Box::pin(kit_chat_file_upload_part()))
}

#[wasm_split(kit_chat_file_upload, fallible)]
fn kit_chat_file_upload_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_file_upload_demo::render)
}

fn kit_chat_prompt_suggestion() -> Element {
    lazy_demo(|| Box::pin(kit_chat_prompt_suggestion_part()))
}

#[wasm_split(kit_chat_prompt_suggestion, fallible)]
fn kit_chat_prompt_suggestion_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_prompt_suggestion_demo::render)
}

fn kit_chat_feedback_bar() -> Element {
    lazy_demo(|| Box::pin(kit_chat_feedback_bar_part()))
}

#[wasm_split(kit_chat_feedback_bar, fallible)]
fn kit_chat_feedback_bar_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_feedback_bar_demo::render)
}

fn kit_chat_scroll_button() -> Element {
    lazy_demo(|| Box::pin(kit_chat_scroll_button_part()))
}

#[wasm_split(kit_chat_scroll_button, fallible)]
fn kit_chat_scroll_button_part() -> Result<Demo, SplitLoaderError> {
    Ok(chat_scroll_button_demo::render)
}

fn kit_copy_button() -> Element {
    lazy_demo(|| Box::pin(kit_copy_button_part()))
}

#[wasm_split(kit_copy_button, fallible)]
fn kit_copy_button_part() -> Result<Demo, SplitLoaderError> {
    Ok(copy_button_demo::render)
}

fn kit_morph_button() -> Element {
    lazy_demo(|| Box::pin(kit_morph_button_part()))
}

#[wasm_split(kit_morph_button, fallible)]
fn kit_morph_button_part() -> Result<Demo, SplitLoaderError> {
    Ok(morph_button_demo::render)
}

fn kit_live_duration() -> Element {
    lazy_demo(|| Box::pin(kit_live_duration_part()))
}

#[wasm_split(kit_live_duration, fallible)]
fn kit_live_duration_part() -> Result<Demo, SplitLoaderError> {
    Ok(live_duration_demo::render)
}

fn kit_segments() -> Element {
    lazy_demo(|| Box::pin(kit_segments_part()))
}

#[wasm_split(kit_segments, fallible)]
fn kit_segments_part() -> Result<Demo, SplitLoaderError> {
    Ok(segments_demo::render)
}

fn kit_json_view() -> Element {
    lazy_demo(|| Box::pin(kit_json_view_part()))
}

#[wasm_split(kit_json_view, fallible)]
fn kit_json_view_part() -> Result<Demo, SplitLoaderError> {
    Ok(json_view_demo::render)
}

fn kit_call_status() -> Element {
    lazy_demo(|| Box::pin(kit_call_status_part()))
}

#[wasm_split(kit_call_status, fallible)]
fn kit_call_status_part() -> Result<Demo, SplitLoaderError> {
    Ok(call_status_demo::render)
}

fn kit_replay_button() -> Element {
    lazy_demo(|| Box::pin(kit_replay_button_part()))
}

#[wasm_split(kit_replay_button, fallible)]
fn kit_replay_button_part() -> Result<Demo, SplitLoaderError> {
    Ok(replay_button_demo::render)
}

fn kit_timer_ring() -> Element {
    lazy_demo(|| Box::pin(kit_timer_ring_part()))
}

#[wasm_split(kit_timer_ring, fallible)]
fn kit_timer_ring_part() -> Result<Demo, SplitLoaderError> {
    Ok(timer_ring_demo::render)
}

fn kit_level_bars() -> Element {
    lazy_demo(|| Box::pin(kit_level_bars_part()))
}

#[wasm_split(kit_level_bars, fallible)]
fn kit_level_bars_part() -> Result<Demo, SplitLoaderError> {
    Ok(level_bars_demo::render)
}

fn kit_brand_tile() -> Element {
    lazy_demo(|| Box::pin(kit_brand_tile_part()))
}

#[wasm_split(kit_brand_tile, fallible)]
fn kit_brand_tile_part() -> Result<Demo, SplitLoaderError> {
    Ok(brand_tile_demo::render)
}

fn kit_letter_tile() -> Element {
    lazy_demo(|| Box::pin(kit_letter_tile_part()))
}

#[wasm_split(kit_letter_tile, fallible)]
fn kit_letter_tile_part() -> Result<Demo, SplitLoaderError> {
    Ok(letter_tile_demo::render)
}

fn kit_settle() -> Element {
    lazy_demo(|| Box::pin(kit_settle_part()))
}

#[wasm_split(kit_settle, fallible)]
fn kit_settle_part() -> Result<Demo, SplitLoaderError> {
    Ok(settle_demo::render)
}

fn kit_live_region() -> Element {
    lazy_demo(|| Box::pin(kit_live_region_part()))
}

#[wasm_split(kit_live_region, fallible)]
fn kit_live_region_part() -> Result<Demo, SplitLoaderError> {
    Ok(live_region_demo::render)
}
