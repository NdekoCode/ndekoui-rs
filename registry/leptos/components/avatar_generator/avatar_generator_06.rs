use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{ImageUpIcon, RefreshCwIcon, Trash2Icon};

use crate::components::hooks::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::ui::avatar_art::{ArtOptions, ArtStyle, AvatarArt};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::art_option::{ArtOption, CARD, ENTER};

const FACES_SHOWN: usize = 8;

const SAVE_MS: u64 = 900;

const DONE_MS: u64 = 1400;

const MOST_BYTES: u64 = 2 * 1024 * 1024;

const DROP_ZONE: &str = "hover:bg-foreground/[0.03] focus-visible:ring-ring/30 flex min-h-40 w-full cursor-pointer flex-col items-center justify-center gap-1.5 rounded-lg border border-dashed border-foreground/20 px-4 text-center outline-none transition-colors duration-150 focus-visible:ring-[3px] data-dragging:border-primary data-dragging:bg-primary/5";

fn art_at(page: usize, index: usize) -> ArtOptions {
    let number = page * FACES_SHOWN + index;
    let style = match index % 4 {
        3 => ArtStyle::Critter,
        _ => ArtStyle::Face,
    };
    ArtOptions::new(format!("profile {number}"), style)
}

fn upload_options() -> FileUploadOptions {
    FileUploadOptions {
        accept: "image/*".to_string(),
        max_size: Some(MOST_BYTES),
        ..FileUploadOptions::default()
    }
}

fn preview_of(files: &[FileWithPreview]) -> Option<String> {
    files.first()?.preview.clone()
}

fn source_segments() -> Vec<Segment> {
    vec![
        Segment::new("pick", "Pick one"),
        Segment::new("upload", "Upload a photo"),
    ]
}

fn labels() -> MorphLabels {
    MorphLabels::new("Save profile", "Saving", "Saved")
}

fn name_problem_of(name: &str) -> &'static str {
    if name.trim().is_empty() {
        return "Write the name your team will see";
    }
    ""
}

