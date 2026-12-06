use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleAlertIcon, PaperclipIcon, UploadIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::hooks::use_file_upload::{
    FileMetadata, FileUploadOptions, FileWithPreview, format_bytes, use_file_upload,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const MAX_SIZE: u64 = 10 * 1024 * 1024;

const SIZE_DECIMALS: i32 = 2;

const DROP_ZONE: &str = "flex min-h-40 cursor-pointer flex-col items-center justify-center rounded-xl p-4 group hairline-border border-dashed border-foreground/20 transition-[background-color,border-color,scale] duration-200 ease-(--ease-out-strong) data-dragging:scale-[1.01] motion-reduce:data-dragging:scale-100 hover:bg-foreground/[0.025] data-dragging:border-primary/50 data-dragging:bg-primary/[0.04] has-[input:focus-visible]:ring-[3px] has-[input:focus-visible]:ring-ring/25 has-disabled:pointer-events-none has-disabled:opacity-50";

const ICON_TILE: &str = "keycap-3d text-muted-foreground mb-3 flex size-10 items-center justify-center rounded-full transition-transform duration-200 ease-(--ease-out-strong) group-data-dragging:-translate-y-0.5 motion-reduce:group-data-dragging:translate-y-0";

const FILE_ROW: &str = "bg-card hairline-ring ring-border flex items-center justify-between gap-2 rounded-xl px-4 py-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ENTER_TRANSITION: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const EXIT_TRANSITION: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const ITEM_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    ..Target::NONE
};

const ITEM_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ITEM_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: ITEM_HIDDEN,
    transition: ENTER_TRANSITION,
    delay: 0.0,
    exit_transition: EXIT_TRANSITION,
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
    transition: ENTER_TRANSITION,
    delay: 0.0,
    exit_transition: EXIT_TRANSITION,
    exit_delay: 0.0,
};

/// What a row shows of a file.
#[derive(Clone, PartialEq)]
struct FileRow {
    id: String,
    name: String,
}

fn initial_files() -> Vec<FileMetadata> {
    let guidelines = FileMetadata {
        name: "brand-guidelines.pdf".to_owned(),
        size: 1528737,
        media_type: "application/pdf".to_owned(),
        url: String::new(),
        id: "brand-guidelines".to_owned(),
    };
    vec![guidelines]
}

fn item_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ITEM_VARIANTS
}

fn presence_of(is_present: bool) -> Option<&'static str> {
    if is_present {
        return Some("true");
    }
    None
}

fn row_of(file: &FileWithPreview) -> FileRow {
    FileRow {
        id: file.id.clone(),
        name: file.file.name(),
    }
}

fn rows_of(files: &[FileWithPreview]) -> Vec<FileRow> {
    files.iter().map(row_of).collect()
}

/// A zone you click or drop on that takes one file, shown in a row under
/// it; the zone stays disabled until the file is removed.
#[component]
pub fn FileUpload08() -> Element {
    let options = FileUploadOptions {
        max_size: Some(MAX_SIZE),
        initial_files: initial_files(),
        ..FileUploadOptions::default()
    };
    let (upload, actions) = use_file_upload(options);
    let should_reduce_motion = use_prefers_reduced_motion();
    let item_motion = item_variants_of(should_reduce_motion());
    let files = upload.files.read();
    let errors = upload.errors.read();
    let is_dragging = upload.is_dragging;
    let has_file = !files.is_empty();
    let first_error = errors.first().cloned();
    let file_rows = rows_of(&files);
    let rows = use_presence_list(
        &file_rows,
        |row: &FileRow| row.id.clone(),
        PresenceMode::Sync,
    );
    let list_rows = rows.rows();
    let max_size_text = format_bytes(MAX_SIZE, SIZE_DECIMALS);
    rsx! {
        div { class: "flex w-full flex-col gap-2",
            div {
                role: "button",
                onclick: move |_| actions.open_file_dialog(),
                ondragenter: move |event| actions.handle_drag_enter(event),
                ondragleave: move |event| actions.handle_drag_leave(event),
                ondragover: move |event| actions.handle_drag_over(event),
                ondrop: move |event| actions.handle_drop(event),
                "data-dragging": presence_of(is_dragging()),
                class: DROP_ZONE,
                input {
                    r#type: "file",
                    accept: actions.accept(),
                    multiple: actions.multiple(),
                    "data-ndekoui-upload-input": actions.input_mark(),
                    onmounted: move |event| actions.on_input_mounted(event),
                    onchange: move |event| actions.handle_file_change(event),
                    class: "sr-only",
                    aria_label: "Upload file",
                    disabled: has_file,
                }
                div { class: "flex flex-col items-center justify-center text-center",
                    div { class: ICON_TILE, aria_hidden: "true",
                        UploadIcon { class: "size-4" }
                    }
                    p { class: "mb-1 text-[13px] font-medium", "Upload file" }
                    p { class: "text-muted-foreground text-xs",
                        "Drag and drop or click to browse (max. {max_size_text})"
                    }
                }
            }
            if let Some(error) = first_error {
                p {
                    role: "alert",
                    class: "text-destructive-ink flex items-center gap-1.5 text-xs",
                    CircleAlertIcon { class: "size-3.5 shrink-0" }
                    span { "{error}" }
                }
            }
            div { class: "-my-1 flex flex-col",
                for row in list_rows {
                    FileItem {
                        key: "{row.key}",
                        file: row.item,
                        presence: row.presence,
                        motion: item_motion,
                        on_remove: move |id: String| actions.remove_file(&id),
                    }
                }
            }
        }
    }
}

/// The file's row, opening its height as it comes and closing it as it
/// goes.
#[component]
fn FileItem(
    file: FileRow,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let name = file.name;
    let removed = file.id;
    rsx! {
        div {
            class: "-mx-1 overflow-hidden px-1 py-1",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: FILE_ROW,
                div { class: "flex items-center gap-3 overflow-hidden",
                    PaperclipIcon { class: "text-muted-foreground size-4 shrink-0" }
                    p { class: "truncate text-[13px] font-medium", "{name}" }
                }
                Button {
                    size: ButtonSize::Icon,
                    variant: ButtonVariant::Ghost,
                    class: "text-muted-foreground hover:text-foreground -me-2",
                    onclick: move |_| on_remove.call(removed.clone()),
                    aria_label: "Remove {name}",
                    XIcon {}
                }
            }
        }
    }
}
