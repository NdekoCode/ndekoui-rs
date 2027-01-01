use gpui::Role;
use ndekoui_gpui::icons::{CheckIcon, ImagePlusIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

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

fn website_prefix_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .bg(theme().foreground.opacity(0.03))
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .flex()
        .items_center()
        .rounded_l(theme().radius_md)
        .px_2p5()
        .text_size(px(13.0))
        .dark(|look| look.ring_color(theme().foreground.opacity(0.15)))
}

fn username_mark_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .flex()
        .items_center()
        .pr_2p5()
        .peer_data("peer", "disabled", |look| look.opacity(0.5))
}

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

fn cover_style_of(url: &str) -> Look {
    Look::new().picture(url)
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

struct CoverImage {
    key: Key,
}

component!(CoverImage);

impl CoverImage {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CoverImage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = FileUploadOptions {
            accept: ACCEPTED_TYPES.to_owned(),
            ..FileUploadOptions::default()
        };
        let (upload, actions) = use_file_upload(window, cx, options);
        let files = upload.files.read();
        let preview = preview_of(&files);
        let image_id = id_of(&files);
        let has_image = preview.is_some();
        let remove_cover = {
            let actions = actions.clone();
            move |_| {
                let Some(id) = image_id.clone() else {
                    return;
                };
                actions.remove_file(&id);
            }
        };
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.05))
                    .relative()
                    .h_32()
                    .overflow_hidden(),
            )
            .when_some(preview, |parent, url| {
                parent.child(
                    div()
                        .look(cn([
                            cover_style_of(&url),
                            Look::new().size_full().object_fit(ObjectFit::Cover),
                        ]))
                        .role(Role::Image)
                        .aria_label("Cover image"),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap_2(),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Icon)
                            .on_click(move |_| actions.open_file_dialog())
                            .aria_label(cover_action_label_of(has_image))
                            .child(ImagePlusIcon::new()),
                    )
                    .when(has_image, |parent| {
                        parent.child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Icon)
                                .on_click(remove_cover)
                                .aria_label("Remove cover image")
                                .child(XIcon::new()),
                        )
                    }),
            )
    }
}

struct ProfilePicture {
    key: Key,
}

component!(ProfilePicture);

impl ProfilePicture {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ProfilePicture {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = FileUploadOptions {
            accept: ACCEPTED_TYPES.to_owned(),
            ..FileUploadOptions::default()
        };
        let (upload, actions) = use_file_upload(window, cx, options);
        let files = upload.files.read();
        let preview = preview_of(&files);
        div()
            .look(Look::new().relative().mt_neg_10().size_20())
            .child(
                Avatar::new()
                    .look(Look::new().ring(px(4.0), theme().card).size_20())
                    .seed("Amara Okafor")
                    .child(
                        AvatarImage::new()
                            .when_some(preview, |parent, src| parent.src(src))
                            .alt("Profile picture"),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().absolute().inset_0().m_auto())
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Icon)
                    .on_click(move |_| actions.open_file_dialog())
                    .aria_label("Change profile picture")
                    .child(ImagePlusIcon::new()),
            )
    }
}

struct ProfileForm {
    key: Key,
    id: String,
    limit: CharacterLimit,
}

component!(ProfileForm);

impl ProfileForm {
    #[track_caller]
    pub fn new(limit: CharacterLimit) -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            limit,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }
}