#[component]
pub fn AvatarGenerator06() -> impl IntoView {
    let (upload, actions) = use_file_upload(upload_options());
    let files = upload.files;
    let errors = upload.errors;
    let is_dragging = upload.is_dragging;
    let source = RwSignal::new("pick".to_string());
    let page = RwSignal::new(0_usize);
    let chosen = RwSignal::new(art_at(0, 0));
    let name = RwSignal::new("Aurelio Conti".to_string());
    let problem = RwSignal::new("");
    let state = RwSignal::new(MorphState::Idle);
    let is_uploading = move || source.with(|source| source == "upload");
    let photo = Signal::derive(move || {
        let photo = files.with(|files| preview_of(files));
        photo.filter(|_| is_uploading())
    });
    let has_photo = move || photo.with(Option::is_some);
    let is_missing = Signal::derive(move || is_uploading() && !has_photo());
    let upload_problem = move || errors.with(|errors| errors.first().cloned());

    Effect::new(move |_| match state.get() {
        MorphState::Idle => {}
        MorphState::Busy => {
            let timer = start_timeout(move || state.set(MorphState::Done), SAVE_MS);
            on_cleanup(move || timer.clear());
        }
        MorphState::Done => {
            let timer = start_timeout(move || state.set(MorphState::Idle), DONE_MS);
            on_cleanup(move || timer.clear());
        }
    });

    let save = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let found = name.with_untracked(|name| name_problem_of(name));
        problem.set(found);
        let is_idle = state.get_untracked() == MorphState::Idle;
        let is_ready = found.is_empty() && !is_missing.get_untracked();
        if is_idle && is_ready {
            state.set(MorphState::Busy);
        }
    };
    let picture = move || {
        let Some(photo) = photo.get() else {
            return view! {
                <AvatarArt options=chosen label="Your avatar" class="size-16 shrink-0" />
            }
            .into_any();
        };
        view! {
            <img
                src=photo
                alt="Your photo"
                class=cn(&["size-16 shrink-0 rounded-full object-cover", ENTER])
            />
        }
        .into_any()
    };
    let faces = move || {
        let shown = page.get();
        let face_view = move |index: usize| {
            let is_selected = Signal::derive(move || chosen.get() == art_at(shown, index));
            view! {
                <ArtOption
                    options=Signal::stored(art_at(shown, index))
                    label=format!("Avatar {}", index + 1)
                    shows_label=false
                    class="size-14"
                    is_selected=is_selected
                    on_pick=move |_: ()| chosen.set(art_at(shown, index))
                />
            }
        };
        view! {
            <div
                role="group"
                aria-label="Avatars"
                class=cn(&["grid grid-cols-4 gap-1", ENTER])
            >
                {(0..FACES_SHOWN).map(face_view).collect_view()}
            </div>
        }
    };
    let picker = move || {
        view! {
            <div class="flex flex-col gap-2">
                {faces}
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    class="text-muted-foreground self-start"
                    on_click=move |_: ev::MouseEvent| page.update(|page| *page += 1)
                >
                    <RefreshCwIcon />
                    "Show eight others"
                </Button>
            </div>
        }
    };
    let zone_text = move || match has_photo() {
        true => "Choose another photo",
        false => "Drop a photo or choose a file",
    };
    view! {
        <form
            aria-label="Profile"
            on:submit=save
            class=cn(&[CARD, "flex w-full max-w-md flex-col gap-5 p-5"])
        >
            <div class="flex items-center gap-4">
                {picture}
                <div class="flex min-w-0 flex-1 flex-col gap-1.5">
                    <label for="profile-name" class="text-[13px] font-medium">
                        "Display name"
                    </label>
                    <Input
                        id="profile-name"
                        attr:aria-invalid=move || (!problem.get().is_empty()).to_string()
                        aria_describedby="profile-name-problem"
                        value=name
                        on_value_change=move |next: String| {
                            name.set(next);
                            problem.set("");
                        }
                    />
                    <p
                        id="profile-name-problem"
                        role="alert"
                        class="text-destructive-ink text-xs empty:hidden"
                    >
                        {move || Some(problem.get()).filter(|problem| !problem.is_empty())}
                    </p>
                </div>
            </div>
            <Segments
                label="Where the picture comes from"
                value=source
                segments=source_segments()
                on_value_change=move |next: String| source.set(next)
            />
            <input
                type="file"
                accept=actions.accept()
                node_ref=actions.input_ref()
                on:change=move |event| actions.handle_file_change(&event)
                class="sr-only"
                aria-label="Photo file"
                tabindex="-1"
            />
            <Show when=is_uploading fallback=picker>
                <div class="flex flex-col gap-2">
                    <button
                        type="button"
                        class=DROP_ZONE
                        data-dragging=move || is_dragging.get().then_some("true")
                        on:click=move |_| actions.open_file_dialog()
                        on:dragenter=move |event| actions.handle_drag_enter(&event)
                        on:dragleave=move |event| actions.handle_drag_leave(&event)
                        on:dragover=move |event| actions.handle_drag_over(&event)
                        on:drop=move |event| actions.handle_drop(&event)
                    >
                        <ImageUpIcon class="text-muted-foreground size-5" />
                        <span class="text-[13px] font-medium">{zone_text}</span>
                        <span class="text-muted-foreground text-xs">
                            "Up to 2 MB, it stays on this page"
                        </span>
                    </button>
                    <p role="alert" class="text-destructive-ink text-xs empty:hidden">
                        {upload_problem}
                    </p>
                    <Show when=has_photo>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            class="text-muted-foreground self-start"
                            on_click=move |_: ev::MouseEvent| actions.clear_files()
                        >
                            <Trash2Icon />
                            "Remove the photo"
                        </Button>
                    </Show>
                </div>
            </Show>
            <MorphButton
                r#type="submit"
                class="w-full"
                state=state
                labels=Signal::stored(labels())
                disabled=is_missing
            />
        </form>
    }
}
