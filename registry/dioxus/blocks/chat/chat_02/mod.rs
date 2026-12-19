pub mod attachment_list;
pub mod data;
pub mod model_picker;
pub mod presence;
pub mod submit_button;

use dioxus::prelude::*;
use ndekoui_dioxus::file_drop::FileData;
use ndekoui_dioxus::icons::{CircleAlertIcon, CircleCheckIcon, PaperclipIcon, UploadCloudIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_file_upload::{FileUpload, FileUploadContent, use_file_upload};
use crate::components::ui::chat_prompt_input::{
    PromptInput, PromptInputActions, PromptInputTextarea,
};
use crate::components::ui::chat_prompt_suggestion::PromptSuggestion;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use self::attachment_list::{AttachmentList, format_bytes};
use self::data::{
    Attachment, AttachmentKind, MAX_BYTES, MAX_FILES, MODELS, ModelValue, SENDING_MS, SENT_MS,
    SUGGESTIONS, seed_attachments,
};
use self::model_picker::ModelPicker;
use self::presence::rise_presence_of;
use self::submit_button::{SubmitButton, SubmitPhase};

const NOTICE: &str = "text-muted-foreground flex items-start gap-2 px-1 pt-3 text-[13px]";

const DROP_CARD: &str = "bg-card hairline-border border-foreground/25 flex flex-col items-center gap-2 rounded-2xl border-dashed px-10 py-8 text-center shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// Puts the caret at the end of the field whose id is sent, focused, once
/// the page has drawn the new text.
const FOCUS_AT_END: &str = r#"
const id = await dioxus.recv();
requestAnimationFrame(() => {
  const element = document.getElementById(id);
  if (!(element instanceof HTMLTextAreaElement)) {
    return;
  }
  const end = element.value.length;
  element.focus();
  element.setSelectionRange(end, end);
});
"#;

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
        let text = format!("\u{201c}{name}\u{201d} is over {limit}. Attach a smaller copy");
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
    let script = document::eval(FOCUS_AT_END);
    let _ = script.send(id);
}

/// The state of the composer that adding, removing and sending change
/// together.
#[derive(Clone, Copy)]
struct Composer {
    draft: Signal<String>,
    attachments: Signal<Vec<Attachment>>,
    model: Signal<ModelValue>,
    phase: Signal<SubmitPhase>,
    notice: Signal<Option<Notice>>,
    id_counter: Signal<usize>,
    timers: Timeouts,
}

impl Composer {
    fn next_id(&self) -> String {
        let mut id_counter = self.id_counter;
        let current = *id_counter.peek();
        let count = current + 1;
        id_counter.set(count);
        format!("file-{count}")
    }

    fn set_notice(&self, next: Option<Notice>) {
        let mut notice = self.notice;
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
        let mut attachments = self.attachments;
        attachments.with_mut(|current| current.extend(accepted));
        let refusal = refusal_of(too_large_name, has_overflow);
        self.set_notice(refusal);
    }

    fn remove_attachment(&self, id: &str) {
        let mut attachments = self.attachments;
        attachments.with_mut(|current| current.retain(|item| item.id != id));
        self.set_notice(None);
    }

    fn refuse_more_files(&self) {
        let refusal = refusal_of(None, true);
        self.set_notice(refusal);
    }

    fn change_draft(&self, value: String) {
        let mut draft = self.draft;
        draft.set(value);
        let is_sent = is_sent_notice(&self.notice.peek());
        if is_sent {
            self.set_notice(None);
        }
    }

    fn apply_suggestion(&self, text: &str, textarea_id: String) {
        let mut draft = self.draft;
        draft.set(text.to_string());
        focus_at_end(textarea_id);
    }

    fn finish_send(&self, sent_text: String) {
        let mut phase = self.phase;
        phase.set(SubmitPhase::Sent);
        let mut draft = self.draft;
        draft.set(String::new());
        let mut attachments = self.attachments;
        attachments.set(Vec::new());
        let tone = NoticeTone::Sent;
        let text = sent_text;
        let sent = Notice { tone, text };
        self.set_notice(Some(sent));
    }

    fn rest(&self) {
        let mut phase = self.phase;
        phase.set(SubmitPhase::Idle);
    }

    fn send(&self) {
        let is_idle = *self.phase.peek() == SubmitPhase::Idle;
        if !is_idle {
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
        let mut phase = self.phase;
        phase.set(SubmitPhase::Sending);
        self.set_notice(None);
        let composer = *self;
        let finish = move || composer.finish_send(sent_text);
        self.timers.schedule(finish, SENDING_MS);
        let rest = move || composer.rest();
        let rest_at = SENDING_MS + SENT_MS;
        self.timers.schedule(rest, rest_at);
    }
}

/// The icon a notice of `tone` leads with.
#[component]
fn NoticeIcon(tone: NoticeTone) -> Element {
    match tone {
        NoticeTone::Refusal => rsx! {
            CircleAlertIcon { class: "text-warning-foreground size-4" }
        },
        NoticeTone::Sent => rsx! {
            CircleCheckIcon { class: "text-success-foreground size-4" }
        },
    }
}

/// What the composer last said: a refusal or a sent note, rising in.
#[component]
fn NoticeLine(notice: Notice, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        p {
            class: NOTICE,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            span { class: "mt-px shrink-0",
                NoticeIcon { tone: notice.tone }
            }
            "{notice.text}"
        }
    }
}

