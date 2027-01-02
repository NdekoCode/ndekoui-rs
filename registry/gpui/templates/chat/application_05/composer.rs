use gpui::{ClickEvent, Role};
use ndekoui_gpui::file_drop::FileData;
use ndekoui_gpui::icons::{CircleAlertIcon, CircleCheckIcon, PaperclipIcon, UploadCloudIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_file_upload::{FileUpload, FileUploadContent, use_file_upload};
use crate::components::ui::chat_prompt_input::{
    PromptInput, PromptInputActions, PromptInputSubmit, PromptInputTextarea,
};
use crate::components::ui::chat_prompt_suggestion::PromptSuggestion;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::attachment_list::{AttachmentList, format_bytes};
use super::data::{
    Attachment, AttachmentKind, MAX_BYTES, MAX_FILES, MODELS, ModelValue, SUGGESTIONS,
};
use super::model_picker::ModelPicker;
use super::presence::rise_presence_of;

fn notice_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .items_start()
        .gap_2()
        .px_1()
        .pt_3()
        .text_size(px(13.0))
}

fn drop_card_look() -> Look {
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
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

#[derive(Clone, Debug, PartialEq)]
pub struct SentPrompt {
    pub text: String,
    pub attachments: Vec<Attachment>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NoticeTone {
    Refusal,
    Sent,
}

#[derive(Clone, Debug, PartialEq)]
struct Notice {
    tone: NoticeTone,
    text: String,
}

fn kind_of(file: &FileData) -> AttachmentKind {
    let media_type = file.content_type().unwrap_or_default();
    let is_image = media_type.starts_with("image/");
    if is_image {
        return AttachmentKind::Image;
    }
    AttachmentKind::Document
}

fn model_label_of(value: ModelValue) -> &'static str {
    let model = MODELS.iter().find(|candidate| candidate.value == value);
    let label = model.map(|model| model.label);
    label.unwrap_or(value.as_str())
}

fn file_count_of(count: usize) -> String {
    if count == 1 {
        return "1 file".to_string();
    }
    format!("{count} files")
}

fn sent_text_of(model_label: &str, file_count: usize) -> String {
    if file_count == 0 {
        return format!("Sent to {model_label}");
    }
    let files = file_count_of(file_count);
    format!("Sent to {model_label} with {files}")
}

fn refusal_of(too_large_name: Option<String>, has_overflow: bool) -> Option<Notice> {
    if let Some(name) = too_large_name {
        let limit = format_bytes(MAX_BYTES);
        let text = format!("“{name}” is over {limit}. Attach a smaller copy");
        let tone = NoticeTone::Refusal;
        return Some(Notice { tone, text });
    }
    if has_overflow {
        let files = file_count_of(MAX_FILES);
        let text = format!("{files} fit in one prompt. Remove one to add another");
        let tone = NoticeTone::Refusal;
        return Some(Notice { tone, text });
    }
    None
}

fn is_sent_notice(notice: &Option<Notice>) -> bool {
    let Some(notice) = notice else {
        return false;
    };
    notice.tone == NoticeTone::Sent
}

fn notice_list_of(notice: &Option<Notice>) -> Vec<Notice> {
    notice.iter().cloned().collect()
}

fn has_text_of(text: &str) -> bool {
    let trimmed = text.trim();
    !trimmed.is_empty()
}

fn focus_at_end(id: String) {
    page::caret_at_end_id(&id);
}

#[derive(Clone, Copy)]
struct ComposerState {
    draft: Signal<String>,
    attachments: Signal<Vec<Attachment>>,
    model: Signal<ModelValue>,
    notice: Signal<Option<Notice>>,
    id_counter: Signal<usize>,
}

impl ComposerState {
    fn next_id(&self) -> String {
        let id_counter = self.id_counter;
        let current = *id_counter.peek();
        let count = current + 1;
        id_counter.set(count);
        format!("file-{count}")
    }

    fn set_notice(&self, next: Option<Notice>) {
        let notice = self.notice;
        notice.set(next);
    }

    fn add_files(&self, files: Vec<FileData>) {
        let held = self.attachments.peek().len();
        let room = MAX_FILES.saturating_sub(held);
        let mut accepted: Vec<Attachment> = Vec::new();
        let mut too_large_name: Option<String> = None;
        let mut has_overflow = false;
        for file in files {
            let size = file.size();
            let is_too_large = size > MAX_BYTES;
            if is_too_large {
                too_large_name = Some(file.name());
                continue;
            }
            let is_out_of_room = accepted.len() >= room;
            if is_out_of_room {
                has_overflow = true;
                continue;
            }
            let attachment = Attachment {
                id: self.next_id(),
                name: file.name(),
                size,
                kind: kind_of(&file),
            };
            accepted.push(attachment);
        }
        let attachments = self.attachments;
        attachments.with_mut(|current| current.extend(accepted));
        let refusal = refusal_of(too_large_name, has_overflow);
        self.set_notice(refusal);
    }

    fn remove_attachment(&self, id: &str) {
        let attachments = self.attachments;
        attachments.with_mut(|current| current.retain(|item| item.id != id));
        self.set_notice(None);
    }

    fn refuse_more_files(&self) {
        let refusal = refusal_of(None, true);
        self.set_notice(refusal);
    }

    fn change_draft(&self, value: String) {
        let draft = self.draft;
        draft.set(value);
        let is_sent = is_sent_notice(&self.notice.peek());
        if is_sent {
            self.set_notice(None);
        }
    }

    fn apply_suggestion(&self, text: &str, textarea_id: String) {
        let draft = self.draft;
        draft.set(text.to_string());
        focus_at_end(textarea_id);
    }

    fn send(&self, is_busy: bool, on_send: EventHandler<SentPrompt>) {
        if is_busy {
            return;
        }
        let has_text = has_text_of(&self.draft.peek());
        let held = self.attachments.peek().len();
        let has_attachments = held > 0;
        let can_send = has_text || has_attachments;
        if !can_send {
            return;
        }
        let chosen = *self.model.peek();
        let model_label = model_label_of(chosen);
        let sent_text = sent_text_of(model_label, held);
        let text = self.draft.peek().trim().to_string();
        let sent_attachments = self.attachments.peek().clone();
        let prompt = SentPrompt {
            text,
            attachments: sent_attachments,
        };
        on_send.call(prompt);
        let draft = self.draft;
        draft.set(String::new());
        let attachments = self.attachments;
        attachments.set(Vec::new());
        let tone = NoticeTone::Sent;
        let text = sent_text;
        let sent = Notice { tone, text };
        self.set_notice(Some(sent));
    }
}

struct NoticeIcon {
    key: Key,
    tone: NoticeTone,
}

component!(NoticeIcon);

impl NoticeIcon {
    #[track_caller]
    pub fn new(tone: NoticeTone) -> Self {
        Self {
            key: Key::here(),
            tone,
        }
    }
}

impl RenderOnce for NoticeIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { tone, .. } = self;

        match tone {
            NoticeTone::Refusal => CircleAlertIcon::new()
                .look(Look::new().text_color(theme().warning_foreground).size_4())
                .into_any_element(),
            NoticeTone::Sent => CircleCheckIcon::new()
                .look(Look::new().text_color(theme().success_foreground).size_4())
                .into_any_element(),
        }
    }
}

