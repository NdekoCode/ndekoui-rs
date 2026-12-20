use leptos::ev;
use leptos::html::Input as InputElement;
use leptos::prelude::*;
use leptos::web_sys::{HtmlInputElement, Url};
use ndekoui_leptos::icons::ImageUpIcon;
use ndekoui_leptos::use_id;

use crate::components::ui::avatar::{Avatar, AvatarImage};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::textarea::Textarea;

use super::data::{PHOTO_MAX_BYTES, PHOTO_TYPES};
use super::settings_kit::{ErrorPresence, SettingsRow, described_by_of};

fn photo_problem_of(media_type: &str, size_bytes: f64) -> Option<&'static str> {
    let is_allowed_type = PHOTO_TYPES.contains(&media_type);
    if !is_allowed_type {
        return Some("Pick a PNG, JPEG or WebP image");
    }
    let max_bytes = f64::from(PHOTO_MAX_BYTES);
    let is_small_enough = size_bytes <= max_bytes;
    if !is_small_enough {
        return Some("Pick an image under 2 MB");
    }
    None
}

fn revoke_all(urls: &[String]) {
    for url in urls {
        let _ = Url::revoke_object_url(url);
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
    #[prop(into)] photo: Signal<String>,
    seed: &'static str,
    #[prop(into)] error: Signal<Option<String>>,
    #[prop(into)] on_photo_change: Callback<String>,
    #[prop(into)] on_error: Callback<Option<String>>,
) -> impl IntoView {
    let picker = NodeRef::<InputElement>::new();
    let created_urls = StoredValue::new(Vec::<String>::new());
    let error_id = use_id();
    let presence_id = error_id.clone();
    let has_photo = Signal::derive(move || photo.with(|photo| !photo.is_empty()));
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let described_by = move || described_by_of(has_error.get(), &error_id);
    let accept = PHOTO_TYPES.join(",");
    on_cleanup(move || {
        let _ = created_urls.try_with_value(|urls| revoke_all(urls));
    });
    let open_picker = move |_: ev::MouseEvent| {
        let Some(input) = picker.get_untracked() else {
            return;
        };
        input.click();
    };
    let pick_photo = move |event: ev::Event| {
        let input = event_target::<HtmlInputElement>(&event);
        let files = input.files();
        let file = files.and_then(|files| files.get(0));
        input.set_value("");
        let Some(file) = file else {
            return;
        };
        let media_type = file.type_();
        let problem = photo_problem_of(&media_type, file.size());
        on_error.run(problem.map(str::to_string));
        if problem.is_some() {
            return;
        }
        let Ok(url) = Url::create_object_url_with_blob(&file) else {
            return;
        };
        let kept = url.clone();
        created_urls.update_value(|urls| urls.push(kept));
        on_photo_change.run(url);
    };
    let remove_photo = move |_: ev::MouseEvent| {
        on_error.run(None);
        on_photo_change.run(String::new());
    };
    let image = move || {
        let is_shown = has_photo.get();
        is_shown.then(|| view! { <AvatarImage src=photo attr:alt="" /> })
    };
    let remove_button = move || {
        let is_shown = has_photo.get();
        is_shown.then(|| {
            view! {
                <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=remove_photo>
                    "Remove"
                </Button>
            }
        })
    };
    view! {
        <SettingsRow
            label="Photo"
            line=|| "PNG, JPEG or WebP under 2 MB, shown on your tasks and comments"
        >
            <div class="flex items-center gap-3">
                <Avatar class="size-11" seed=seed>
                    {image}
                </Avatar>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=open_picker
                    attr:aria-describedby=described_by
                >
                    <ImageUpIcon />
                    "Upload photo"
                </Button>
                {remove_button}
                <input
                    node_ref=picker
                    type="file"
                    accept=accept
                    tabindex="-1"
                    aria-hidden="true"
                    class="sr-only"
                    on:change=pick_photo
                />
            </div>
            <ErrorPresence id=presence_id error=error />
        </SettingsRow>
    }
}

#[component]
pub fn BioRow(
    #[prop(into)] value: Signal<String>,
    max_length: usize,
    #[prop(into)] on_value_change: Callback<String>,
) -> impl IntoView {
    let field_id = use_id();
    let count_id = use_id();
    let label_for = field_id.clone();
    let described_by = count_id.clone();
    let max_length_text = max_length.to_string();
    let count_text = move || {
        let length = value.with(|text| utf16_length_of(text));
        format!("{length} of {max_length}")
    };
    view! {
        <div class="flex flex-col gap-2 px-4 py-3">
            <div class="flex items-baseline justify-between gap-3">
                <label for=label_for class="text-[13px] font-medium">
                    "Bio"
                </label>
                <span id=count_id class="text-muted-foreground text-xs tabular-nums">
                    {count_text}
                </span>
            </div>
            <p class="text-muted-foreground -mt-1.5 text-xs">
                "Two lines on your profile card, plain text"
            </p>
            <Textarea
                value=value
                on_value_change=on_value_change
                attr:id=field_id
                attr:rows="2"
                attr:maxlength=max_length_text
                attr:aria-describedby=described_by
            />
        </div>
    }
}
