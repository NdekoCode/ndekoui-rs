//! The modules of `ndekoui-core` that need no browser, under the names of the Dioxus edition.

pub use ndekoui_core::{
    Orientation, character_limit, checkable, checkbox_tree, cropper, demonstration, file_upload,
    globe, hatch, highlight, js_cos, js_sin, json, list_index, markdown, media_clock, mesh,
    number_format, pagination, payment_card, popup, seeded, slider_input, speech_envelope,
    text_pattern, text_stream,
};

// Behaviour comes from `gpui_base` for these; items still need their plain types and functions.
pub use ndekoui_core::{
    avatar, composite, hover_intent, otp_field, progress, scroll_area, stick_to_bottom,
};

pub mod dialog {
    pub use ndekoui_core::popup::{DescriptionElement, InteractionType};
}

pub mod field {
    pub use ndekoui_core::field::*;
    pub use ndekoui_core::popup::DescriptionElement;
}

pub mod toggle_group {
    pub use ndekoui_core::Orientation;
    pub use ndekoui_core::toggle::*;
}
