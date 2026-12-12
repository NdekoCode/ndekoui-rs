use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, ImagePlusIcon, XIcon};
use ndekoui_dioxus::use_id;

use crate::components::hooks::use_character_limit::{
    CharacterLimit, CharacterLimitOptions, use_character_limit,
};
use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::ui::avatar::{Avatar, AvatarImage};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
    DialogTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::textarea::Textarea;

const ACCEPTED_TYPES: &str = "image/*";

const BIO_MAX_LENGTH: usize = 180;

const INITIAL_BIO: &str =
    "Product designer at Fernhill Studio. I draw interfaces, then the systems behind them.";

const WEBSITE_PREFIX: &str = "text-muted-foreground bg-foreground/[0.03] hairline-ring ring-foreground/12 dark:ring-foreground/15 inline-flex items-center rounded-s-md px-2.5 text-[13px]";

const USERNAME_MARK: &str = "pointer-events-none absolute inset-y-0 end-0 flex items-center pe-2.5 peer-disabled:opacity-50";

fn remaining_label_of(remaining: usize) -> String {
    if remaining == 0 {
        return "No characters left".to_string();
    }
    if remaining == 1 {
        return "1 character left".to_string();
    }
    format!("{remaining} characters left")
}

fn cover_action_label_of(has_image: bool) -> &'static str {
    if has_image {
        return "Change cover image";
    }
    "Upload cover image"
}

fn cover_style_of(url: &str) -> String {
    format!("background-image:url({url})")
}

fn preview_of(files: &[FileWithPreview]) -> Option<String> {
    let image = files.first()?;
    image.preview.clone()
}

fn id_of(files: &[FileWithPreview]) -> Option<String> {
    let image = files.first()?;
    let id = image.id.clone();
    Some(id)
}

/// The cover band, with buttons to pick and remove its image.
#[component]
fn CoverImage() -> Element {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files.read();
    let preview = preview_of(&files);
    let image_id = id_of(&files);
    let has_image = preview.is_some();
    let remove_cover = move |_| {
        let Some(id) = image_id.clone() else {
            return;
        };
        actions.remove_file(&id);
    };
    rsx! {
        div { class: "bg-foreground/[0.05] relative h-32 overflow-hidden",
            if let Some(url) = preview {
                div {
                    role: "img",
                    aria_label: "Cover image",
                    style: cover_style_of(&url),
                    class: "size-full bg-cover bg-center",
                }
            }
            div { class: "absolute inset-0 flex items-center justify-center gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Icon,
                    onclick: move |_| actions.open_file_dialog(),
                    aria_label: cover_action_label_of(has_image),
                    ImagePlusIcon {}
                }
                if has_image {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Icon,
                        onclick: remove_cover,
                        aria_label: "Remove cover image",
                        XIcon {}
                    }
                }
            }
            input {
                r#type: "file",
                accept: actions.accept(),
                multiple: actions.multiple(),
                "data-ndekoui-upload-input": actions.input_mark(),
                onmounted: move |event| actions.on_input_mounted(event),
                onchange: move |event| actions.handle_file_change(event),
                class: "sr-only",
                aria_label: "Upload cover image file",
            }
        }
    }
}

/// The round profile picture, with a button over it to pick a new one.
#[component]
fn ProfilePicture() -> Element {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files.read();
    let preview = preview_of(&files);
    rsx! {
        div { class: "relative -mt-10 size-20",
            Avatar { seed: "Amara Okafor", class: "ring-card size-20 ring-4",
                AvatarImage { src: preview, alt: "Profile picture" }
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                onclick: move |_| actions.open_file_dialog(),
                aria_label: "Change profile picture",
                class: "absolute inset-0 m-auto",
                ImagePlusIcon {}
            }
            input {
                r#type: "file",
                accept: actions.accept(),
                multiple: actions.multiple(),
                "data-ndekoui-upload-input": actions.input_mark(),
                onmounted: move |event| actions.on_input_mounted(event),
                onchange: move |event| actions.handle_file_change(event),
                class: "sr-only",
                aria_label: "Upload profile picture file",
            }
        }
    }
}

