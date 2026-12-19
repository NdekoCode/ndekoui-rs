use dioxus::html::FileData;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::ImageUpIcon;
use ndekoui_dioxus::use_id;

use crate::components::ui::avatar::{Avatar, AvatarImage};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::textarea::Textarea;

use super::data::{PHOTO_MAX_BYTES, PHOTO_TYPES};
use super::settings_kit::{ErrorPresence, SettingsRow, described_by_of};

const MARK_SLOT: &str = "__MARK__";

/// Opens the browser's file picker of the hidden input marked `__MARK__`.
const OPEN_PICKER: &str =
    r#"document.querySelector('[data-ndekoui-photo-picker="__MARK__"]')?.click();"#;

/// Empties the hidden input, so picking the same file again still reports a change.
const EMPTY_PICKER: &str = r#"const input = document.querySelector('[data-ndekoui-photo-picker="__MARK__"]');
if (input) {
  input.value = "";
}"#;

const MAKE_URL: &str = r#"const [bytes, type] = await dioxus.recv();
const blob = new Blob([new Uint8Array(bytes)], { type });
return URL.createObjectURL(blob);"#;

const REVOKE_URL: &str = r#"const url = await dioxus.recv();
URL.revokeObjectURL(url);"#;

fn photo_problem_of(media_type: &str, size_bytes: u64) -> Option<&'static str> {
    let is_allowed_type = PHOTO_TYPES.contains(&media_type);
    if !is_allowed_type {
        return Some("Pick a PNG, JPEG or WebP image");
    }
    let max_bytes = u64::from(PHOTO_MAX_BYTES);
    let is_small_enough = size_bytes <= max_bytes;
    if !is_small_enough {
        return Some("Pick an image under 2 MB");
    }
    None
}

fn run_on_picker(script: &str, mark: &str) {
    let source = script.replace(MARK_SLOT, mark);
    let _ = document::eval(&source);
}

/// Makes a `blob:` URL for the bytes of `file` in the page.
async fn object_url_of(file: FileData) -> Option<String> {
    let bytes = file.read_bytes().await.ok()?;
    let media_type = file.content_type().unwrap_or_default();
    let script = document::eval(MAKE_URL);
    let message = (bytes.to_vec(), media_type);
    script.send(message).ok()?;
    script.join::<String>().await.ok()
}

fn revoke_all(urls: &[String]) {
    for url in urls {
        let script = document::eval(REVOKE_URL);
        let _ = script.send(url.clone());
    }
}

fn utf16_length_of(text: &str) -> usize {
    text.encode_utf16().count()
}

/// The picked image stays in the browser as an object URL; nothing is uploaded. `seed` is what
/// the gradient is drawn from while there is no photo: something that stays the same, such as
/// the username.
#[component]
pub fn PhotoRow(
    photo: String,
    seed: &'static str,
    error: Option<String>,
    on_photo_change: EventHandler<String>,
    on_error: EventHandler<Option<String>>,
) -> Element {
    let mark = use_id();
    // The mark reaches the page once it has the input, so the server render matches React's.
    let mut picker_mark = use_signal(|| None::<String>);
    let mut created_urls = use_hook(|| CopyValue::new(Vec::<String>::new()));
    let error_id = use_id();
    let has_photo = !photo.is_empty();
    let has_error = error.is_some();
    let described_by = described_by_of(has_error, &error_id);
    let accept = PHOTO_TYPES.join(",");
    use_drop(move || {
        let urls = created_urls.try_read();
        if let Ok(urls) = urls {
            revoke_all(&urls);
        }
    });
    let opened_mark = mark.clone();
    let open_picker = move |_: MouseEvent| run_on_picker(OPEN_PICKER, &opened_mark);
    let picked_mark = mark.clone();
    let pick_photo = move |event: FormEvent| {
        let files = event.files();
        run_on_picker(EMPTY_PICKER, &picked_mark);
        let Some(file) = files.into_iter().next() else {
            return;
        };
        let media_type = file.content_type().unwrap_or_default();
        let problem = photo_problem_of(&media_type, file.size());
        on_error.call(problem.map(str::to_string));
        if problem.is_some() {
            return;
        }
        spawn(async move {
            let Some(url) = object_url_of(file).await else {
                return;
            };
            created_urls.write().push(url.clone());
            on_photo_change.call(url);
        });
    };
    let remove_photo = move |_: MouseEvent| {
        on_error.call(None);
        on_photo_change.call(String::new());
    };
    rsx! {
        SettingsRow {
            label: "Photo",
            line: rsx! { "PNG, JPEG or WebP under 2 MB, shown on your tasks and comments" },
            div { class: "flex items-center gap-3",
                Avatar { class: "size-11", seed,
                    if has_photo {
                        AvatarImage { src: photo, alt: "" }
                    }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    aria_describedby: described_by,
                    onclick: open_picker,
                    ImageUpIcon {}
                    "Upload photo"
                }
                if has_photo {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: remove_photo,
                        "Remove"
                    }
                }
                input {
                    r#type: "file",
                    accept,
                    tabindex: "-1",
                    "aria-hidden": "true",
                    class: "sr-only",
                    "data-ndekoui-photo-picker": picker_mark(),
                    onmounted: move |_| picker_mark.set(Some(mark.clone())),
                    onchange: pick_photo,
                }
            }
            ErrorPresence { id: error_id, error }
        }
    }
}

#[component]
pub fn BioRow(value: String, max_length: usize, on_value_change: EventHandler<String>) -> Element {
    let field_id = use_id();
    let count_id = use_id();
    let length = utf16_length_of(&value);
    let count_text = format!("{length} of {max_length}");
    let max_length_text = max_length.to_string();
    let label_for = field_id.clone();
    let described_by = count_id.clone();
    rsx! {
        div { class: "flex flex-col gap-2 px-4 py-3",
            div { class: "flex items-baseline justify-between gap-3",
                label { r#for: label_for, class: "text-[13px] font-medium", "Bio" }
                span {
                    id: count_id,
                    class: "text-muted-foreground text-xs tabular-nums",
                    "{count_text}"
                }
            }
            p { class: "text-muted-foreground -mt-1.5 text-xs",
                "Two lines on your profile card, plain text"
            }
            Textarea {
                id: field_id,
                value,
                rows: "2",
                maxlength: max_length_text,
                aria_describedby: described_by,
                on_value_change,
            }
        }
    }
}
