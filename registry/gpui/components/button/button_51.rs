use ndekoui_gpui::icons::CircleUserRoundIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_file_upload::{FileUploadOptions, use_file_upload};
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::image_upload::{id_of, name_of, preview_of, row_variants_of};

const ACCEPTED_TYPES: &str = "image/*";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LABEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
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

fn upload_label_of(has_image: bool) -> &'static str {
    if has_image {
        return "Change image";
    }
    "Upload image"
}

fn remove_label_of(file_name: &str) -> String {
    format!("Remove {file_name}")
}

pub struct Button51 {
    key: Key,
}

component!(Button51);
ndekoui_gpui::default_new!(Button51);

#[allow(dead_code)]
impl Button51 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button51 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = FileUploadOptions {
            accept: ACCEPTED_TYPES.to_owned(),
            ..FileUploadOptions::default()
        };
        let (upload, actions) = use_file_upload(window, cx, options);
        let files = upload.files.read();
        let preview_url = preview_of(&files);
        let file_name = name_of(&files);
        let image_id = id_of(&files);
        let has_image = image_id.is_some();
        let has_file_name = file_name.is_some();
        let kept_name = use_hook(window, cx, || CopyValue::new(String::new()));
        if let Some(name) = file_name {
            kept_name.set(name);
        }
        let shown_name = kept_name.cloned();
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let label_variants = label_variants_of(should_reduce_motion());
        let row_variants = row_variants_of(should_reduce_motion());
        let label = upload_label_of(has_image);
        let swap = use_swap(window, cx, &label, |label: &&'static str| *label);
        let swap_rows = swap.rows();
        let row = use_presence(window, cx, has_file_name, row_variants);
        let remove_label = remove_label_of(&shown_name);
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
            .look(Look::new().flex().flex_col().items_center())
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
                                    AnimatedSize::new()
                                        .axis(SizeAxis::Width)
                                        .r#as(AnimatedSizeAs::Span)
                                        .content_look(Look::new().relative().flex())
                                        .children(swap_rows.into_iter().map(|row| {
                                            SwapRow::new(row.presence, label_variants)
                                                .key(row.key)
                                                .label(row.item)
                                        })),
                                ),
                        ),
                    ),
            )
            .when(row.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new().mx_neg_1().mb_neg_1().overflow_hidden(),
                            row.look(),
                        ]))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .gap_2()
                                        .px_1()
                                        .pt_2()
                                        .pb_1()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .truncate(),
                                        )
                                        .child(shown_name),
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
                                        .aria_label(remove_label)
                                        .child("Remove"),
                                ),
                        )
                        .carried(row),
                )
            })
    }
}

struct SwapRow {
    key: Key,
    label: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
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

impl RenderOnce for SwapRow {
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
