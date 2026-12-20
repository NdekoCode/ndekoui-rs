use dioxus::prelude::*;
use ndekoui_dioxus::icons::CircleUserRoundIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::use_file_upload::{FileUploadOptions, use_file_upload};
use crate::components::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::image_upload::{id_of, name_of, preview_of, row_variants_of};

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

/// An image picker: a square preview, an upload button whose label says
/// what a press does next, and the picked file's name with a remove link.
#[component]
pub fn Button51() -> Element {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files.read();
    let preview_url = preview_of(&files);
    let file_name = name_of(&files);
    let image_id = id_of(&files);
    let has_image = image_id.is_some();
    let has_file_name = file_name.is_some();
    // The leaving row keeps the last name, as motion keeps a leaving
    // element's last content.
    let mut kept_name = use_hook(|| CopyValue::new(String::new()));
    if let Some(name) = file_name {
        kept_name.set(name);
    }
    let shown_name = kept_name.cloned();
    let should_reduce_motion = use_prefers_reduced_motion();
    let label_variants = label_variants_of(should_reduce_motion());
    let row_variants = row_variants_of(should_reduce_motion());
    let label = upload_label_of(has_image);
    let swap = use_swap(&label, |label: &&'static str| *label);
    let swap_rows = swap.rows();
    let row = use_presence(has_file_name, row_variants);
    let remove_label = remove_label_of(&shown_name);
    let remove_image = move |_| {
        let Some(id) = image_id.clone() else {
            return;
        };
        actions.remove_file(&id);
    };
    rsx! {
        div { class: "flex flex-col items-center",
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
                        AnimatedSize {
                            axis: SizeAxis::Width,
                            r#as: AnimatedSizeAs::Span,
                            content_class: "relative flex",
                            for row in swap_rows {
                                SwapRow {
                                    key: "{row.key}",
                                    label: row.item,
                                    presence: row.presence,
                                    motion: label_variants,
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
            if row.is_mounted() {
                div {
                    class: "-mx-1 -mb-1 overflow-hidden",
                    style: row.style(),
                    "data-ndekoui-presence": row.mark(),
                    onmounted: move |event| row.on_mounted(event),
                    div { class: "inline-flex gap-2 px-1 pt-2 pb-1 text-xs",
                        p {
                            class: "text-muted-foreground truncate",
                            aria_live: "polite",
                            "{shown_name}"
                        }
                        Button {
                            variant: ButtonVariant::Link,
                            size: ButtonSize::Sm,
                            onclick: remove_image,
                            aria_label: remove_label,
                            class: "text-destructive-ink h-auto px-0",
                            "Remove"
                        }
                    }
                }
            }
        }
    }
}

/// One label of the swap, entering and leaving its place.
#[component]
fn SwapRow(label: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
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

/// The parts this component shares with others of its category.
pub mod parts;