struct NoticeLine {
    key: Key,
    notice: Notice,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(NoticeLine);

impl NoticeLine {
    #[track_caller]
    pub fn new(notice: Notice, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            notice,
            presence,
            motion,
        }
    }
}

impl RenderOnce for NoticeLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            notice,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([notice_look(), presence.look()]))
            .child(
                div()
                    .look(Look::new().mt_px().flex_shrink_0())
                    .child(NoticeIcon::new(notice.tone)),
            )
            .child(notice.text.clone())
            .carried(presence)
    }
}

struct AttachButton {
    key: Key,
    is_full: bool,
    on_refuse: EventHandler<()>,
}

component!(AttachButton);

impl AttachButton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_full: false,
            on_refuse: Callback::new(|_| {}),
        }
    }

    pub fn is_full(mut self, is_full: bool) -> Self {
        self.is_full = is_full;
        self
    }

    pub fn on_refuse(mut self, on_refuse: impl Fn(()) + 'static) -> Self {
        self.on_refuse = Callback::new(on_refuse);
        self
    }
}

impl RenderOnce for AttachButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_full, on_refuse, ..
        } = self;

        let upload = use_file_upload(window, cx);
        let attach = move |_: ClickEvent| {
            if is_full {
                on_refuse.call(());
                return;
            }
            upload.open_picker();
        };
        let look = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
        let trigger_look = cn([look, Look::new().text_color(theme().muted_foreground)]);
        Tooltip::new()
            .child(
                TooltipTrigger::new()
                    .look(trigger_look)
                    .on_click(attach)
                    .aria_label("Attach files")
                    .child(PaperclipIcon::new()),
            )
            .child(TooltipContent::new().child("Attach files"))
    }
}

pub struct Composer {
    key: Key,
    is_busy: bool,
    placeholder: String,
    with_suggestions: bool,
    on_send: EventHandler<SentPrompt>,
    on_stop: EventHandler<()>,
}

component!(Composer);
ndekoui_gpui::default_new!(Composer);

#[allow(dead_code)]
impl Composer {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_busy: false,
            placeholder: String::new(),
            with_suggestions: false,
            on_send: Callback::new(|_| {}),
            on_stop: Callback::new(|_| {}),
        }
    }

    pub fn is_busy(mut self, is_busy: bool) -> Self {
        self.is_busy = is_busy;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn with_suggestions(mut self, with_suggestions: bool) -> Self {
        self.with_suggestions = with_suggestions;
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(SentPrompt) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }

    pub fn on_stop(mut self, on_stop: impl Fn(()) + 'static) -> Self {
        self.on_stop = Callback::new(on_stop);
        self
    }
}

