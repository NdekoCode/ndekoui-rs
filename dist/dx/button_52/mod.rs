use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleUserRoundIcon, XIcon};
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::use_file_upload::{FileUploadOptions, use_file_upload};
use crate::components::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::image_upload::{id_of, name_of, preview_of, row_variants_of};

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

/// A round avatar button: the picked image shows inside it, a remove badge
/// pops in at its corner, and the file's name opens below it.
#[component]
pub fn Button52() -> Element {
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
    let pop_variants = pop_variants_of(should_reduce_motion());
    let row_variants = row_variants_of(should_reduce_motion());
    let pop = use_presence(has_image, pop_variants);
    let row = use_presence(has_file_name, row_variants);
    let remove_image = move |_| {
        let Some(id) = image_id.clone() else {
            return;
        };
        actions.remove_file(&id);
    };
    rsx! {
        div { class: "flex flex-col items-center",
            div { class: "relative inline-flex",
                Button {
                    variant: ButtonVariant::Outline,
                    class: "size-16 overflow-hidden p-0",
                    onclick: move |_| actions.open_file_dialog(),
                    aria_label: avatar_action_of(has_image),
                    Avatar { class: "size-full bg-transparent ring-0",
                        if let Some(url) = preview_url {
                            AvatarImage { src: url, alt: "Preview of uploaded image" }
                        }
                        AvatarFallback { class: "bg-transparent",
                            CircleUserRoundIcon { class: "opacity-60" }
                        }
                    }
                }
                if pop.is_mounted() {
                    span {
                        class: "absolute -end-1 -top-1 flex",
                        style: pop.style(),
                        "data-ndekoui-presence": pop.mark(),
                        onmounted: move |event| pop.on_mounted(event),
                        Button {
                            size: ButtonSize::Icon,
                            onclick: remove_image,
                            aria_label: "Remove image",
                            class: "border-background size-6 border-2 ring-0",
                            XIcon { class: "size-3.5" }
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
            if row.is_mounted() {
                p {
                    class: "text-muted-foreground overflow-hidden text-xs",
                    style: row.style(),
                    "data-ndekoui-presence": row.mark(),
                    onmounted: move |event| row.on_mounted(event),
                    span { class: "block pt-2", "{shown_name}" }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
