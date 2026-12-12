use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, ImagePlusIcon, XIcon};
use ndekoui_leptos::use_id;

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
fn CoverImage() -> impl IntoView {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files;
    let preview = move || files.with(|files| preview_of(files));
    let has_image = move || preview().is_some();
    let remove_cover = move |_| {
        let id = files.with_untracked(|files| id_of(files));
        let Some(id) = id else {
            return;
        };
        actions.remove_file(&id);
    };
    let open_file_dialog = move |_| actions.open_file_dialog();
    view! {
        <div class="bg-foreground/[0.05] relative h-32 overflow-hidden">
            {move || {
                preview()
                    .map(|url| {
                        let style = cover_style_of(&url);
                        view! {
                            <div
                                role="img"
                                aria-label="Cover image"
                                style=style
                                class="size-full bg-cover bg-center"
                            ></div>
                        }
                    })
            }}
            <div class="absolute inset-0 flex items-center justify-center gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Icon
                    on_click=open_file_dialog
                    attr:aria-label=move || cover_action_label_of(has_image())
                >
                    <ImagePlusIcon />
                </Button>
                <Show when=has_image>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Icon
                        on_click=remove_cover
                        attr:aria-label="Remove cover image"
                    >
                        <XIcon />
                    </Button>
                </Show>
            </div>
            <input
                type="file"
                accept=actions.accept()
                multiple=actions.multiple()
                node_ref=actions.input_ref()
                on:change=move |event| actions.handle_file_change(&event)
                class="sr-only"
                aria-label="Upload cover image file"
            />
        </div>
    }
}

/// The round profile picture, with a button over it to pick a new one.
#[component]
fn ProfilePicture() -> impl IntoView {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files;
    let preview = Signal::derive(move || files.with(|files| preview_of(files)));
    let open_file_dialog = move |_| actions.open_file_dialog();
    view! {
        <div class="relative -mt-10 size-20">
            <Avatar seed="Amara Okafor" class="ring-card size-20 ring-4">
                <AvatarImage src=preview attr:alt="Profile picture" />
            </Avatar>
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                size=ButtonSize::Icon
                on_click=open_file_dialog
                attr:aria-label="Change profile picture"
                class="absolute inset-0 m-auto"
            >
                <ImagePlusIcon />
            </Button>
            <input
                type="file"
                accept=actions.accept()
                multiple=actions.multiple()
                node_ref=actions.input_ref()
                on:change=move |event| actions.handle_file_change(&event)
                class="sr-only"
                aria-label="Upload profile picture file"
            />
        </div>
    }
}

/// The profile's fields: names, username, website and biography.
#[component]
fn ProfileForm(id: String, limit: CharacterLimit) -> impl IntoView {
    let first_name_id = format!("{id}-first-name");
    let last_name_id = format!("{id}-last-name");
    let username_id = format!("{id}-username");
    let username_status_id = format!("{username_id}-status");
    let website_id = format!("{id}-website");
    let bio_id = format!("{id}-bio");
    let counter_id = format!("{id}-counter");
    let character_count = limit.character_count;
    let remaining = move || {
        let count = character_count.get();
        limit.max_length.saturating_sub(count)
    };
    view! {
        <form class="flex flex-col gap-4 px-6 pt-4 pb-6">
            <div class="flex flex-col gap-4 sm:flex-row">
                <div class="grid flex-1 gap-2">
                    <Label attr:r#for=first_name_id.clone()>"First name"</Label>
                    <Input
                        id=first_name_id
                        attr:autocomplete="given-name"
                        default_value="Amara"
                        attr:required=true
                    />
                </div>
                <div class="grid flex-1 gap-2">
                    <Label attr:r#for=last_name_id.clone()>"Last name"</Label>
                    <Input
                        id=last_name_id
                        attr:autocomplete="family-name"
                        default_value="Okafor"
                        attr:required=true
                    />
                </div>
            </div>
            <div class="grid gap-2">
                <Label attr:r#for=username_id.clone()>"Username"</Label>
                <div class="relative">
                    <Input
                        id=username_id
                        attr:autocomplete="username"
                        default_value="amara-okafor"
                        aria_describedby=username_status_id.clone()
                        class="peer pe-8"
                        attr:required=true
                    />
                    <span class=USERNAME_MARK>
                        <CheckIcon class="text-success-foreground size-4" />
                    </span>
                    <span id=username_status_id class="sr-only">
                        "This username is available."
                    </span>
                </div>
            </div>
            <div class="grid gap-2">
                <Label attr:r#for=website_id.clone()>"Website"</Label>
                <div class="flex">
                    <span class=WEBSITE_PREFIX>"https://"</span>
                    <Input
                        id=website_id
                        attr:r#type="text"
                        attr:autocomplete="url"
                        default_value="amara.design"
                        attr:placeholder="yourwebsite.com"
                        class="-ms-px rounded-s-none shadow-none focus-visible:z-10"
                    />
                </div>
            </div>
            <div class="grid gap-2">
                <Label attr:r#for=bio_id.clone()>"Biography"</Label>
                <Textarea
                    attr:id=bio_id
                    attr:placeholder="A few sentences about you"
                    value=limit.value
                    attr:maxlength=limit.max_length
                    on:input=move |event| limit.handle_change(&event)
                    attr:aria-describedby=counter_id.clone()
                />
                <p
                    id=counter_id
                    role="status"
                    class="text-muted-foreground text-end text-xs tabular-nums"
                >
                    {move || remaining_label_of(remaining())}
                </p>
            </div>
        </form>
    }
}

/// A profile editor: cover and picture uploads over the profile's fields,
/// with a counter on the biography.
#[component]
pub fn Dialog19() -> impl IntoView {
    let id = StoredValue::new(use_id());
    let limit = use_character_limit(CharacterLimitOptions {
        max_length: BIO_MAX_LENGTH,
        initial_value: INITIAL_BIO.to_string(),
    });
    let trigger_class = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let cancel_class = StoredValue::new(button_variants(ButtonVariant::Outline, ButtonSize::Lg));
    let save_class = StoredValue::new(button_variants(ButtonVariant::Default, ButtonSize::Lg));
    view! {
        <Dialog>
            <DialogTrigger class=trigger_class>"Edit profile"</DialogTrigger>
            <DialogContent
                animate_size=false
                class="overflow-hidden p-0"
                content_class="max-h-[calc(100dvh-2rem)] gap-0"
            >
                <DialogHeader class="px-6 pt-6 pr-12 pb-4">
                    <DialogTitle>"Edit profile"</DialogTitle>
                    <DialogDescription class="sr-only">
                        "Change your pictures, your name, your username and your biography."
                    </DialogDescription>
                </DialogHeader>
                <div class="min-h-0 flex-1 overflow-y-auto">
                    <CoverImage />
                    <div class="px-6">
                        <ProfilePicture />
                    </div>
                    <ProfileForm id=id.get_value() limit=limit />
                </div>
                <DialogFooter class="px-6 pt-4 pb-6">
                    <DialogClose class=cancel_class.get_value()>"Cancel"</DialogClose>
                    <DialogClose class=save_class.get_value()>"Save changes"</DialogClose>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