impl RenderOnce for Composer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_busy,
            placeholder,
            with_suggestions,
            on_send,
            on_stop,
            ..
        } = self;

        let draft = use_signal(window, cx, String::new);
        let attachments = use_signal(window, cx, Vec::new);
        let model = use_signal(window, cx, || ModelValue::Deep);
        let notice: Signal<Option<Notice>> = use_signal(window, cx, || None);
        let id_counter = use_signal(window, cx, || 0_usize);
        let textarea_id = use_id(window, cx);
        let composer = ComposerState {
            draft,
            attachments,
            model,
            notice,
            id_counter,
        };
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let presence = rise_presence_of(should_reduce_motion());
        let is_idle = !is_busy;
        let draft_now = draft();
        let has_text = has_text_of(&draft_now);
        let attachments_now = attachments();
        let has_attachments = !attachments_now.is_empty();
        let can_send = has_text || has_attachments;
        let is_full = attachments_now.len() >= MAX_FILES;
        let is_draft_empty = draft_now.is_empty();
        let is_quiet = is_draft_empty && is_idle;
        let shows_suggestions = with_suggestions && is_quiet;
        let notice_now = notice();
        let notice_items = notice_list_of(&notice_now);
        let notice_list = use_presence_list(
            window,
            cx,
            &notice_items,
            |item: &Notice| item.text.clone(),
            PresenceMode::PopLayout,
        );
        let notice_rows = notice_list.rows();
        let suggestions_presence = use_presence(window, cx, shows_suggestions, presence);
        let file_limit = file_count_of(MAX_FILES);
        let size_limit = format_bytes(MAX_BYTES);
        let suggestion_items = SUGGESTIONS.iter().map(|suggestion| {
            let text = *suggestion;
            let focus_id = textarea_id.clone();
            div()
                .id(text)
                .child(PromptSuggestion::new().text(text).on_click({
                    let composer = composer.clone();
                    move |_| composer.apply_suggestion(text, focus_id.clone())
                }))
                .into_any_element()
        });

        div()
            .child(
                FileUpload::new()
                    .on_files_added({
                        let composer = composer.clone();
                        move |files: Vec<FileData>| composer.add_files(files)
                    })
                    .child(
                        PromptInput::new()
                            .value(draft_now)
                            .on_value_change({
                                let composer = composer.clone();
                                move |value: String| composer.change_draft(value)
                            })
                            .on_submit({
                                let composer = composer.clone();
                                let is_busy = is_busy.clone();
                                move |()| composer.send(is_busy, on_send.clone())
                            })
                            .is_loading(is_busy)
                            .child(
                                AnimatedSize::new()
                                    .child(AttachmentList::new(attachments_now).on_remove({
                                        let composer = composer.clone();
                                        move |id: String| composer.remove_attachment(&id)
                                    }))
                                    .child(
                                        PromptInputTextarea::new()
                                            .id(textarea_id.clone())
                                            .aria_label("Prompt")
                                            .placeholder(placeholder),
                                    )
                                    .child(
                                        PromptInputActions::new()
                                            .look(Look::new().justify_between().gap_2().pt_1())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .min_w_0()
                                                            .items_center()
                                                            .gap_1(),
                                                    )
                                                    .child(
                                                        AttachButton::new()
                                                            .is_full(is_full)
                                                            .on_refuse(move |()| {
                                                                composer.refuse_more_files()
                                                            }),
                                                    )
                                                    .child(
                                                        ModelPicker::new(model())
                                                            .on_change(move |next: ModelValue| {
                                                                model.set(next)
                                                            })
                                                            .disabled(false),
                                                    ),
                                            )
                                            .child(
                                                PromptInputSubmit::new()
                                                    .on_stop(move |event| on_stop.call(event))
                                                    .can_submit(can_send),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        FileUploadContent::new().child(
                            div()
                                .look(drop_card_look())
                                .child(UploadCloudIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_6(),
                                ))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_sm()
                                                .line_height(rems(1.25))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Drop files to attach them"),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(format!("Up to {file_limit}, {size_limit} each")),
                                ),
                        ),
                    ),
            )
            .child(
                AnimatedSize::new().child(div().children(notice_rows.into_iter().map(|row| {
                    NoticeLine::new(row.item, row.presence, presence).key(row.key.clone())
                }))),
            )
            .when(suggestions_presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new()
                                .mt_4()
                                .flex()
                                .flex_wrap()
                                .justify_center()
                                .gap_2(),
                            suggestions_presence.look(),
                        ]))
                        .role(Role::List)
                        .aria_label("Suggested prompts")
                        .children(suggestion_items)
                        .carried(suggestions_presence),
                )
            })
    }
}
