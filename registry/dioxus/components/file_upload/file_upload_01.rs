use dioxus::prelude::*;
use ndekoui_dioxus::icons::CircleUserRoundIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, MeasuredSize, PresenceMotion, PresenceRow, SizeAxis, Target, Transition,
    size_style, use_measured_size, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const ACCEPTED_TYPES: &str = "image/*";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const RESIZE_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const INSTANT_TRANSITION: Transition = Transition::Instant;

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

fn resize_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT_TRANSITION;
    }
    RESIZE_TRANSITION
}

fn upload_label_of(has_image: bool) -> &'static str {
    if has_image {
        return "Change image";
    }
    "Upload image"
}

/// The label's measured width with its transition, none before the label is
/// measured, as motion writes nothing for a width it does not have yet.
fn width_style_of(size: Option<MeasuredSize>, transition: &Transition) -> Option<String> {
    let measured = size?;
    let style = size_style(SizeAxis::Width, Some(measured), transition);
    Some(style)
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

/// A square avatar beside an upload button whose label swaps and resizes
/// once an image is chosen.
#[component]
pub fn FileUpload01() -> Element {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let label_box = use_measured_size();
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let label_motion = label_variants_of(reduce);
    let resize_transition = resize_transition_of(reduce);
    let files = upload.files.read();
    let preview_url = preview_of(&files);
    let file_name = name_of(&files);
    let image_id = id_of(&files);
    let has_image = image_id.is_some();
    let label = upload_label_of(has_image);
    let swap = use_swap(&label, |label: &&'static str| *label);
    let label_rows = swap.rows();
    let width_style = width_style_of(label_box.size(), &resize_transition);
    let remove_image = move |_| {
        let Some(id) = image_id.clone() else {
            return;
        };
        actions.remove_file(&id);
    };
    rsx! {
        div { class: "flex flex-col items-center gap-2",
            div { class: "inline-flex items-center gap-2 align-top",
                Avatar { class: "rounded-md",
                    if let Some(url) = preview_url {
                        AvatarImage { src: url, alt: "Preview of uploaded image" }
                    }
                    AvatarFallback {
                        CircleUserRoundIcon { class: "opacity-60" }
                    }
                }
                div { class: "relative inline-block",
                    Button {
                        onclick: move |_| actions.open_file_dialog(),
                        aria_haspopup: "dialog",
                        span { class: "flex overflow-hidden", style: width_style,
                            span {
                                class: "relative flex w-max shrink-0",
                                onresize: move |event| label_box.measure(event),
                                for row in label_rows {
                                    LabelRow {
                                        key: "{row.key}",
                                        label: row.item,
                                        presence: row.presence,
                                        motion: label_motion,
                                    }
                                }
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
                        aria_label: "Upload image file",
                        tabindex: "-1",
                    }
                }
            }
            if let Some(name) = file_name {
                div { class: "inline-flex gap-2 text-xs",
                    p {
                        class: "text-muted-foreground truncate",
                        aria_live: "polite",
                        "{name}"
                    }
                    Button {
                        variant: ButtonVariant::Link,
                        size: ButtonSize::Sm,
                        onclick: remove_image,
                        aria_label: "Remove {name}",
                        class: "text-destructive-ink h-auto px-0",
                        "Remove"
                    }
                }
            }
        }
    }
}

/// One label of the button, entering and leaving its place.
#[component]
fn LabelRow(label: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{label}"
        }
    }
}
