use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{ImageUpIcon, RefreshCwIcon, Trash2Icon};

use crate::components::use_file_upload::{
    FileUploadOptions, FileWithPreview, use_file_upload,
};
use crate::components::avatar_art::{ArtOptions, ArtStyle, AvatarArt};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;
use crate::components::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::segments::{Segment, Segments};

use self::parts::art_option::{ArtOption, CARD, ENTER};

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
pub fn AvatarGenerator06() -> Element {
    let (upload, actions) = use_file_upload(upload_options());
    let mut source = use_signal(|| "pick".to_string());
    let mut page = use_signal(|| 0_usize);
    let mut chosen = use_signal(|| art_at(0, 0));
    let mut name = use_signal(|| "Aurelio Conti".to_string());
    let mut problem = use_signal(|| "");
    let mut state = use_signal(|| MorphState::Idle);
    let is_uploading = source() == "upload";
    let photo = preview_of(&upload.files.read()).filter(|_| is_uploading);
    let has_photo = photo.is_some();
    let is_missing = is_uploading && !has_photo;
    let upload_problem = upload.errors.read().first().cloned().unwrap_or_default();

    use_cleanup_effect(move || match state() {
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

    let save = move |event: FormEvent| {
        event.prevent_default();
        let found = name_problem_of(&name.peek());
        problem.set(found);
        let is_idle = *state.peek() == MorphState::Idle;
        let is_ready = found.is_empty() && !is_missing;
        if is_idle && is_ready {
            state.set(MorphState::Busy);
        }
    };
    rsx! {
        form { aria_label: "Profile", onsubmit: save, class: cn(&[CARD, "flex w-full max-w-md flex-col gap-5 p-5"]),
            div { class: "flex items-center gap-4",
                if let Some(photo) = photo {
                    img { src: photo, alt: "Your photo", class: cn(&["size-16 shrink-0 rounded-full object-cover", ENTER]) }
                } else {
                    AvatarArt { options: chosen(), label: "Your avatar", class: "size-16 shrink-0" }
                }
                div { class: "flex min-w-0 flex-1 flex-col gap-1.5",
                    label { r#for: "profile-name", class: "text-[13px] font-medium", "Display name" }
                    Input {
                        id: "profile-name",
                        aria_invalid: "{!problem().is_empty()}",
                        aria_describedby: "profile-name-problem",
                        value: name(),
                        on_value_change: move |next: String| {
                            name.set(next);
                            problem.set("");
                        },
                    }
                    p { id: "profile-name-problem", role: "alert", class: "text-destructive-ink text-xs empty:hidden", {problem()} }
                }
            }
            Segments {
                label: "Where the picture comes from",
                value: source(),
                segments: source_segments(),
                on_value_change: move |next| source.set(next),
            }
            input {
                r#type: "file",
                accept: actions.accept(),
                "data-ndekoui-upload-input": actions.input_mark(),
                onmounted: move |event| actions.on_input_mounted(event),
                onchange: move |event| actions.handle_file_change(event),
                class: "sr-only",
                aria_label: "Photo file",
                tabindex: "-1",
            }
            if is_uploading {
                div { class: "flex flex-col gap-2",
                    button {
                        r#type: "button",
                        class: DROP_ZONE,
                        "data-dragging": upload.is_dragging.read().then_some("true"),
                        onclick: move |_| actions.open_file_dialog(),
                        ondragenter: move |event| actions.handle_drag_enter(event),
                        ondragleave: move |event| actions.handle_drag_leave(event),
                        ondragover: move |event| actions.handle_drag_over(event),
                        ondrop: move |event| actions.handle_drop(event),
                        ImageUpIcon { class: "text-muted-foreground size-5" }
                        span { class: "text-[13px] font-medium",
                            if has_photo {
                                "Choose another photo"
                            } else {
                                "Drop a photo or choose a file"
                            }
                        }
                        span { class: "text-muted-foreground text-xs", "Up to 2 MB, it stays on this page" }
                    }
                    p { role: "alert", class: "text-destructive-ink text-xs empty:hidden", {upload_problem} }
                    if has_photo {
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "text-muted-foreground self-start",
                            onclick: move |_| actions.clear_files(),
                            Trash2Icon {}
                            "Remove the photo"
                        }
                    }
                }
            } else {
                div { class: "flex flex-col gap-2",
                    div { key: "{page()}", role: "group", aria_label: "Avatars", class: cn(&["grid grid-cols-4 gap-1", ENTER]),
                        for index in 0..FACES_SHOWN {
                            ArtOption {
                                key: "{index}",
                                options: art_at(page(), index),
                                label: "Avatar {index + 1}",
                                shows_label: false,
                                class: "size-14",
                                is_selected: chosen() == art_at(page(), index),
                                on_pick: move |_| chosen.set(art_at(page(), index)),
                            }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        class: "text-muted-foreground self-start",
                        onclick: move |_| page += 1,
                        RefreshCwIcon {}
                        "Show eight others"
                    }
                }
            }
            MorphButton { r#type: "submit", class: "w-full", state: state(), labels: labels(), disabled: is_missing }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
