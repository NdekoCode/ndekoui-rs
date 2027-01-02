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

use gpui::IntoElement;

use self::accordion_demo::AccordionDemo;
use self::actions_demos::ButtonDemo;
use self::alert_dialog_demo::AlertDialogDemo;
use self::avatar_demo::AvatarDemo;
use self::brand_tile_demo::BrandTileDemo;
use self::breadcrumb_demo::BreadcrumbDemo;
use self::calendar_demo::CalendarDemo;
use self::calendar_rac_demo::CalendarRacDemo;
use self::call_status_demo::CallStatusDemo;
use self::chat_chain_of_thought_demo::ChainOfThoughtDemo;
use self::chat_code_block_demo::CodeBlockDemo;
use self::chat_container_demo::ChatContainerDemo;
use self::chat_feedback_bar_demo::FeedbackBarDemo;
use self::chat_file_upload_demo::FileUploadDemo;
use self::chat_image_demo::ImageDemo;
use self::chat_loader_demo::LoaderDemo;
use self::chat_markdown_demo::MarkdownDemo;
use self::chat_message_demo::MessageDemo;
use self::chat_motion_demo::ChatMotionDemo;
use self::chat_prompt_input_demo::PromptInputDemo;
use self::chat_prompt_suggestion_demo::PromptSuggestionDemo;
use self::chat_reasoning_demo::ReasoningDemo;
use self::chat_response_stream_demo::ResponseStreamDemo;
use self::chat_scroll_button_demo::ScrollButtonDemo;
use self::chat_source_demo::SourceDemo;
use self::chat_steps_demo::StepsDemo;
use self::chat_system_message_demo::SystemMessageDemo;
use self::chat_thinking_bar_demo::ThinkingBarDemo;
use self::chat_tool_demo::ToolDemo;
use self::checkbox_demo::CheckboxDemo;
use self::checkbox_tree_demo::CheckboxTreeDemo;
use self::collapsible_demo::CollapsibleDemo;
use self::combobox_demo::ComboboxDemo;
use self::command_demo::CommandDemo;
use self::company_mark_demo::CompanyMarkDemo;
use self::copy_button_demo::CopyButtonDemo;
use self::cropper_demo::CropperDemo;
use self::data_display_demos::BadgeDemo;
use self::data_display_demos::ChipDemo;
use self::data_display_demos::KbdDemo;
use self::datefield_rac_demo::DateFieldDemo;
use self::dialog_demo::DialogDemo;
use self::dropdown_menu_demo::DropdownMenuDemo;
use self::feedback_demos::SkeletonDemo;
use self::field_demo::FieldDemo;
use self::forms_demos::InputDemo;
use self::forms_demos::TextareaDemo;
use self::hover_card_demo::HoverCardDemo;
use self::json_view_demo::JsonViewDemo;
use self::label_demo::LabelDemo;
use self::layout_demos::CardDemo;
use self::layout_demos::SeparatorDemo;
use self::layout_live::AnimatedSizeDemo;
use self::letter_tile_demo::LetterTileDemo;
use self::level_bars_demo::LevelBarsDemo;
use self::live_duration_demo::LiveDurationDemo;
use self::live_region_demo::LiveRegionDemo;
use self::mesh_tile_demo::MeshTileDemo;
use self::morph_button_demo::MorphButtonDemo;
use self::navigation_menu_demo::NavigationMenuDemo;
use self::otp_field_demo::OtpFieldDemo;
use self::pagination_demo::PaginationDemo;
use self::popover_demo::PopoverDemo;
use self::progress_demo::ProgressDemo;
use self::radio_group_demo::RadioGroupDemo;
use self::replay_button_demo::ReplayButtonDemo;
use self::scroll_area_demo::ScrollAreaDemo;
use self::segments_demo::SegmentsDemo;
use self::select_demo::SelectDemo;
use self::select_native_demo::SelectNativeDemo;
use self::selected_mark_demo::SelectedMarkDemo;
use self::settle_demo::SettleDemo;
use self::sheet_demo::SheetDemo;
use self::slider_demo::SliderDemo;
use self::sonner_demo::ToasterDemo;
use self::spinner_demo::SpinnerDemo;
use self::status_orb_demo::StatusOrbDemo;
use self::stepper_demo::StepperDemo;
use self::switch_demo::SwitchDemo;
use self::table_demo::TableDemo;
use self::tabs_demo::TabsDemo;
use self::timeline_demo::TimelineDemo;
use self::timer_ring_demo::TimerRingDemo;
use self::toggle_demo::ToggleDemo;
use self::toggle_group_demo::ToggleGroupDemo;
use self::tooltip_demo::TooltipDemo;
use self::tree_demo::TreeDemo;
use self::wash_demo::WashDemo;
use crate::stage::{Frame, Page};

