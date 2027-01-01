use std::sync::atomic::{AtomicUsize, Ordering};

use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::file_drop::{FileData, FileInput, use_window_file_drop};
use ndekoui_gpui::icons::{
    FileSpreadsheetIcon, FileTextIcon, ImageIcon, LoaderCircleIcon, PaperclipIcon, XIcon,
};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, use_layout_slide, use_presence,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::textarea::Textarea;

use super::parts::comment_model::{CommentItem, comment_of, draft_comment_of};
use super::parts::comment_parts::{CommentBlock, CommentText};
use super::parts::motion_parts::{ENTER, EXIT, Swap, height_presence_of};

const ACCEPTED_TYPES: &str = "image/*,.pdf,.csv,.txt";

const MAX_FILE_BYTES: f64 = 10.0 * 1024.0 * 1024.0;

const UPLOAD_MS: u64 = 900;

const BYTES_PER_KILOBYTE: f64 = 1024.0;

fn form_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .rounded(theme().radius_lg)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .focus_within(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn field_look() -> Look {
    Look::new()
        .min_h(rems(3.5))
        .border_0()
        .bg(transparent_black())
        .shadow_none()
        .ring_width(px(0.0))
        .focus_visible(|look| look.border_color(transparent_black()).ring_width(px(0.0)))
        .dark(|look| look.bg(transparent_black()))
}

fn chip_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .flex()
        .h_7()
        .max_w(rems(13.0))
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .pl_2()
        .pr_0p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn remove_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_6()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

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

#[derive(Clone)]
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

fn kind_icon_of(kind: FileKind, look: Look) -> AnyElement {
    match kind {
        FileKind::Image => ImageIcon::new().look(look).into_any_element(),
        FileKind::Sheet => FileSpreadsheetIcon::new().look(look).into_any_element(),
        FileKind::Document => FileTextIcon::new().look(look).into_any_element(),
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

fn picked_files_of(files: &[FileData]) -> Vec<Picked> {
    let picked = files.iter().map(|file| Picked {
        name: file.name(),
        mime: file.media_type(),
        size: file.size() as f64,
    });
    picked.collect()
}

fn layout_of(staged: &[StagedFile]) -> String {
    let ids: Vec<&str> = staged
        .iter()
        .map(|staged| staged.file.id.as_str())
        .collect();
    ids.join("\n")
}

struct FileTile {
    key: Key,
    file: AttachedFile,
}

component!(FileTile);

impl FileTile {
    #[track_caller]
    pub fn new(file: AttachedFile) -> Self {
        Self {
            key: Key::here(),
            file,
        }
    }
}

impl RenderOnce for FileTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { file, .. } = self;

        let size = size_label_of(file.size);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w(rems(11.0))
                    .flex_col()
                    .overflow_hidden()
                    .rounded(theme().radius_lg),
            )
            .when_some(file.preview_src, |parent, src| {
                parent.child(
                    img(src)
                        .look(
                            Look::new()
                                .bg(theme().muted)
                                .aspect_ratio(16.0 / 9.0)
                                .w_full()
                                .object_fit(ObjectFit::Cover),
                        )
                        .aria_label(""),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2().px_2p5().py_2())
                    .child(kind_icon_of(
                        file.kind,
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .size_4()
                            .flex_shrink_0(),
                    ))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .block()
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(file.name.clone()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .block()
                                            .text_size(px(11.0))
                                            .tabular(),
                                    )
                                    .child(size),
                            ),
                    ),
            )
    }
}

struct PostedComment {
    key: Key,
    posted: AttachedComment,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(PostedComment);

impl PostedComment {
    #[track_caller]
    pub fn new(posted: AttachedComment, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            posted,
            presence,
            motion,
        }
    }
}

impl RenderOnce for PostedComment {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            posted,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let body = posted.comment.body.clone();
        let has_files = !posted.files.is_empty();
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                CommentBlock::new(posted.comment)
                    .look(Look::new().pb_4())
                    .child(CommentText::new().body(body))
                    .when(has_files, |parent| {
                        parent.child(
                            div()
                                .look(Look::new().mt_2().flex().flex_wrap().gap_2())
                                .role(Role::List)
                                .aria_label("Attachments")
                                .children(
                                    posted.files.into_iter().map(|file| {
                                        FileTile::new(file.clone()).key(file.id.clone())
                                    }),
                                ),
                        )
                    }),
            )
            .carried(presence)
    }
}

struct StagedChip {
    key: Key,
    staged: StagedFile,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_remove: EventHandler<String>,
}

component!(StagedChip);

