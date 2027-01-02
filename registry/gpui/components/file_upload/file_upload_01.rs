use ndekoui_gpui::icons::CircleUserRoundIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, SizeAxis, Target, Transition, use_measured_size,
    use_row_presence, use_size_look, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const ACCEPTED_TYPES: &str = "image/*";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LABEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const LABEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: LABEL_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: LABEL_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

const RESIZE_TRANSITION: Transition = Transition::spring(0.3, 0.0);

fn resize_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    RESIZE_TRANSITION
}

fn upload_label_of(has_image: bool) -> &'static str {
    if has_image {
        return "Change image";
    }
    "Upload image"
}

fn preview_of(files: &[FileWithPreview]) -> Option<String> {
    let image = files.first()?;
    image.preview.clone()
}

fn name_of(files: &[FileWithPreview]) -> Option<String> {
    let image = files.first()?;
    let name = image.file.name();
    Some(name)
}

fn id_of(files: &[FileWithPreview]) -> Option<String> {
    let image = files.first()?;
    let id = image.id.clone();
    Some(id)
}

pub struct FileUpload01 {
    key: Key,
}

component!(FileUpload01);
ndekoui_gpui::default_new!(FileUpload01);

#[allow(dead_code)]
impl FileUpload01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FileUpload01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = FileUploadOptions {
            accept: ACCEPTED_TYPES.to_owned(),
            ..FileUploadOptions::default()
        };
        let (upload, actions) = use_file_upload(window, cx, options);
        let label_box = use_measured_size(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let label_motion = label_variants_of(reduce);
        let resize_transition = resize_transition_of(reduce);
        let width_look = use_size_look(
            window,
            cx,
            SizeAxis::Width,
            label_box.size(),
            &resize_transition,
        );
        let files = upload.files.read();
        let preview_url = preview_of(&files);
        let file_name = name_of(&files);
        let image_id = id_of(&files);
        let has_image = image_id.is_some();
        let label = upload_label_of(has_image);
        let swap = use_swap(window, cx, &label, |label: &&'static str| *label);
        let label_rows = swap.rows();
        let remove_image = {
            let actions = actions.clone();
            move |_| {
                let Some(id) = image_id.clone() else {
                    return;
                };
                actions.remove_file(&id);
            }
        };
        div()
            .look(Look::new().flex().flex_col().items_center().gap_2())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        Avatar::new()
                            .look(Look::new().rounded(theme().radius_md))
                            .when_some(preview_url, |parent, url| {
                                parent.child(
                                    AvatarImage::new().src(url).alt("Preview of uploaded image"),
                                )
                            })
                            .child(
                                AvatarFallback::new().child(
                                    CircleUserRoundIcon::new().look(Look::new().opacity(0.6)),
                                ),
                            ),
                    )
                    .child(
                        div().look(Look::new().relative().block()).child(
                            Button::new()
                                .on_click(move |_| actions.open_file_dialog())
                                .aria_haspopup("dialog")
                                .child(
                                    div()
                                        .look(cn([
                                            Look::new().flex().overflow_hidden(),
                                            width_look,
                                        ]))
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .relative()
                                                        .flex()
                                                        .w_fit()
                                                        .flex_shrink_0(),
                                                )
                                                .children(label_rows.into_iter().map(|row| {
                                                    LabelRow::new(row.presence, label_motion)
                                                        .key(row.key)
                                                        .label(row.item)
                                                }))
                                                .child(label_box.probe()),
                                        ),
                                ),
                        ),
                    ),
            )
            .when_some(file_name, |parent, name| {
                parent.child(
                    div()
                        .look(Look::new().flex().gap_2().text_xs().line_height(rems(1.0)))
                        .child(
                            div()
                                .look(Look::new().text_color(theme().muted_foreground).truncate())
                                .child(name.clone()),
                        )
                        .child(
                            Button::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().destructive_ink)
                                        .h_auto()
                                        .px_0(),
                                )
                                .variant(ButtonVariant::Link)
                                .size(ButtonSize::Sm)
                                .on_click(remove_image)
                                .aria_label(format!("Remove {name}"))
                                .child("Remove"),
                        ),
                )
            })
    }
}

struct LabelRow {
    key: Key,
    label: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(LabelRow);

impl LabelRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            label: "",
            presence,
            motion,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for LabelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(label)
            .carried(presence)
    }
}
