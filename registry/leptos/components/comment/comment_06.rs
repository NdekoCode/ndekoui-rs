use std::sync::atomic::{AtomicUsize, Ordering};

use leptos::ev;
use leptos::html::Input;
use leptos::prelude::*;
use leptos::web_sys::File;
use ndekoui_leptos::icons::{
    FileSpreadsheetIcon, FileTextIcon, ImageIcon, LoaderCircleIcon, PaperclipIcon, XIcon,
};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, use_layout_slide, use_presence,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::textarea::Textarea;

use super::parts::comment_model::{CommentItem, comment_of, draft_comment_of};
use super::parts::comment_parts::{CommentBlock, CommentText};
use super::parts::motion_parts::{ENTER, EXIT, Swap, height_presence_of};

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

fn kind_icon_of(kind: FileKind, class: &'static str) -> AnyView {
    match kind {
        FileKind::Image => view! { <ImageIcon class=class /> }.into_any(),
        FileKind::Sheet => view! { <FileSpreadsheetIcon class=class /> }.into_any(),
        FileKind::Document => view! { <FileTextIcon class=class /> }.into_any(),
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

fn kind_of(file: &File) -> FileKind {
    let mime = file.type_();
    if mime.starts_with("image/") {
        return FileKind::Image;
    }
    let name = file.name().to_lowercase();
    if name.ends_with(".csv") {
        return FileKind::Sheet;
    }
    FileKind::Document
}

fn is_accepted(file: &File) -> bool {
    let name = file.name().to_lowercase();
    let mime = file.type_();
    let is_image = mime.starts_with("image/");
    let is_pdf = name.ends_with(".pdf");
    let is_csv = name.ends_with(".csv");
    let is_text = name.ends_with(".txt");
    [is_image, is_pdf, is_csv, is_text].contains(&true)
}

fn refusal_of(file: &File) -> Option<String> {
    let name = file.name();
    if !is_accepted(file) {
        return Some(format!(
            "“{name}” can’t be attached. Pick an image, a PDF, a CSV or a text file"
        ));
    }
    if file.size() > MAX_FILE_BYTES {
        return Some(format!("“{name}” is over 10 MB. Attach a smaller file"));
    }
    None
}

static STAGED_COUNT: AtomicUsize = AtomicUsize::new(0);

fn staged_file_of(file: &File) -> StagedFile {
    let previous = STAGED_COUNT.fetch_add(1, Ordering::Relaxed);
    let count = previous + 1;
    let attached = AttachedFile {
        id: format!("staged-{count}"),
        name: file.name(),
        size: file.size(),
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

fn picked_files_of(input: &leptos::web_sys::HtmlInputElement) -> Vec<File> {
    let Some(list) = input.files() else {
        return Vec::new();
    };
    let count = list.length();
    (0..count).filter_map(|index| list.get(index)).collect()
}

/// Whether the file `file_id` names has finished uploading, or what it
/// showed last once it is gone.
fn held_ready_of(previous: Option<&bool>, staged: &[StagedFile], file_id: &str) -> bool {
    let mut candidates = staged.iter();
    let found = candidates.find(|staged| staged.file.id == file_id);
    if let Some(staged) = found {
        return staged.is_ready;
    }
    previous.copied().unwrap_or(false)
}

#[component]
fn FileTile(file: AttachedFile) -> impl IntoView {
    let preview = file.preview_src.map(
        |src| view! { <img src=src alt="" class="bg-muted aspect-[16/9] w-full object-cover" /> },
    );
    view! {
        <li class="bg-card hairline-ring ring-border flex w-44 flex-col overflow-hidden rounded-lg">
            {preview}
            <span class="flex items-center gap-2 px-2.5 py-2">
                {kind_icon_of(file.kind, "text-muted-foreground size-4 shrink-0")}
                <span class="min-w-0 flex-1">
                    <span class="block truncate text-xs font-medium">{file.name}</span>
                    <span class="text-muted-foreground block text-[11px] tabular-nums">
                        {size_label_of(file.size)}
                    </span>
                </span>
            </span>
        </li>
    }
}

#[component]
fn PostedComment(
    posted: AttachedComment,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let body = posted.comment.body.clone();
    let has_files = !posted.files.is_empty();
    let files = posted.files;
    let tiles = move || {
        files
            .iter()
            .map(|file| view! { <FileTile file=file.clone() /> })
            .collect_view()
    };
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <CommentBlock comment=posted.comment class="pb-4">
                <CommentText body=body />
                <Show when=move || has_files>
                    <ul aria-label="Attachments" class="mt-2 flex flex-wrap gap-2">
                        {tiles.clone()}
                    </ul>
                </Show>
            </CommentBlock>
        </li>
    }
}

#[component]
fn StagedChip(
    file: AttachedFile,
    staged: RwSignal<Vec<StagedFile>>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let file_id = file.id.clone();
    let is_ready = Memo::new(move |previous: Option<&bool>| {
        staged.with(|staged| held_ready_of(previous, staged, &file_id))
    });
    let state_key = Signal::derive(move || state_key_of(is_ready.get()));
    let kind = file.kind;
    let glyph = move || {
        if is_ready.get() {
            return kind_icon_of(kind, "text-muted-foreground size-3.5");
        }
        view! { <LoaderCircleIcon class="text-muted-foreground size-3.5 animate-spin" /> }
            .into_any()
    };
    let remove_label = format!("Remove {}", file.name);
    let removed_id = file.id.clone();
    view! {
        <li class=CHIP style=move || presence.style() node_ref=presence.node()>
            <Swap swap_key=state_key>{glyph}</Swap>
            <span class="min-w-0 truncate font-medium">{file.name}</span>
            <span class="text-muted-foreground shrink-0 tabular-nums">{size_label_of(file.size)}</span>
            <button
                type="button"
                on:click=move |_| on_remove.run(removed_id.clone())
                aria-label=remove_label
                class=REMOVE
            >
                <XIcon class="size-3" />
            </button>
        </li>
    }
}

/// A comment field that takes files: each picked file shows as a chip while
/// it uploads, a refused one says why, and the comment posts with its files.
#[component]
pub fn Comment06() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || height_presence_of(should_reduce_motion.get()));
    let chip_motion = Signal::derive(move || chip_motion_of(should_reduce_motion.get()));
    let comments = RwSignal::new(first_comments());
    let body = RwSignal::new(String::new());
    let staged = RwSignal::new(Vec::<StagedFile>::new());
    let refusal = RwSignal::new(None::<String>);
    let input_ref = NodeRef::<Input>::new();
    let timeouts = use_timeouts();
    let slide = use_layout_slide();
    let drawn = RwSignal::new(Vec::<StagedFile>::new());
    // Effects run after mount, and never on the server. The chips are
    // measured before the page shows the new list, then slide there.
    Effect::new(move |_| {
        let next = staged.get();
        let is_drawn = drawn.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(ENTER, reduce);
        drawn.set(next);
    });
    let comment_rows = use_presence_list(
        comments,
        |posted: &AttachedComment| posted.comment.id.clone(),
        PresenceMode::Sync,
    );
    let chip_rows = use_presence_list(
        drawn,
        |staged: &StagedFile| staged.file.id.clone(),
        PresenceMode::PopLayout,
    );
    let can_send = Signal::derive(move || {
        let has_text = body.with(|text| !text.trim().is_empty());
        let has_staged = staged.with(|files| !files.is_empty());
        let is_uploading = staged.with(|files| files.iter().any(|file| !file.is_ready));
        let has_content = has_text || has_staged;
        has_content && !is_uploading
    });
    let cannot_send = Signal::derive(move || !can_send.get());
    let has_refusal = Signal::derive(move || refusal.with(Option::is_some));
    let refusal_presence = use_presence(has_refusal, row_motion);
    let shown_refusal = Memo::new(move |previous: Option<&String>| {
        let current = refusal.get();
        let kept = previous.cloned().unwrap_or_default();
        current.unwrap_or(kept)
    });
    let finish_upload = move |file_id: String| {
        let ready = move || staged.update(|current| with_ready(current, &file_id));
        timeouts.schedule(ready, UPLOAD_MS);
    };
    let stage = move |_: ev::Event| {
        let Some(input) = input_ref.get_untracked() else {
            return;
        };
        let picked = picked_files_of(&input);
        input.set_value("");
        let first_refusal = picked.iter().find_map(refusal_of);
        refusal.set(first_refusal);
        let accepted = picked.iter().filter(|file| refusal_of(file).is_none());
        let added: Vec<StagedFile> = accepted.map(staged_file_of).collect();
        for file in &added {
            finish_upload(file.file.id.clone());
        }
        staged.update(|current| current.extend(added));
    };
    let unstage = Callback::new(move |file_id: String| {
        staged.update(|current| current.retain(|file| file.file.id != file_id));
    });
    let open_picker = move |_| {
        if let Some(input) = input_ref.get_untracked() {
            input.click();
        }
    };
    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if !can_send.get_untracked() {
            return;
        }
        let trimmed = body.with_untracked(|text| text.trim().to_string());
        let files = staged.with_untracked(|current| attached_files_of(current));
        let comment = draft_comment_of(&trimmed);
        let posted = AttachedComment { comment, files };
        comments.update(|current| current.push(posted));
        body.set(String::new());
        staged.set(Vec::new());
        refusal.set(None);
    };
    view! {
        <link rel="preload" r#as="image" href=SCENE_PREVIEW />
        <section aria-label="Comments with files" class="w-full max-w-md">
            <ul>
                <For each=move || comment_rows.rows() key=|row| row.key.clone() let:row>
                    <PostedComment posted=row.item presence=row.presence motion=row_motion />
                </For>
            </ul>
            <form on:submit=send class=FORM>
                <Textarea
                    value=body
                    on_value_change=move |text: String| body.set(text)
                    attr:rows=2
                    attr:aria-label="Comment"
                    attr:placeholder="Add a comment or attach a file"
                    class=FIELD
                />
                <ul aria-label="Files to attach" class="flex flex-wrap gap-1 px-2" node_ref=slide.node()>
                    <For each=move || chip_rows.rows() key=|row| row.key.clone() let:row>
                        <StagedChip
                            file=row.item.file
                            staged=staged
                            presence=row.presence
                            motion=chip_motion
                            on_remove=unstage
                        />
                    </For>
                </ul>
                <div class="flex items-center justify-between px-1.5 py-1.5">
                    <input
                        type="file"
                        multiple
                        accept=ACCEPTED_TYPES
                        on:change=stage
                        class="sr-only"
                        tabindex="-1"
                        aria-hidden="true"
                        node_ref=input_ref
                    />
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label="Attach files"
                        on_click=open_picker
                        class="text-muted-foreground"
                    >
                        <PaperclipIcon />
                    </Button>
                    <Button r#type="submit" size=ButtonSize::Sm disabled=cannot_send>
                        "Comment"
                    </Button>
                </div>
            </form>
            <Show when=move || refusal_presence.is_mounted()>
                <p
                    role="alert"
                    class="text-destructive-ink overflow-hidden text-xs"
                    style=move || refusal_presence.style()
                    node_ref=refusal_presence.node()
                >
                    <span class="block pt-2">{move || shown_refusal.get()}</span>
                </p>
            </Show>
        </section>
    }
}
