use gpui::Role;
use ndekoui_gpui::file_drop::FileData;
use ndekoui_gpui::icons::{FileIcon, PaperclipIcon, UploadCloudIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_file_upload::{FileUpload, FileUploadContent, FileUploadTrigger};

const BYTES_PER_KILOBYTE: f64 = 1024.0;

const BYTES_PER_MEGABYTE: f64 = BYTES_PER_KILOBYTE * 1024.0;

#[derive(Clone, PartialEq)]
struct AttachedFile {
    id: String,
    name: String,
    size: f64,
}

fn size_label_of(bytes: f64) -> String {
    let is_large = bytes >= BYTES_PER_MEGABYTE;
    if is_large {
        let megabytes = bytes / BYTES_PER_MEGABYTE;
        let tenths = (megabytes * 10.0).round();
        let rounded_megabytes = tenths / 10.0;
        return format!("{rounded_megabytes:.1} MB");
    }
    let kilobytes = bytes / BYTES_PER_KILOBYTE;
    let whole_kilobytes = kilobytes.round();
    let rounded_kilobytes = whole_kilobytes.max(1.0);
    format!("{rounded_kilobytes} KB")
}

fn attached_file_of(file: &FileData, position: usize) -> AttachedFile {
    AttachedFile {
        id: format!("file-{position}"),
        name: file.name(),
        size: file.size() as f64,
    }
}

pub struct FileUploadDemo {
    key: Key,
}

component!(FileUploadDemo);
ndekoui_gpui::default_new!(FileUploadDemo);

#[allow(dead_code)]
impl FileUploadDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FileUploadDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let files = use_signal(window, cx, Vec::<AttachedFile>::new);
        let added_count = use_signal(window, cx, || 0_usize);
        let has_files = !files.read().is_empty();
        let add_files = move |added: Vec<FileData>| {
            let first_position = *added_count.peek();
            let mut attached = Vec::new();
            for (index, file) in added.iter().enumerate() {
                let position = first_position + index;
                attached.push(attached_file_of(file, position));
            }
            files.write().extend(attached);
            *added_count.write() += added.len();
        };
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);

        FileUpload::new()
            .on_files_added(add_files)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .w_full()
                            .max_w_80()
                            .flex_col()
                            .items_center()
                            .gap_3(),
                    )
                    .child(
                        FileUploadTrigger::new()
                            .look(trigger_look)
                            .child(PaperclipIcon::new())
                            .child("Attach files"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Or drop files anywhere on the page"),
                    )
                    .when(has_files, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .w_full()
                                        .flex_col()
                                        .gap_1p5()
                                        .text_size(px(13.0)),
                                )
                                .role(Role::List)
                                .children(files.read().iter().cloned().map(|file| {
                                    div()
                                        .id(file.id.clone())
                                        .look(
                                            Look::new()
                                                .ring(theme().hairline, theme().border)
                                                .flex()
                                                .items_center()
                                                .gap_2()
                                                .rounded(theme().radius_lg)
                                                .px_3()
                                                .py_2(),
                                        )
                                        .child(
                                            FileIcon::new().look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .size_4()
                                                    .flex_shrink_0(),
                                            ),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().min_w_0().flex_1().truncate())
                                                .child(file.name.clone()),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular(),
                                                )
                                                .child(size_label_of(file.size)),
                                        )
                                })),
                        )
                    }),
            )
            .child(
                FileUploadContent::new().child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().card)
                                .hairline_border()
                                .border_color(theme().foreground.opacity(0.25))
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap_2()
                                .rounded(theme().radius_2xl)
                                .border_dashed()
                                .px_10()
                                .py_8()
                                .text_center()
                                .shadow_css(&[BoxShadow::new(
                                    px(0.0),
                                    px(1.0),
                                    black().opacity(0.04),
                                )
                                .blur_radius(px(2.0))]),
                        )
                        .child(
                            UploadCloudIcon::new()
                                .look(Look::new().text_color(theme().muted_foreground).size_6()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_sm()
                                        .line_height(rems(1.25))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Drop files to attach them"),
                        ),
                ),
            )
    }
}
