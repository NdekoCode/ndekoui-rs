use leptos::prelude::*;
use ndekoui_leptos::icons::CircleUserRoundIcon;
use ndekoui_leptos::motion::{
    CubicBezier, MeasuredSize, PresenceMotion, PresenceRow, SizeAxis, Target, Transition,
    size_style, use_measured_size, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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
pub fn FileUpload01() -> impl IntoView {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files;
    let label_box = use_measured_size();
    let should_reduce_motion = use_prefers_reduced_motion();
    let label_motion = Signal::derive(move || label_variants_of(should_reduce_motion.get()));
    let preview_url = move || files.with(|files| preview_of(files));
    let file_name = move || files.with(|files| name_of(files));
    let label = Signal::derive(move || {
        let has_image = files.with(|files| !files.is_empty());
        upload_label_of(has_image)
    });
    let swap = use_swap(label, |label: &&'static str| *label);
    let width_style = move || {
        let transition = resize_transition_of(should_reduce_motion.get());
        width_style_of(label_box.size(), &transition)
    };
    let remove_image = move |_| {
        let id = files.with_untracked(|files| id_of(files));
        let Some(id) = id else {
            return;
        };
        actions.remove_file(&id);
    };
    view! {
        <div class="flex flex-col items-center gap-2">
            <div class="inline-flex items-center gap-2 align-top">
                <Avatar class="rounded-md">
                    {move || {
                        preview_url()
                            .map(|url| {
                                view! {
                                    <AvatarImage src=url attr:alt="Preview of uploaded image" />
                                }
                            })
                    }}
                    <AvatarFallback>
                        <CircleUserRoundIcon class="opacity-60" />
                    </AvatarFallback>
                </Avatar>
                <div class="relative inline-block">
                    <Button
                        on_click=move |_| actions.open_file_dialog()
                        attr:aria-haspopup="dialog"
                    >
                        <span class="flex overflow-hidden" style=width_style>
                            <span node_ref=label_box.node() class="relative flex w-max shrink-0">
                                <For each=move || swap.rows() key=|row| row.key let:row>
                                    <LabelRow
                                        label=row.item
                                        presence=row.presence
                                        motion=label_motion
                                    />
                                </For>
                            </span>
                        </span>
                    </Button>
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
            </div>
            {move || {
                file_name()
                    .map(|name| {
                        let remove_label = format!("Remove {name}");
                        view! {
                            <div class="inline-flex gap-2 text-xs">
                                <p class="text-muted-foreground truncate" aria-live="polite">
                                    {name}
                                </p>
                                <Button
                                    variant=ButtonVariant::Link
                                    size=ButtonSize::Sm
                                    on_click=remove_image
                                    attr:aria-label=remove_label
                                    class="text-destructive-ink h-auto px-0"
                                >
                                    "Remove"
                                </Button>
                            </div>
                        }
                    })
            }}
        </div>
    }
}

/// One label of the button, entering and leaving its place.
#[component]
fn LabelRow(
    label: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {label}
        </span>
    }
}
