use leptos::prelude::*;
use ndekoui_leptos::icons::CircleUserRoundIcon;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_file_upload::{FileUploadOptions, use_file_upload};
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::image_upload::{id_of, kept_name_of, name_of, preview_of, row_variants_of};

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
pub fn Button51() -> impl IntoView {
    let options = FileUploadOptions {
        accept: ACCEPTED_TYPES.to_owned(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let files = upload.files;
    let should_reduce_motion = use_prefers_reduced_motion();
    let label_variants = Signal::derive(move || label_variants_of(should_reduce_motion.get()));
    let row_variants = Signal::derive(move || row_variants_of(should_reduce_motion.get()));
    let preview_url = move || files.with(|files| preview_of(files));
    let has_image = move || files.with(|files| !files.is_empty());
    let label = Signal::derive(move || upload_label_of(has_image()));
    let swap = use_swap(label, |label: &&'static str| *label);
    let file_name = Signal::derive(move || files.with(|files| name_of(files)));
    let has_file_name = Signal::derive(move || file_name.with(Option::is_some));
    let kept_name = Memo::new(move |previous: Option<&String>| {
        let current = file_name.get();
        kept_name_of(current, previous)
    });
    let row = use_presence(has_file_name, row_variants);
    let remove_label = move || remove_label_of(&kept_name.get());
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
                    <Button on_click=open_file_dialog attr:aria-haspopup="dialog">
                        <AnimatedSize
                            axis=SizeAxis::Width
                            r#as=AnimatedSizeAs::Span
                            content_class="relative flex"
                        >
                            <For each=move || swap.rows() key=|row| row.key let:row>
                                <SwapRow label=row.item presence=row.presence motion=label_variants />
                            </For>
                        </AnimatedSize>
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
            <Show when=move || row.is_mounted()>
                <div
                    class="-mx-1 -mb-1 overflow-hidden"
                    style=move || row.style()
                    node_ref=row.node()
                >
                    <div class="inline-flex gap-2 px-1 pt-2 pb-1 text-xs">
                        <p class="text-muted-foreground truncate" aria-live="polite">
                            {move || kept_name.get()}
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
                </div>
            </Show>
        </div>
    }
}

/// One label of the swap, entering and leaving its place.
#[component]
fn SwapRow(
    label: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>{label}</span>
    }
}