impl StagedChip {
    #[track_caller]
    pub fn new(staged: StagedFile, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            staged,
            presence,
            motion,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for StagedChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            staged,
            presence,
            motion,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let file = staged.file;
        let is_ready = staged.is_ready;
        let size = size_label_of(file.size);
        let removed_id = file.id.clone();
        div()
            .look(cn([chip_look(), presence.look()]))
            .child(Swap::new().swap_key(state_key_of(is_ready)).content({
                let file = file.clone();
                move || {
                    if is_ready {
                        kind_icon_of(
                            file.kind,
                            Look::new().text_color(theme().muted_foreground).size_3p5(),
                        )
                        .into_any_element()
                    } else {
                        LoaderCircleIcon::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .size_3p5()
                                    .animate(Animation::Spin),
                            )
                            .into_any_element()
                    }
                }
            }))
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(file.name.clone()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .tabular(),
                    )
                    .child(size),
            )
            .child(
                html::button()
                    .look(remove_look())
                    .on_click(move |_| on_remove.call(removed_id.clone()))
                    .aria_label(format!("Remove {}", file.name))
                    .child(XIcon::new().look(Look::new().size_3())),
            )
            .carried(presence)
    }
}

pub struct Comment06 {
    key: Key,
}

component!(Comment06);
ndekoui_gpui::default_new!(Comment06);

#[allow(dead_code)]
impl Comment06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Comment06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let row_motion = height_presence_of(reduce);
        let chip_motion = chip_motion_of(reduce);
        let comments = use_signal(window, cx, first_comments);
        let body = use_signal(window, cx, String::new);
        let staged = use_signal(window, cx, Vec::<StagedFile>::new);
        let refusal = use_signal(window, cx, || None::<String>);
        let kept_refusal = use_hook(window, cx, || CopyValue::new(String::new()));
        let timeouts = use_timeouts(window, cx);
        let picker = use_window_file_drop(window, cx, true);
        let current_staged = staged();
        let slide = use_layout_slide(window, cx);
        slide.follow(&layout_of(&current_staged), &ENTER, reduce);
        let comment_list = use_presence_list(
            window,
            cx,
            &comments.read(),
            |posted: &AttachedComment| posted.comment.id.clone(),
            PresenceMode::Sync,
        );
        let comment_rows = comment_list.rows();
        let chip_list = use_presence_list(
            window,
            cx,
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
        let refusal_presence = use_presence(window, cx, has_refusal, row_motion);
        let stage = {
            let refusal = refusal.clone();
            let staged = staged.clone();
            move |files: Vec<FileData>| {
                let picked = picked_files_of(&files);
                let first_refusal = picked.iter().find_map(refusal_of);
                refusal.set(first_refusal);
                let accepted = picked.iter().filter(|file| refusal_of(file).is_none());
                let added: Vec<StagedFile> = accepted.map(staged_file_of).collect();
                for file in &added {
                    let file_id = file.file.id.clone();
                    let ready = {
                        let staged = staged.clone();
                        move || with_ready(&mut staged.write(), &file_id)
                    };
                    timeouts.schedule(ready, UPLOAD_MS);
                }
                staged.write().extend(added);
            }
        };
        let unstage = {
            let staged = staged.clone();
            move |file_id: String| staged.write().retain(|file| file.file.id != file_id)
        };
        let send = {
            let body = body.clone();
            let can_send = can_send.clone();
            move |_: FormEvent| {
                prevent_default();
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
            }
        };
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("Comments with files")
            .child(
                div()
                    .look(Look::new())
                    .role(Role::List)
                    .children(comment_rows.into_iter().map(|row| {
                        PostedComment::new(row.item, row.presence, row_motion).key(row.key.clone())
                    })),
            )
            .child(control::form(
                send,
                div()
                    .look(form_look())
                    .child(
                        Textarea::new()
                            .look(field_look())
                            .value(body())
                            .on_value_change(move |text: String| body.set(text))
                            .rows(2)
                            .aria_label("Comment")
                            .placeholder("Add a comment or attach a file"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().gap_1().px_2())
                            .role(Role::List)
                            .aria_label("Files to attach")
                            .children(chip_rows.into_iter().map(|row| {
                                StagedChip::new(row.item, row.presence, chip_motion)
                                    .key(row.key.clone())
                                    .on_remove(unstage)
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .px_1p5()
                                    .py_1p5(),
                            )
                            .child(
                                FileInput::new(picker)
                                    .multiple(true)
                                    .accept(ACCEPTED_TYPES)
                                    .on_change(stage),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label("Attach files")
                                    .on_click(move |_| picker.open_picker())
                                    .child(PaperclipIcon::new()),
                            )
                            .child(
                                Button::new()
                                    .r#type("submit")
                                    .size(ButtonSize::Sm)
                                    .disabled(!can_send)
                                    .child("Comment"),
                            ),
                    ),
            ))
            .when(refusal_presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .text_color(theme().destructive_ink)
                                .overflow_hidden()
                                .text_xs()
                                .line_height(rems(1.0)),
                            refusal_presence.look(),
                        ]))
                        .role(Role::Alert)
                        .child(div().look(Look::new().block().pt_2()).child(shown_refusal))
                        .carried(refusal_presence),
                )
            })
    }
}