/// The profile's fields: names, username, website and biography.
#[component]
fn ProfileForm(id: String, limit: CharacterLimit) -> Element {
    let first_name_id = format!("{id}-first-name");
    let last_name_id = format!("{id}-last-name");
    let username_id = format!("{id}-username");
    let username_status_id = format!("{username_id}-status");
    let website_id = format!("{id}-website");
    let bio_id = format!("{id}-bio");
    let counter_id = format!("{id}-counter");
    let character_count = (limit.character_count)();
    let remaining = limit.max_length.saturating_sub(character_count);
    let remaining_label = remaining_label_of(remaining);
    rsx! {
        form { class: "flex flex-col gap-4 px-6 pt-4 pb-6",
            div { class: "flex flex-col gap-4 sm:flex-row",
                div { class: "grid flex-1 gap-2",
                    Label { r#for: "{first_name_id}", "First name" }
                    Input {
                        id: "{first_name_id}",
                        autocomplete: "given-name",
                        default_value: "Amara",
                        required: true,
                    }
                }
                div { class: "grid flex-1 gap-2",
                    Label { r#for: "{last_name_id}", "Last name" }
                    Input {
                        id: "{last_name_id}",
                        autocomplete: "family-name",
                        default_value: "Okafor",
                        required: true,
                    }
                }
            }
            div { class: "grid gap-2",
                Label { r#for: "{username_id}", "Username" }
                div { class: "relative",
                    Input {
                        id: "{username_id}",
                        autocomplete: "username",
                        default_value: "amara-okafor",
                        aria_describedby: "{username_status_id}",
                        class: "peer pe-8",
                        required: true,
                    }
                    span { class: USERNAME_MARK,
                        CheckIcon { class: "text-success-foreground size-4" }
                    }
                    span { id: "{username_status_id}", class: "sr-only", "This username is available." }
                }
            }
            div { class: "grid gap-2",
                Label { r#for: "{website_id}", "Website" }
                div { class: "flex",
                    span { class: WEBSITE_PREFIX, "https://" }
                    Input {
                        id: "{website_id}",
                        r#type: "text",
                        autocomplete: "url",
                        default_value: "amara.design",
                        placeholder: "yourwebsite.com",
                        class: "-ms-px rounded-s-none shadow-none focus-visible:z-10",
                    }
                }
            }
            div { class: "grid gap-2",
                Label { r#for: "{bio_id}", "Biography" }
                Textarea {
                    id: "{bio_id}",
                    placeholder: "A few sentences about you",
                    value: "{limit.value}",
                    maxlength: limit.max_length,
                    oninput: move |event: FormEvent| limit.handle_change(&event),
                    aria_describedby: "{counter_id}",
                }
                p {
                    id: "{counter_id}",
                    role: "status",
                    class: "text-muted-foreground text-end text-xs tabular-nums",
                    "{remaining_label}"
                }
            }
        }
    }
}

/// A profile editor: cover and picture uploads over the profile's fields,
/// with a counter on the biography.
#[component]
pub fn Dialog19() -> Element {
    let id = use_id();
    let limit = use_character_limit(CharacterLimitOptions {
        max_length: BIO_MAX_LENGTH,
        initial_value: INITIAL_BIO.to_string(),
    });
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let cancel_class = button_variants(ButtonVariant::Outline, ButtonSize::Lg);
    let save_class = button_variants(ButtonVariant::Default, ButtonSize::Lg);
    rsx! {
        Dialog {
            DialogTrigger { class: trigger_class, "Edit profile" }
            DialogContent {
                animate_size: false,
                class: "overflow-hidden p-0",
                content_class: "max-h-[calc(100dvh-2rem)] gap-0",
                DialogHeader { class: "px-6 pt-6 pr-12 pb-4",
                    DialogTitle { "Edit profile" }
                    DialogDescription { class: "sr-only",
                        "Change your pictures, your name, your username and your biography."
                    }
                }
                div { class: "min-h-0 flex-1 overflow-y-auto",
                    CoverImage {}
                    div { class: "px-6", ProfilePicture {} }
                    ProfileForm { id, limit }
                }
                DialogFooter { class: "px-6 pt-4 pb-6",
                    DialogClose { class: cancel_class, "Cancel" }
                    DialogClose { class: save_class, "Save changes" }
                }
            }
        }
    }
}