/// One page for each primitive of the registry.
pub const PAGES: &[Page] = &[
    Page {
        name: "button",
        frame: Frame::Full,
        draw: || ButtonDemo::new().into_any_element(),
    },
    Page {
        name: "toggle",
        frame: Frame::Compact,
        draw: || ToggleDemo::new().into_any_element(),
    },
    Page {
        name: "toggle-group",
        frame: Frame::Compact,
        draw: || ToggleGroupDemo::new().into_any_element(),
    },
    Page {
        name: "dropdown-menu",
        frame: Frame::Compact,
        draw: || DropdownMenuDemo::new().into_any_element(),
    },
    Page {
        name: "label",
        frame: Frame::Compact,
        draw: || LabelDemo::new().into_any_element(),
    },
    Page {
        name: "input",
        frame: Frame::Compact,
        draw: || InputDemo::new().into_any_element(),
    },
    Page {
        name: "textarea",
        frame: Frame::Compact,
        draw: || TextareaDemo::new().into_any_element(),
    },
    Page {
        name: "field",
        frame: Frame::Compact,
        draw: || FieldDemo::new().into_any_element(),
    },
    Page {
        name: "select",
        frame: Frame::Compact,
        draw: || SelectDemo::new().into_any_element(),
    },
    Page {
        name: "select-native",
        frame: Frame::Compact,
        draw: || SelectNativeDemo::new().into_any_element(),
    },
    Page {
        name: "combobox",
        frame: Frame::Compact,
        draw: || ComboboxDemo::new().into_any_element(),
    },
    Page {
        name: "checkbox",
        frame: Frame::Compact,
        draw: || CheckboxDemo::new().into_any_element(),
    },
    Page {
        name: "checkbox-tree",
        frame: Frame::Compact,
        draw: || CheckboxTreeDemo::new().into_any_element(),
    },
    Page {
        name: "radio-group",
        frame: Frame::Compact,
        draw: || RadioGroupDemo::new().into_any_element(),
    },
    Page {
        name: "switch",
        frame: Frame::Compact,
        draw: || SwitchDemo::new().into_any_element(),
    },
    Page {
        name: "slider",
        frame: Frame::Compact,
        draw: || SliderDemo::new().into_any_element(),
    },
    Page {
        name: "otp-field",
        frame: Frame::Compact,
        draw: || OtpFieldDemo::new().into_any_element(),
    },
    Page {
        name: "datefield-rac",
        frame: Frame::Compact,
        draw: || DateFieldDemo::new().into_any_element(),
    },
    Page {
        name: "cropper",
        frame: Frame::Compact,
        draw: || CropperDemo::new().into_any_element(),
    },
    Page {
        name: "calendar",
        frame: Frame::Full,
        draw: || CalendarDemo::new().into_any_element(),
    },
    Page {
        name: "calendar-rac",
        frame: Frame::Full,
        draw: || CalendarRacDemo::new().into_any_element(),
    },
    Page {
        name: "tooltip",
        frame: Frame::Compact,
        draw: || TooltipDemo::new().into_any_element(),
    },
    Page {
        name: "popover",
        frame: Frame::Compact,
        draw: || PopoverDemo::new().into_any_element(),
    },
    Page {
        name: "hover-card",
        frame: Frame::Compact,
        draw: || HoverCardDemo::new().into_any_element(),
    },
    Page {
        name: "dialog",
        frame: Frame::Compact,
        draw: || DialogDemo::new().into_any_element(),
    },
    Page {
        name: "alert-dialog",
        frame: Frame::Compact,
        draw: || AlertDialogDemo::new().into_any_element(),
    },
    Page {
        name: "sheet",
        frame: Frame::Compact,
        draw: || SheetDemo::new().into_any_element(),
    },
    Page {
        name: "command",
        frame: Frame::Wide,
        draw: || CommandDemo::new().into_any_element(),
    },
    Page {
        name: "navigation-menu",
        frame: Frame::Full,
        draw: || NavigationMenuDemo::new().into_any_element(),
    },
    Page {
        name: "stepper",
        frame: Frame::Full,
        draw: || StepperDemo::new().into_any_element(),
    },
    Page {
        name: "tabs",
        frame: Frame::Wide,
        draw: || TabsDemo::new().into_any_element(),
    },
    Page {
        name: "pagination",
        frame: Frame::Wide,
        draw: || PaginationDemo::new().into_any_element(),
    },
    Page {
        name: "breadcrumb",
        frame: Frame::Wide,
        draw: || BreadcrumbDemo::new().into_any_element(),
    },
    Page {
        name: "avatar",
        frame: Frame::Compact,
        draw: || AvatarDemo::new().into_any_element(),
    },
    Page {
        name: "mesh-tile",
        frame: Frame::Compact,
        draw: || MeshTileDemo::new().into_any_element(),
    },
    Page {
        name: "company-mark",
        frame: Frame::Compact,
        draw: || CompanyMarkDemo::new().into_any_element(),
    },
    Page {
        name: "badge",
        frame: Frame::Compact,
        draw: || BadgeDemo::new().into_any_element(),
    },
    Page {
        name: "chip",
        frame: Frame::Compact,
        draw: || ChipDemo::new().into_any_element(),
    },
    Page {
        name: "kbd",
        frame: Frame::Compact,
        draw: || KbdDemo::new().into_any_element(),
    },
    Page {
        name: "selected-mark",
        frame: Frame::Compact,
        draw: || SelectedMarkDemo::new().into_any_element(),
    },
    Page {
        name: "tree",
        frame: Frame::Compact,
        draw: || TreeDemo::new().into_any_element(),
    },
    Page {
        name: "accordion",
        frame: Frame::Wide,
        draw: || AccordionDemo::new().into_any_element(),
    },
    Page {
        name: "timeline",
        frame: Frame::Wide,
        draw: || TimelineDemo::new().into_any_element(),
    },
    Page {
        name: "table",
        frame: Frame::Full,
        draw: || TableDemo::new().into_any_element(),
    },
    Page {
        name: "status-orb",
        frame: Frame::Compact,
        draw: || StatusOrbDemo::new().into_any_element(),
    },
    Page {
        name: "spinner",
        frame: Frame::Compact,
        draw: || SpinnerDemo::new().into_any_element(),
    },
    Page {
        name: "progress",
        frame: Frame::Compact,
        draw: || ProgressDemo::new().into_any_element(),
    },
    Page {
        name: "skeleton",
        frame: Frame::Compact,
        draw: || SkeletonDemo::new().into_any_element(),
    },
    Page {
        name: "sonner",
        frame: Frame::Compact,
        draw: || ToasterDemo::new().into_any_element(),
    },
    Page {
        name: "card",
        frame: Frame::Compact,
        draw: || CardDemo::new().into_any_element(),
    },
    Page {
        name: "wash",
        frame: Frame::Compact,
        draw: || WashDemo::new().into_any_element(),
    },
    Page {
        name: "separator",
        frame: Frame::Compact,
        draw: || SeparatorDemo::new().into_any_element(),
    },
    Page {
        name: "scroll-area",
        frame: Frame::Compact,
        draw: || ScrollAreaDemo::new().into_any_element(),
    },
    Page {
        name: "collapsible",
        frame: Frame::Compact,
        draw: || CollapsibleDemo::new().into_any_element(),
    },
    Page {
        name: "animated-size",
        frame: Frame::Compact,
        draw: || AnimatedSizeDemo::new().into_any_element(),
    },
    Page {
        name: "chat-message",
        frame: Frame::Wide,
        draw: || MessageDemo::new().into_any_element(),
    },
    Page {
        name: "chat-container",
        frame: Frame::Wide,
        draw: || ChatContainerDemo::new().into_any_element(),
    },
    Page {
        name: "chat-prompt-input",
        frame: Frame::Wide,
        draw: || PromptInputDemo::new().into_any_element(),
    },
    Page {
        name: "chat-response-stream",
        frame: Frame::Wide,
        draw: || ResponseStreamDemo::new().into_any_element(),
    },
    Page {
        name: "chat-markdown",
        frame: Frame::Wide,
        draw: || MarkdownDemo::new().into_any_element(),
    },
    Page {
        name: "chat-code-block",
        frame: Frame::Wide,
        draw: || CodeBlockDemo::new().into_any_element(),
    },
    Page {
        name: "chat-tool",
        frame: Frame::Wide,
        draw: || ToolDemo::new().into_any_element(),
    },
    Page {
        name: "chat-system-message",
        frame: Frame::Wide,
        draw: || SystemMessageDemo::new().into_any_element(),
    },
    Page {
        name: "chat-motion",
        frame: Frame::Compact,
        draw: || ChatMotionDemo::new().into_any_element(),
    },
    Page {
        name: "chat-loader",
        frame: Frame::Compact,
        draw: || LoaderDemo::new().into_any_element(),
    },
    Page {
        name: "chat-thinking-bar",
        frame: Frame::Compact,
        draw: || ThinkingBarDemo::new().into_any_element(),
    },
    Page {
        name: "chat-reasoning",
        frame: Frame::Compact,
        draw: || ReasoningDemo::new().into_any_element(),
    },
    Page {
        name: "chat-chain-of-thought",
        frame: Frame::Compact,
        draw: || ChainOfThoughtDemo::new().into_any_element(),
    },
    Page {
        name: "chat-steps",
        frame: Frame::Compact,
        draw: || StepsDemo::new().into_any_element(),
    },
    Page {
        name: "chat-source",
        frame: Frame::Compact,
        draw: || SourceDemo::new().into_any_element(),
    },
    Page {
        name: "chat-image",
        frame: Frame::Compact,
        draw: || ImageDemo::new().into_any_element(),
    },
    Page {
        name: "chat-file-upload",
        frame: Frame::Compact,
        draw: || FileUploadDemo::new().into_any_element(),
    },
    Page {
        name: "chat-prompt-suggestion",
        frame: Frame::Compact,
        draw: || PromptSuggestionDemo::new().into_any_element(),
    },
    Page {
        name: "chat-feedback-bar",
        frame: Frame::Compact,
        draw: || FeedbackBarDemo::new().into_any_element(),
    },
    Page {
        name: "chat-scroll-button",
        frame: Frame::Compact,
        draw: || ScrollButtonDemo::new().into_any_element(),
    },
    Page {
        name: "copy-button",
        frame: Frame::Compact,
        draw: || CopyButtonDemo::new().into_any_element(),
    },
    Page {
        name: "morph-button",
        frame: Frame::Compact,
        draw: || MorphButtonDemo::new().into_any_element(),
    },
    Page {
        name: "live-duration",
        frame: Frame::Compact,
        draw: || LiveDurationDemo::new().into_any_element(),
    },
    Page {
        name: "segments",
        frame: Frame::Compact,
        draw: || SegmentsDemo::new().into_any_element(),
    },
    Page {
        name: "json-view",
        frame: Frame::Compact,
        draw: || JsonViewDemo::new().into_any_element(),
    },
    Page {
        name: "call-status",
        frame: Frame::Compact,
        draw: || CallStatusDemo::new().into_any_element(),
    },
    Page {
        name: "replay-button",
        frame: Frame::Compact,
        draw: || ReplayButtonDemo::new().into_any_element(),
    },
    Page {
        name: "timer-ring",
        frame: Frame::Compact,
        draw: || TimerRingDemo::new().into_any_element(),
    },
    Page {
        name: "level-bars",
        frame: Frame::Compact,
        draw: || LevelBarsDemo::new().into_any_element(),
    },
    Page {
        name: "brand-tile",
        frame: Frame::Compact,
        draw: || BrandTileDemo::new().into_any_element(),
    },
    Page {
        name: "letter-tile",
        frame: Frame::Compact,
        draw: || LetterTileDemo::new().into_any_element(),
    },
    Page {
        name: "settle",
        frame: Frame::Compact,
        draw: || SettleDemo::new().into_any_element(),
    },
    Page {
        name: "live-region",
        frame: Frame::Compact,
        draw: || LiveRegionDemo::new().into_any_element(),
    },
];
