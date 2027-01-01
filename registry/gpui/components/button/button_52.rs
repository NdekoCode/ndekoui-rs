use ndekoui_gpui::icons::{CircleUserRoundIcon, XIcon};
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_file_upload::{FileUploadOptions, use_file_upload};
use crate::components::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::image_upload::{id_of, name_of, preview_of, row_variants_of};

const ACCEPTED_TYPES: &str = "image/*";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const POP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const POP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: POP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: POP_HIDDEN,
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

fn pop_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    POP_VARIANTS
}

fn avatar_action_of(has_image: bool) -> &'static str {
    if has_image {
        return "Change image";
    }
    "Upload image"
}

pub struct Button52 {
    key: Key,
}

component!(Button52);
ndekoui_gpui::default_new!(Button52);

#[allow(dead_code)]
impl Button52 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button52 {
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
        let pop_variants = pop_variants_of(should_reduce_motion());
        let row_variants = row_variants_of(should_reduce_motion());
        let pop = use_presence(window, cx, has_image, pop_variants);
        let row = use_presence(window, cx, has_file_name, row_variants);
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
                    .look(Look::new().relative().flex())
                    .child(
                        Button::new()
                            .look(Look::new().size_16().overflow_hidden().p_0())
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| actions.open_file_dialog())
                            .aria_label(avatar_action_of(has_image))
                            .child(
                                Avatar::new()
                                    .look(
                                        Look::new()
                                            .size_full()
                                            .bg(transparent_black())
                                            .ring_width(px(0.0)),
                                    )
                                    .when_some(preview_url, |parent, url| {
                                        parent.child(
                                            AvatarImage::new()
                                                .src(url)
                                                .alt("Preview of uploaded image"),
                                        )
                                    })
                                    .child(
                                        AvatarFallback::new()
                                            .look(Look::new().bg(transparent_black()))
                                            .child(
                                                CircleUserRoundIcon::new()
                                                    .look(Look::new().opacity(0.6)),
                                            ),
                                    ),
                            ),
                    )
                    .when(pop.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new().absolute().right_neg_1().top_neg_1().flex(),
                                    pop.look(),
                                ]))
                                .child(
                                    Button::new()
                                        .look(
                                            Look::new()
                                                .border_color(theme().background)
                                                .size_6()
                                                .border_2()
                                                .ring_width(px(0.0)),
                                        )
                                        .size(ButtonSize::Icon)
                                        .on_click(remove_image)
                                        .aria_label("Remove image")
                                        .child(XIcon::new().look(Look::new().size_3p5())),
                                )
                                .carried(pop),
                        )
                    }),
            )
            .when(row.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .overflow_hidden()
                                .text_xs()
                                .line_height(rems(1.0)),
                            row.look(),
                        ]))
                        .child(div().look(Look::new().block().pt_2()).child(shown_name))
                        .carried(row),
                )
            })
    }
}
