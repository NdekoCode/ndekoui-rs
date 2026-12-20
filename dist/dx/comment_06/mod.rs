use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;
use ndekoui_dioxus::file_drop::use_window_file_drop;
use ndekoui_dioxus::icons::{
    FileSpreadsheetIcon, FileTextIcon, ImageIcon, LoaderCircleIcon, PaperclipIcon, XIcon,
};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, use_layout_slide, use_presence,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::use_timeouts::use_timeouts;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::textarea::Textarea;

use self::parts::comment_model::{CommentItem, comment_of, draft_comment_of};
use self::parts::comment_parts::{CommentBlock, CommentText};
use self::parts::motion_parts::{ENTER, EXIT, Swap, height_presence_of};

const MAX_FILE_BYTES: f64 = 10.0 * 1024.0 * 1024.0;

const UPLOAD_MS: u64 = 900;

const ACCEPTED_TYPES: &str = "image/*,.pdf,.csv,.txt";

const BYTES_PER_KILOBYTE: f64 = 1024.0;

const FORM: &str = "bg-card hairline-ring ring-foreground/12 focus-within:ring-ring/25 dark:bg-foreground/[0.04] dark:ring-foreground/15 rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.05)] focus-within:ring-[3px]";

const FIELD: &str = "min-h-14 border-0 bg-transparent shadow-none ring-0 focus-visible:border-transparent focus-visible:ring-0 dark:bg-transparent";

const CHIP: &str =
    "bg-foreground/[0.04] flex h-7 max-w-52 items-center gap-1.5 rounded-md ps-2 pe-0.5 text-xs";

const REMOVE: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 inline-flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px]";

const CHIP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.95),
    ..Target::NONE
};

