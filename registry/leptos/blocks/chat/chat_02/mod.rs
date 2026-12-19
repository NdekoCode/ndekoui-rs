pub mod attachment_list;
pub mod data;
pub mod model_picker;
pub mod presence;
pub mod submit_button;

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlTextAreaElement;
use ndekoui_leptos::file_drop::File;
use ndekoui_leptos::icons::{CircleAlertIcon, CircleCheckIcon, PaperclipIcon, UploadCloudIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_timeouts::use_timeouts;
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

fn kind_of(file: &File) -> AttachmentKind {
    let is_image = file.type_().starts_with("image/");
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

fn utf16_length_of(text: &str) -> u32 {
    let units = text.encode_utf16().count();
    u32::try_from(units).unwrap_or(u32::MAX)
}

/// Puts the caret at the end of the field with `id`, focused.
fn focus_at_end(id: &str) {
    let Some(element) = document().get_element_by_id(id) else {
        return;
    };
    let Ok(field) = element.dyn_into::<HtmlTextAreaElement>() else {
        return;
    };
    let end = utf16_length_of(&field.value());
    let _ = field.focus();
    let _ = field.set_selection_range(end, end);
}

/// The icon a notice of `tone` leads with.
#[component]
fn NoticeIcon(tone: NoticeTone) -> impl IntoView {
    match tone {
        NoticeTone::Refusal => {
            view! { <CircleAlertIcon class="text-warning-foreground size-4" /> }.into_any()
        }
        NoticeTone::Sent => {
            view! { <CircleCheckIcon class="text-success-foreground size-4" /> }.into_any()
        }
    }
}

/// What the composer last said: a refusal or a sent note, rising in.
#[component]
fn NoticeLine(
    notice: Notice,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let Notice { tone, text } = notice;
    view! {
        <p class=NOTICE style=move || presence.style() node_ref=presence.node()>
            <span class="mt-px shrink-0">
                <NoticeIcon tone=tone />
            </span>
            {text}
        </p>
    }
}

/// Opens the file picker, or says why no file fits once the prompt is full.
/// It is the action's button, drawn with the tooltip trigger.
#[component]
fn AttachButton(
    #[prop(into)] is_full: Signal<bool>,
    #[prop(into)] disabled: Signal<bool>,
    on_refuse: Callback<()>,
) -> impl IntoView {
    let upload = use_file_upload();
    let attach = move |_: ev::MouseEvent| {
        if is_full.get_untracked() {
            on_refuse.run(());
            return;
        }
        upload.open_picker();
    };
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
    let trigger_class = cn(&[look.as_str(), "text-muted-foreground"]);
    view! {
        <Tooltip>
            <TooltipTrigger
                class=trigger_class
                button_disabled=disabled
                on_click=attach
                attr:aria-label="Attach files"
            >
                <PaperclipIcon />
            </TooltipTrigger>
            <TooltipContent>"Attach files"</TooltipContent>
        </Tooltip>
    }
}

/// A composer that drafts with a model: files attached by the picker or a
/// drop on the page, a model to pick, suggested prompts while the field is
/// empty, and a send button that says it is sending, then sent.
#[component]
pub fn Chat02() -> impl IntoView {
    let draft = RwSignal::new(String::new());
    let attachments = RwSignal::new(seed_attachments());
    let model = RwSignal::new(ModelValue::Deep);
    let phase = RwSignal::new(SubmitPhase::Idle);
    let notice: RwSignal<Option<Notice>> = RwSignal::new(None);
    let id_counter = StoredValue::new(0_usize);
    let timers = use_timeouts();
    let textarea_id = StoredValue::new(use_id());
    let should_reduce_motion = use_prefers_reduced_motion();
    let presence = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let is_idle = Signal::derive(move || phase.get() == SubmitPhase::Idle);
    let is_working = Signal::derive(move || !is_idle.get());
    let can_send = Signal::derive(move || {
        let has_text = draft.with(|value| !value.trim().is_empty());
        let has_attachments = attachments.with(|current| !current.is_empty());
        has_text || has_attachments
    });
    let is_full = Signal::derive(move || attachments.with(|current| current.len() >= MAX_FILES));
    let shows_suggestions = Signal::derive(move || {
        let is_draft_empty = draft.with(String::is_empty);
        is_draft_empty && is_idle.get()
    });

    let next_id = move || {
        id_counter.update_value(|count| *count += 1);
        let count = id_counter.get_value();
        format!("file-{count}")
    };
    let add_files = move |files: Vec<File>| {
        let held = attachments.with_untracked(Vec::len);
        let room = MAX_FILES.saturating_sub(held);
        let mut accepted: Vec<Attachment> = Vec::new();
        let mut too_large_name: Option<String> = None;
        let mut has_overflow = false;
        for file in files {
            let size = file.size() as u64;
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
                id: next_id(),
                name: file.name(),
                size,
                kind: kind_of(&file),
            };
            accepted.push(attachment);
        }
        attachments.update(|current| current.extend(accepted));
        let refusal = refusal_of(too_large_name, has_overflow);
        notice.set(refusal);
    };
    let remove_attachment = Callback::new(move |id: String| {
        attachments.update(|current| current.retain(|item| item.id != id));
        notice.set(None);
    });
    let refuse_more_files = Callback::new(move |()| {
        let refusal = refusal_of(None, true);
        notice.set(refusal);
    });
    let change_model = Callback::new(move |next: ModelValue| model.set(next));
    let change_draft = move |value: String| {
        draft.set(value);
        let is_sent = notice.with_untracked(is_sent_notice);
        if is_sent {
            notice.set(None);
        }
    };
    let apply_suggestion = move |text: &'static str| {
        draft.set(text.to_string());
        let id = textarea_id.get_value();
        request_animation_frame(move || focus_at_end(&id));
    };
    let send = Callback::new(move |()| {
        if !is_idle.get_untracked() {
            return;
        }
        if !can_send.get_untracked() {
            return;
        }
        let chosen = model.get_untracked();
        let model_label = model_label_of(chosen);
        let file_count = attachments.with_untracked(Vec::len);
        let sent_text = sent_text_of(model_label, file_count);
        phase.set(SubmitPhase::Sending);
        notice.set(None);
        let finish = move || {
            phase.set(SubmitPhase::Sent);
            draft.set(String::new());
            attachments.set(Vec::new());
            let tone = NoticeTone::Sent;
            let text = sent_text;
            let sent = Notice { tone, text };
            notice.set(Some(sent));
        };
        timers.schedule(finish, SENDING_MS);
        let rest = move || phase.set(SubmitPhase::Idle);
        let rest_at = SENDING_MS + SENT_MS;
        timers.schedule(rest, rest_at);
    });

    let current_draft = Signal::derive(move || Some(draft.get()));
    let notice_items = Signal::derive(move || notice.with(notice_list_of));
    let notice_rows = use_presence_list(
        notice_items,
        |item: &Notice| item.text.clone(),
        PresenceMode::PopLayout,
    );
    let suggestions_presence = use_presence(shows_suggestions, presence);
    let suggestion_items = move || {
        SUGGESTIONS
            .iter()
            .map(|suggestion| {
                let text = *suggestion;
                view! {
                    <li>
                        <PromptSuggestion text=text on_click=move |_| apply_suggestion(text) />
                    </li>
                }
            })
            .collect_view()
    };

    view! {
        <div class="bg-background text-foreground flex min-h-dvh w-full flex-col items-center px-4 pt-16 pb-10 sm:pt-24">
            <div class="w-full max-w-xl">
                <div class="mb-5 space-y-1.5 text-center">
                    <h1 class="text-xl font-semibold text-balance sm:text-2xl">
                        "Draft with Quillstone"
                    </h1>
                    <p class="text-muted-foreground text-sm text-balance">
                        "Attach notes or a page, pick a model and say what you need"
                    </p>
                </div>

                <FileUpload on_files_added=add_files disabled=is_working>
                    <PromptInput
                        value=current_draft
                        on_value_change=change_draft
                        on_submit=send
                        is_loading=is_working
                    >
                        <AnimatedSize>
                            <AttachmentList
                                attachments=attachments
                                on_remove=remove_attachment
                                disabled=is_working
                            />
                            <PromptInputTextarea
                                attr:id=textarea_id.get_value()
                                attr:aria-label="Prompt"
                                attr:placeholder="Ask Quillstone to draft, rewrite or summarise"
                                attr:readonly=move || is_working.get()
                            />
                            <PromptInputActions class="justify-between gap-2 pt-1">
                                <div class="flex min-w-0 items-center gap-1">
                                    <AttachButton
                                        is_full=is_full
                                        disabled=is_working
                                        on_refuse=refuse_more_files
                                    />
                                    <ModelPicker
                                        value=model
                                        on_change=change_model
                                        disabled=is_working
                                    />
                                </div>
                                <SubmitButton phase=phase can_send=can_send on_send=send />
                            </PromptInputActions>
                        </AnimatedSize>
                    </PromptInput>
                    <FileUploadContent>
                        <div class=DROP_CARD>
                            <UploadCloudIcon class="text-muted-foreground size-6" />
                            <p class="text-sm font-medium">"Drop files to attach them"</p>
                            <p class="text-muted-foreground text-xs">
                                "Up to " {file_count_of(MAX_FILES)} ", "
                                {format_bytes(MAX_BYTES)} " each"
                            </p>
                        </div>
                    </FileUploadContent>
                </FileUpload>

                <AnimatedSize>
                    <div aria-live="polite">
                        <For each=move || notice_rows.rows() key=|row| row.key.clone() let:row>
                            <NoticeLine notice=row.item presence=row.presence motion=presence />
                        </For>
                    </div>
                </AnimatedSize>

                <Show when=move || suggestions_presence.is_mounted()>
                    <ul
                        aria-label="Suggested prompts"
                        class="mt-4 flex flex-wrap justify-center gap-2"
                        style=move || suggestions_presence.style()
                        node_ref=suggestions_presence.node()
                    >
                        {suggestion_items}
                    </ul>
                </Show>
            </div>
        </div>
    }
}