/// Opens the file picker, or says why no file fits once the prompt is full.
/// It is the action's button, drawn with the tooltip trigger.
#[component]
fn AttachButton(is_full: bool, disabled: bool, on_refuse: EventHandler<()>) -> Element {
    let upload = use_file_upload();
    let attach = move |_: MouseEvent| {
        if is_full {
            on_refuse.call(());
            return;
        }
        upload.open_picker();
    };
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
    let trigger_class = cn(&[look.as_str(), "text-muted-foreground"]);
    rsx! {
        Tooltip {
            TooltipTrigger {
                class: trigger_class,
                button_disabled: disabled,
                onclick: attach,
                aria_label: "Attach files",
                PaperclipIcon {}
            }
            TooltipContent { "Attach files" }
        }
    }
}

/// A composer that drafts with a model: files attached by the picker or a
/// drop on the page, a model to pick, suggested prompts while the field is
/// empty, and a send button that says it is sending, then sent.
#[component]
pub fn Chat02() -> Element {
    let draft = use_signal(String::new);
    let attachments = use_signal(seed_attachments);
    let mut model = use_signal(|| ModelValue::Deep);
    let phase = use_signal(|| SubmitPhase::Idle);
    let notice: Signal<Option<Notice>> = use_signal(|| None);
    let id_counter = use_signal(|| 0_usize);
    let timers = use_timeouts();
    let textarea_id = use_id();
    let composer = Composer {
        draft,
        attachments,
        model,
        phase,
        notice,
        id_counter,
        timers,
    };
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence = rise_presence_of(should_reduce_motion());
    let current_phase = phase();
    let is_idle = current_phase == SubmitPhase::Idle;
    let is_working = !is_idle;
    let draft_now = draft();
    let has_text = has_text_of(&draft_now);
    let attachments_now = attachments();
    let has_attachments = !attachments_now.is_empty();
    let can_send = has_text || has_attachments;
    let is_full = attachments_now.len() >= MAX_FILES;
    let is_draft_empty = draft_now.is_empty();
    let shows_suggestions = is_draft_empty && is_idle;
    let notice_now = notice();
    let notice_items = notice_list_of(&notice_now);
    let notice_list = use_presence_list(
        &notice_items,
        |item: &Notice| item.text.clone(),
        PresenceMode::PopLayout,
    );
    let notice_rows = notice_list.rows();
    let suggestions_presence = use_presence(shows_suggestions, presence);
    let file_limit = file_count_of(MAX_FILES);
    let size_limit = format_bytes(MAX_BYTES);
    let suggestion_items = SUGGESTIONS.iter().map(|suggestion| {
        let text = *suggestion;
        let focus_id = textarea_id.clone();
        rsx! {
            li { key: "{text}",
                PromptSuggestion {
                    text,
                    onclick: move |_| composer.apply_suggestion(text, focus_id.clone()),
                }
            }
        }
    });

    rsx! {
        div { class: "bg-background text-foreground flex min-h-dvh w-full flex-col items-center px-4 pt-16 pb-10 sm:pt-24",
            div { class: "w-full max-w-xl",
                div { class: "mb-5 space-y-1.5 text-center",
                    h1 { class: "text-xl font-semibold text-balance sm:text-2xl",
                        "Draft with Quillstone"
                    }
                    p { class: "text-muted-foreground text-sm text-balance",
                        "Attach notes or a page, pick a model and say what you need"
                    }
                }

                FileUpload {
                    on_files_added: move |files: Vec<FileData>| composer.add_files(files),
                    disabled: is_working,
                    PromptInput {
                        value: draft_now,
                        on_value_change: move |value: String| composer.change_draft(value),
                        on_submit: move |()| composer.send(),
                        is_loading: is_working,
                        AnimatedSize {
                            AttachmentList {
                                attachments: attachments_now,
                                on_remove: move |id: String| composer.remove_attachment(&id),
                                disabled: is_working,
                            }
                            PromptInputTextarea {
                                id: textarea_id.clone(),
                                aria_label: "Prompt",
                                placeholder: "Ask Quillstone to draft, rewrite or summarise",
                                readonly: is_working,
                            }
                            PromptInputActions { class: "justify-between gap-2 pt-1",
                                div { class: "flex min-w-0 items-center gap-1",
                                    AttachButton {
                                        is_full,
                                        disabled: is_working,
                                        on_refuse: move |()| composer.refuse_more_files(),
                                    }
                                    ModelPicker {
                                        value: model(),
                                        on_change: move |next: ModelValue| model.set(next),
                                        disabled: is_working,
                                    }
                                }
                                SubmitButton {
                                    phase: current_phase,
                                    can_send,
                                    on_send: move |()| composer.send(),
                                }
                            }
                        }
                    }
                    FileUploadContent {
                        div { class: DROP_CARD,
                            UploadCloudIcon { class: "text-muted-foreground size-6" }
                            p { class: "text-sm font-medium", "Drop files to attach them" }
                            p { class: "text-muted-foreground text-xs",
                                "Up to {file_limit}, {size_limit} each"
                            }
                        }
                    }
                }

                AnimatedSize {
                    div { aria_live: "polite",
                        for row in notice_rows {
                            NoticeLine {
                                key: "{row.key}",
                                notice: row.item,
                                presence: row.presence,
                                motion: presence,
                            }
                        }
                    }
                }

                if suggestions_presence.is_mounted() {
                    ul {
                        aria_label: "Suggested prompts",
                        class: "mt-4 flex flex-wrap justify-center gap-2",
                        style: suggestions_presence.style(),
                        "data-ndekoui-presence": suggestions_presence.mark(),
                        onmounted: move |event| suggestions_presence.on_mounted(event),
                        {suggestion_items}
                    }
                }
            }
        }
    }
}
