use leptos::prelude::*;
use ndekoui_leptos::icons::{CircleUserRoundIcon, XIcon};
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_file_upload::{FileUploadOptions, use_file_upload};
use crate::components::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::image_upload::{id_of, kept_name_of, name_of, preview_of, row_variants_of};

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
pub fn Button52() -> impl IntoView {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files;
    let should_reduce_motion = use_prefers_reduced_motion();
    let pop_variants = Signal::derive(move || pop_variants_of(should_reduce_motion.get()));
    let row_variants = Signal::derive(move || row_variants_of(should_reduce_motion.get()));
    let preview_url = move || files.with(|files| preview_of(files));
    let has_image = Signal::derive(move || files.with(|files| !files.is_empty()));
    let file_name = Signal::derive(move || files.with(|files| name_of(files)));
    let has_file_name = Signal::derive(move || file_name.with(Option::is_some));
    let kept_name = Memo::new(move |previous: Option<&String>| {
        let current = file_name.get();
        kept_name_of(current, previous)
    });
    let pop = use_presence(has_image, pop_variants);
    let row = use_presence(has_file_name, row_variants);
    let remove_image = move |_| {
        let id = files.with_untracked(|files| id_of(files));
        let Some(id) = id else {
            return;
        };
        actions.remove_file(&id);
    };
    let open_file_dialog = move |_| actions.open_file_dialog();
    view! {
        <div class="flex flex-col items-center">
            <div class="relative inline-flex">
                <Button
                    variant=ButtonVariant::Outline
                    class="size-16 overflow-hidden p-0"
                    on_click=open_file_dialog
                    attr:aria-label=move || avatar_action_of(has_image.get())
                >
                    <Avatar class="size-full bg-transparent ring-0">
                        {move || {
                            preview_url()
                                .map(|url| {
                                    view! {
                                        <AvatarImage src=url attr:alt="Preview of uploaded image" />
                                    }
                                })
                        }}
                        <AvatarFallback class="bg-transparent">
                            <CircleUserRoundIcon class="opacity-60" />
                        </AvatarFallback>
                    </Avatar>
                </Button>
                <Show when=move || pop.is_mounted()>
                    <span
                        class="absolute -end-1 -top-1 flex"
                        style=move || pop.style()
                        node_ref=pop.node()
                    >
                        <Button
                            size=ButtonSize::Icon
                            on_click=remove_image
                            attr:aria-label="Remove image"
                            class="border-background size-6 border-2 ring-0"
                        >
                            <XIcon class="size-3.5" />
                        </Button>
                    </span>
                </Show>
                <input
                    type="file"
                    accept=actions.accept()
                    multiple=actions.multiple()
                    node_ref=actions.input_ref()
                    on:change=move |event| actions.handle_file_change(&event)
                    class="sr-only"
                    aria-label="Upload image file"
                    tabindex="-1"
                />
            </div>
            <Show when=move || row.is_mounted()>
                <p
                    class="text-muted-foreground overflow-hidden text-xs"
                    style=move || row.style()
                    node_ref=row.node()
                >
                    <span class="block pt-2">{move || kept_name.get()}</span>
                </p>
            </Show>
        </div>
    }
}