const CHIP_MOTION: PresenceMotion = PresenceMotion {
    initial: CHIP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    exit: CHIP_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const CHIP_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

/// The preview of the first posted file. The page asks for it before the
/// list draws it, as the server render of the React block does.
const SCENE_PREVIEW: &str = "/images/scenes/scene-03.svg";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FileKind {
    Image,
    Sheet,
    Document,
}

#[derive(Clone, Debug, PartialEq)]
struct AttachedFile {
    id: String,
    name: String,
    size: f64,
    kind: FileKind,
    preview_src: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
struct StagedFile {
    file: AttachedFile,
    is_ready: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct AttachedComment {
    comment: CommentItem,
    files: Vec<AttachedFile>,
}

/// What the page knows of a picked file.
struct Picked {
    name: String,
    mime: String,
    size: f64,
}

fn first_comments() -> Vec<AttachedComment> {
    let comment = comment_of(
        "a1",
        "mei",
        "2026-11-05T09:52:00",
        "Here is the sample finance sent, and how it looks once opened in the ledger.",
    );
    let files = vec![
        AttachedFile {
            id: "f1".to_string(),
            name: "ledger-preview.svg".to_string(),
            size: 412_000.0,
            kind: FileKind::Image,
            preview_src: Some(SCENE_PREVIEW),
        },
        AttachedFile {
            id: "f2".to_string(),
            name: "invoices-october.csv".to_string(),
            size: 18_400.0,
            kind: FileKind::Sheet,
            preview_src: None,
        },
    ];
    vec![AttachedComment { comment, files }]
}

fn kind_icon_of(kind: FileKind, class: &'static str) -> Element {
    match kind {
        FileKind::Image => rsx! {
            ImageIcon { class }
        },
        FileKind::Sheet => rsx! {
            FileSpreadsheetIcon { class }
        },
        FileKind::Document => rsx! {
            FileTextIcon { class }
        },
    }
}

fn chip_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return CHIP_FADE;
    }
    CHIP_MOTION
}

fn size_label_of(bytes: f64) -> String {
    if bytes < BYTES_PER_KILOBYTE {
        return format!("{bytes} B");
    }
    let kilobytes = bytes / BYTES_PER_KILOBYTE;
    if kilobytes < BYTES_PER_KILOBYTE {
        let rounded = kilobytes.round();
        return format!("{rounded} KB");
    }
    let megabytes = kilobytes / BYTES_PER_KILOBYTE;
    format!("{megabytes:.1} MB")
}

fn kind_of(file: &Picked) -> FileKind {
    if file.mime.starts_with("image/") {
        return FileKind::Image;
    }
    let name = file.name.to_lowercase();
    if name.ends_with(".csv") {
        return FileKind::Sheet;
    }
    FileKind::Document
}

fn is_accepted(file: &Picked) -> bool {
    let name = file.name.to_lowercase();
    let is_image = file.mime.starts_with("image/");
    let is_pdf = name.ends_with(".pdf");
    let is_csv = name.ends_with(".csv");
    let is_text = name.ends_with(".txt");
    [is_image, is_pdf, is_csv, is_text].contains(&true)
}

fn refusal_of(file: &Picked) -> Option<String> {
    let name = &file.name;
    if !is_accepted(file) {
        return Some(format!(
            "“{name}” can’t be attached. Pick an image, a PDF, a CSV or a text file"
        ));
    }
    if file.size > MAX_FILE_BYTES {
        return Some(format!("“{name}” is over 10 MB. Attach a smaller file"));
    }
    None
}

static STAGED_COUNT: AtomicUsize = AtomicUsize::new(0);

fn staged_file_of(file: &Picked) -> StagedFile {
    let previous = STAGED_COUNT.fetch_add(1, Ordering::Relaxed);
    let count = previous + 1;
    let attached = AttachedFile {
        id: format!("staged-{count}"),
        name: file.name.clone(),
        size: file.size,
        kind: kind_of(file),
        preview_src: None,
    };
    StagedFile {
        file: attached,
        is_ready: false,
    }
}

fn with_ready(files: &mut [StagedFile], file_id: &str) {
    let mut candidates = files.iter_mut();
    let found = candidates.find(|staged| staged.file.id == file_id);
    if let Some(staged) = found {
        staged.is_ready = true;
    }
}

fn state_key_of(is_ready: bool) -> String {
    if is_ready {
        return "ready".to_string();
    }
    "uploading".to_string()
}

fn attached_files_of(staged: &[StagedFile]) -> Vec<AttachedFile> {
    let files = staged.iter();
    files.map(|staged| staged.file.clone()).collect()
}

fn picked_files_of(event: &FormEvent) -> Vec<Picked> {
    let files = event.files();
    let picked = files.iter().map(|file| Picked {
        name: file.name(),
        mime: file.content_type().unwrap_or_default(),
        size: file.size() as f64,
    });
    picked.collect()
}

/// The ids of the chips, one per line, so the list slides when they change.
fn layout_of(staged: &[StagedFile]) -> String {
    let ids: Vec<&str> = staged
        .iter()
        .map(|staged| staged.file.id.as_str())
        .collect();
    ids.join("\n")
}

#[component]
fn FileTile(file: AttachedFile) -> Element {
    let size = size_label_of(file.size);
    rsx! {
        li { class: "bg-card hairline-ring ring-border flex w-44 flex-col overflow-hidden rounded-lg",
            if let Some(src) = file.preview_src {
                img {
                    src,
                    alt: "",
                    class: "bg-muted aspect-[16/9] w-full object-cover",
                }
            }
            span { class: "flex items-center gap-2 px-2.5 py-2",
                {kind_icon_of(file.kind, "text-muted-foreground size-4 shrink-0")}
                span { class: "min-w-0 flex-1",
                    span { class: "block truncate text-xs font-medium", "{file.name}" }
                    span { class: "text-muted-foreground block text-[11px] tabular-nums",
                        "{size}"
                    }
                }
            }
        }
    }
}

#[component]
fn PostedComment(
    posted: AttachedComment,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let body = posted.comment.body.clone();
    let has_files = !posted.files.is_empty();
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            CommentBlock { comment: posted.comment, class: "pb-4",
                CommentText { body }
                if has_files {
                    ul {
                        aria_label: "Attachments",
                        class: "mt-2 flex flex-wrap gap-2",
                        for file in posted.files {
                            FileTile { key: "{file.id}", file }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn StagedChip(
    staged: StagedFile,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let file = staged.file;
    let is_ready = staged.is_ready;
    let size = size_label_of(file.size);
    let removed_id = file.id.clone();
    rsx! {
        li {
            class: CHIP,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |mounted| presence.on_mounted(mounted),
            Swap { swap_key: state_key_of(is_ready),
                if is_ready {
                    {kind_icon_of(file.kind, "text-muted-foreground size-3.5")}
                } else {
                    LoaderCircleIcon { class: "text-muted-foreground size-3.5 animate-spin" }
                }
            }
            span { class: "min-w-0 truncate font-medium", "{file.name}" }
            span { class: "text-muted-foreground shrink-0 tabular-nums", "{size}" }
            button {
                r#type: "button",
                onclick: move |_| on_remove.call(removed_id.clone()),
                aria_label: "Remove {file.name}",
                class: REMOVE,
                XIcon { class: "size-3" }
            }
        }
    }
}

/// A comment field that takes files: each picked file shows as a chip while
/// it uploads, a refused one says why, and the comment posts with its files.
#[component]
pub fn Comment06() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let row_motion = height_presence_of(reduce);
    let chip_motion = chip_motion_of(reduce);
    let mut comments = use_signal(first_comments);
    let mut body = use_signal(String::new);
    let mut staged = use_signal(Vec::<StagedFile>::new);
    let mut refusal = use_signal(|| None::<String>);
    // The message a leaving refusal keeps while it closes.
    let mut kept_refusal = use_hook(|| CopyValue::new(String::new()));
    let timeouts = use_timeouts();
    let picker = use_window_file_drop(true);
    let current_staged = staged();
    let slide = use_layout_slide();
    // Measures the chips before the list below changes the page.
    slide.follow(&layout_of(&current_staged), &ENTER, reduce);
    let comment_list = use_presence_list(
        &comments.read(),
        |posted: &AttachedComment| posted.comment.id.clone(),
        PresenceMode::Sync,
    );
    let comment_rows = comment_list.rows();
    let chip_list = use_presence_list(
        &current_staged,
        |staged: &StagedFile| staged.file.id.clone(),
        PresenceMode::PopLayout,
    );
    let chip_rows = chip_list.rows();
    let has_text = !body.read().trim().is_empty();
    let has_staged = !current_staged.is_empty();
    let is_uploading = current_staged.iter().any(|file| !file.is_ready);
    let has_content = has_text || has_staged;
    let can_send = has_content && !is_uploading;
    let current_refusal = refusal();
    let has_refusal = current_refusal.is_some();
    if let Some(message) = current_refusal {
        kept_refusal.set(message);
    }
    let shown_refusal = kept_refusal.peek().clone();
    let refusal_presence = use_presence(has_refusal, row_motion);
    let stage = move |event: FormEvent| {
        let picked = picked_files_of(&event);
        picker.clear_input();
        let first_refusal = picked.iter().find_map(refusal_of);
        refusal.set(first_refusal);
        let accepted = picked.iter().filter(|file| refusal_of(file).is_none());
        let added: Vec<StagedFile> = accepted.map(staged_file_of).collect();
        for file in &added {
            let file_id = file.file.id.clone();
            let ready = move || with_ready(&mut staged.write(), &file_id);
            timeouts.schedule(ready, UPLOAD_MS);
        }
        staged.write().extend(added);
    };
    let unstage = move |file_id: String| staged.write().retain(|file| file.file.id != file_id);
    let send = move |event: FormEvent| {
        event.prevent_default();
        if !can_send {
            return;
        }
        let trimmed = body.peek().trim().to_string();
        let files = attached_files_of(&staged.peek());
        let comment = draft_comment_of(&trimmed);
        let posted = AttachedComment { comment, files };
        comments.write().push(posted);
        body.set(String::new());
        staged.set(Vec::new());
        refusal.set(None);
    };
    rsx! {
        link { rel: "preload", "as": "image", href: SCENE_PREVIEW }
        section { aria_label: "Comments with files", class: "w-full max-w-md",
            ul {
                for row in comment_rows {
                    PostedComment {
                        key: "{row.key}",
                        posted: row.item,
                        presence: row.presence,
                        motion: row_motion,
                    }
                }
            }
            form { onsubmit: send, class: FORM,
                Textarea {
                    value: body(),
                    on_value_change: move |text: String| body.set(text),
                    rows: "2",
                    aria_label: "Comment",
                    placeholder: "Add a comment or attach a file",
                    class: FIELD,
                }
                ul {
                    aria_label: "Files to attach",
                    class: "flex flex-wrap gap-1 px-2",
                    "data-ndekoui-slide": slide.mark(),
                    onmounted: move |event| slide.on_mounted(event),
                    for row in chip_rows {
                        StagedChip {
                            key: "{row.key}",
                            staged: row.item,
                            presence: row.presence,
                            motion: chip_motion,
                            on_remove: unstage,
                        }
                    }
                }
                div { class: "flex items-center justify-between px-1.5 py-1.5",
                    input {
                        r#type: "file",
                        multiple: true,
                        accept: ACCEPTED_TYPES,
                        onchange: stage,
                        class: "sr-only",
                        tabindex: "-1",
                        aria_hidden: "true",
                        "data-ndekoui-file-input": picker.input_mark(),
                        onmounted: move |event| picker.on_mounted(event),
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: "Attach files",
                        onclick: move |_| picker.open_picker(),
                        class: "text-muted-foreground",
                        PaperclipIcon {}
                    }
                    Button {
                        r#type: "submit",
                        size: ButtonSize::Sm,
                        disabled: !can_send,
                        "Comment"
                    }
                }
            }
            if refusal_presence.is_mounted() {
                p {
                    role: "alert",
                    class: "text-destructive-ink overflow-hidden text-xs",
                    style: refusal_presence.style(),
                    "data-ndekoui-presence": refusal_presence.mark(),
                    onmounted: move |mounted| refusal_presence.on_mounted(mounted),
                    span { class: "block pt-2", "{shown_refusal}" }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