impl RenderOnce for ProfileForm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { id, limit, .. } = self;

        let first_name_id = format!("{id}-first-name");
        let last_name_id = format!("{id}-last-name");
        let username_id = format!("{id}-username");
        let website_id = format!("{id}-website");
        let bio_id = format!("{id}-bio");
        let character_count = (limit.character_count)();
        let remaining = limit.max_length.saturating_sub(character_count);
        let remaining_label = remaining_label_of(remaining);
        div()
            .look(Look::new().flex().flex_col().gap_4().px_6().pt_4().pb_6())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .sm(|look| look.flex_row()),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().flex_1().gap_2())
                            .child(
                                Label::new()
                                    .r#for(first_name_id.clone())
                                    .child("First name"),
                            )
                            .child(
                                Input::new()
                                    .id(first_name_id)
                                    .default_value("Amara")
                                    .required(true),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().flex_1().gap_2())
                            .child(Label::new().r#for(last_name_id.clone()).child("Last name"))
                            .child(
                                Input::new()
                                    .id(last_name_id)
                                    .default_value("Okafor")
                                    .required(true),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().gap_2())
                    .child(Label::new().r#for(username_id.clone()).child("Username"))
                    .child(
                        div()
                            .look(Look::new().relative())
                            .child(
                                Input::new()
                                    .look(Look::new().peer("peer").pr_8())
                                    .id(username_id)
                                    .default_value("amara-okafor")
                                    .required(true),
                            )
                            .child(div().look(username_mark_look()).child(
                                CheckIcon::new().look(
                                    Look::new().text_color(theme().success_foreground).size_4(),
                                ),
                            ))
                            .child(
                                div()
                                    .look(Look::new().sr_only())
                                    .child("This username is available."),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().gap_2())
                    .child(Label::new().r#for(website_id.clone()).child("Website"))
                    .child(
                        div()
                            .look(Look::new().flex())
                            .child(div().look(website_prefix_look()).child("https://"))
                            .child(
                                Input::new()
                                    .look(
                                        Look::new()
                                            .ml_neg_px()
                                            .rounded_l_none()
                                            .shadow_none()
                                            .focus_visible(|look| look.z(10)),
                                    )
                                    .id(website_id)
                                    .r#type("text")
                                    .default_value("amara.design")
                                    .placeholder("yourwebsite.com"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().gap_2())
                    .child(Label::new().r#for(bio_id.clone()).child("Biography"))
                    .child(
                        Textarea::new()
                            .id(bio_id)
                            .placeholder("A few sentences about you")
                            .value(limit.value.to_string())
                            .maxlength(limit.max_length)
                            .on_input(move |event: FormEvent| limit.handle_change(&event)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_right()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .role(Role::Status)
                            .child(remaining_label),
                    ),
            )
    }
}

pub struct Dialog19 {
    key: Key,
}

component!(Dialog19);
ndekoui_gpui::default_new!(Dialog19);

#[allow(dead_code)]
impl Dialog19 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dialog19 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let limit = use_character_limit(
            window,
            cx,
            CharacterLimitOptions {
                max_length: BIO_MAX_LENGTH,
                initial_value: INITIAL_BIO.to_string(),
            },
        );
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let cancel_look = button_variants(ButtonVariant::Outline, ButtonSize::Lg);
        let save_look = button_variants(ButtonVariant::Default, ButtonSize::Lg);
        Dialog::new()
            .child(DialogTrigger::new().look(trigger_look).child("Edit profile"))
            .child(
                DialogContent::new()
                    .look(Look::new().overflow_hidden().p_0())
                    .animate_size(false)
                    .content_look(Look::new().max_h(vh(100.0) + px(-32.0)).gap_0())
                    .child(
                        DialogHeader::new()
                            .look(Look::new().px_6().pt_6().pr_12().pb_4())
                            .child(DialogTitle::new().child("Edit profile"))
                            .child(
                                DialogDescription::new()
                                    .look(Look::new().sr_only())
                                    .child(
                                        "Change your pictures, your name, your username and your biography.",
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().min_h_0().flex_1().overflow_y_scroll())
                            .child(CoverImage::new())
                            .child(
                                div().look(Look::new().relative().px_6()).child(ProfilePicture::new()),
                            )
                            .child(ProfileForm::new(limit).id(id)),
                    )
                    .child(
                        DialogFooter::new()
                            .look(Look::new().px_6().pt_4().pb_6())
                            .child(DialogClose::new().look(cancel_look).child("Cancel"))
                            .child(
                                DialogClose::new().look(save_look).child("Save changes"),
                            ),
                    ),
            )
    }
}
