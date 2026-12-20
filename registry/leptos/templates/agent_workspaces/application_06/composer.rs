use leptos::ev;
use leptos::html::{Input, P};
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::HtmlElement;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::file_drop::{File, take_picked_files};
use ndekoui_leptos::icons::{ArrowUpIcon, HourglassIcon, PaperclipIcon};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::chips::{AttachmentChip, SkillChip, ToolChip};
use super::data::{
    Attachment, AttachmentKind, Effort, FULL_HINT, QUEUE_FULL_HINT, SkillId, ToolId,
};
use super::effort_ramp::EffortRamp;
use super::queue_tray::QueueTray;
use super::session::{Hint, Outgoing};
use super::tools_menu::ToolsMenu;

const SHELL: &str = "bg-card hairline-ring ring-foreground/12 has-[textarea:focus-visible]:ring-ring/25 dark:bg-foreground/[0.04] dark:ring-foreground/15 relative flex flex-col rounded-2xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[box-shadow] duration-150 has-[textarea:focus-visible]:ring-[3px]";

const FIELD: &str = "placeholder:text-muted-foreground/75 field-sizing-content max-h-[8lh] min-h-[2lh] resize-none bg-transparent px-1.5 py-1 text-base leading-normal outline-none md:text-[13px]";

/// The nudge of a refused request, as motion's `x` keyframes over 0.28
/// seconds.
const NUDGE_KEYFRAMES: &str = r#"[{"transform":"translateX(0px)"},{"transform":"translateX(-4px)"},{"transform":"translateX(4px)"},{"transform":"translateX(0px)"}]"#;

const NUDGE_OPTIONS: &str = r#"{"duration":280,"easing":"ease-in-out"}"#;

fn hint_text_of(hint: Hint) -> &'static str {
    match hint {
        Hint::None => "",
        Hint::Attachments => FULL_HINT,
        Hint::Queue => QUEUE_FULL_HINT,
    }
}

fn kind_of(file: &File) -> AttachmentKind {
    let media_type = file.type_();
    if media_type.starts_with("image/") {
        return AttachmentKind::Photo;
    }
    AttachmentKind::File
}

fn described_by_of(has_hint: bool, hint_id: &str) -> Option<String> {
    if has_hint {
        return Some(hint_id.to_string());
    }
    None
}

fn is_send_key(event: &ev::KeyboardEvent) -> bool {
    let is_enter = event.key() == "Enter";
    let is_new_line = event.shift_key();
    let is_composing = event.is_composing();
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

fn send_label_of(is_busy: bool) -> &'static str {
    if is_busy {
        return "Queue the message";
    }
    "Send the message"
}

fn send_key_of(is_busy: bool) -> &'static str {
    if is_busy {
        return "queue";
    }
    "send"
}

fn send_icon_of(is_busy: bool) -> AnyView {
    if is_busy {
        return view! { <HourglassIcon /> }.into_any();
    }
    view! { <ArrowUpIcon /> }.into_any()
}

fn nudge(element: &HtmlElement) {
    let Ok(keyframes) = JSON::parse(NUDGE_KEYFRAMES) else {
        return;
    };
    let Ok(options) = JSON::parse(NUDGE_OPTIONS) else {
        return;
    };
    let key = JsValue::from_str("animate");
    let Ok(found) = Reflect::get(element, &key) else {
        return;
    };
    let Ok(animate) = found.dyn_into::<Function>() else {
        return;
    };
    let _ = animate.call2(element, &keyframes, &options);
}

/// Why the composer refused, nudged each time it refuses again.
#[component]
fn HintLine(id: String, hint: Signal<Hint>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let line = NodeRef::<P>::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = line.get() else {
            return;
        };
        if should_reduce_motion.get_untracked() {
            return;
        }
        nudge(&element);
    });
    let text = move || hint_text_of(hint.get());

    view! {
        <p node_ref=line id=id class="text-destructive-ink px-1.5 pt-2 text-xs">
            {text}
        </p>
    }
}

/// Nothing is uploaded here: a picked file is only listed, by its name and
/// its size.
#[component]
pub fn Composer(
    #[prop(into)] draft: Signal<String>,
    #[prop(into)] placeholder: Signal<String>,
    #[prop(into)] can_send: Signal<bool>,
    #[prop(into)] is_busy: Signal<bool>,
    #[prop(into)] attachments: Signal<Vec<Attachment>>,
    #[prop(into)] tool_ids: Signal<Vec<ToolId>>,
    #[prop(into)] skill_ids: Signal<Vec<SkillId>>,
    #[prop(into)] effort: Signal<Effort>,
    #[prop(into)] queue: Signal<Vec<Outgoing>>,
    #[prop(into)] hint: Signal<Hint>,
    #[prop(into)] refusals: Signal<u32>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_draft_change: Callback<String>,
    on_send: Callback<()>,
    on_attach: Callback<Vec<Attachment>>,
    on_detach: Callback<String>,
    on_toggle_tool: Callback<ToolId>,
    on_toggle_skill: Callback<SkillId>,
    on_effort_change: Callback<Effort>,
    on_remove_queued: Callback<usize>,
) -> impl IntoView {
    let hint_id = StoredValue::new(use_id());
    let picker = NodeRef::<Input>::new();
    let picked_count = StoredValue::new(0_usize);
    let has_hint = Memo::new(move |_| hint.get() != Hint::None);
    let has_queue = move || queue.with(|current| !current.is_empty());
    let has_chips = move || {
        let files = attachments.with(Vec::len);
        let tools = tool_ids.with(Vec::len);
        let skills = skill_ids.with(Vec::len);
        files + tools + skills > 0
    };
    let is_attach_pressed = Signal::derive(move || pressed.get() == Some("attach"));
    let is_tools_pressed = Signal::derive(move || pressed.get() == Some("tools"));
    let is_effort_pressed = Signal::derive(move || pressed.get() == Some("effort"));
    let attach_class = move || {
        let press = pressed_quiet_of(is_attach_pressed.get());
        cn(&["text-muted-foreground", press])
    };
    let send_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("send");
        let press = pressed_solid_of(is_pressed);
        cn(&["ms-auto", press])
    });
    let send_label = move || send_label_of(is_busy.get());
    let send_key = Signal::derive(move || send_key_of(is_busy.get()).to_string());
    let is_send_disabled = Signal::derive(move || !can_send.get());
    let invalid = move || has_hint.get().to_string();
    let described_by = move || hint_id.with_value(|id| described_by_of(has_hint.get(), id));

    let send_from_keys = move |event: ev::KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        if can_send.get_untracked() {
            on_send.run(());
        }
    };
    let change = move |event: ev::Event| {
        let text = event_target_value(&event);
        on_draft_change.run(text);
    };
    let open_picker = move |_: ev::MouseEvent| {
        let Some(input) = picker.get_untracked() else {
            return;
        };
        input.click();
    };
    let attachment_of = move |file: File| {
        picked_count.update_value(|count| *count += 1);
        let count = picked_count.get_value();
        Attachment {
            id: format!("picked-{count}"),
            kind: kind_of(&file),
            name: file.name(),
            bytes: file.size() as u64,
        }
    };
    let attach_picked = move |event: ev::Event| {
        let files = take_picked_files(&event);
        if files.is_empty() {
            return;
        }
        let picked = files.into_iter().map(attachment_of);
        let picked: Vec<Attachment> = picked.collect();
        on_attach.run(picked);
    };

    view! {
        <div class=SHELL>
            <AnimatedSize>
                <Show when=has_queue>
                    <QueueTray queue=queue on_remove=on_remove_queued />
                </Show>
            </AnimatedSize>
            <AnimatedSize>
                <Show when=has_chips>
                    <ul aria-label="Added to this message" class="flex flex-wrap gap-1.5 pb-2">
                        <For each=move || attachments.get() key=|file| file.id.clone() let:file>
                            <AttachmentChip attachment=file on_remove=on_detach />
                        </For>
                        <For each=move || tool_ids.get() key=|id| *id let:id>
                            <ToolChip tool_id=id on_remove=on_toggle_tool />
                        </For>
                        <For each=move || skill_ids.get() key=|id| *id let:id>
                            <SkillChip skill_id=id on_remove=on_toggle_skill />
                        </For>
                    </ul>
                </Show>
            </AnimatedSize>
            <textarea
                data-composer-field="true"
                prop:value=move || draft.get()
                rows="2"
                aria-label="Message to the agent"
                aria-invalid=invalid
                aria-describedby=described_by
                placeholder=move || placeholder.get()
                on:input=change
                on:keydown=send_from_keys
                class=FIELD
            ></textarea>
            <div class="flex flex-wrap items-center gap-1 pt-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Attach photos or files"
                    on_click=open_picker
                    class=Signal::derive(attach_class)
                >
                    <PaperclipIcon />
                </Button>
                <input
                    node_ref=picker
                    type="file"
                    multiple=true
                    tabindex="-1"
                    aria-hidden="true"
                    on:change=attach_picked
                    class="sr-only"
                />
                <ToolsMenu
                    tool_ids=tool_ids
                    skill_ids=skill_ids
                    is_pressed=is_tools_pressed
                    on_toggle_tool=on_toggle_tool
                    on_toggle_skill=on_toggle_skill
                />
                <EffortRamp
                    value=effort
                    is_pressed=is_effort_pressed
                    on_value_change=on_effort_change
                />
                <Button
                    r#type="button"
                    size=ButtonSize::Icon
                    attr:aria-label=send_label
                    disabled=is_send_disabled
                    on_click=move |_| on_send.run(())
                    class=send_class
                >
                    <Swap swap_key=send_key>{send_icon_of(is_busy.get_untracked())}</Swap>
                </Button>
            </div>
            <Show when=move || has_hint.get()>
                <For
                    each=move || [refusals.get()]
                    key=|refusal| *refusal
                    children=move |_| {
                        let id = hint_id.get_value();
                        view! { <HintLine id=id hint=hint /> }
                    }
                />
            </Show>
        </div>
    }
}

/// Said in place of the composer on a session that only shows a summary.
#[component]
pub fn ReadOnlyNote(on_new_session: Callback<()>) -> impl IntoView {
    view! {
        <div class="bg-foreground/[0.04] flex flex-wrap items-center gap-x-3 gap-y-1.5 rounded-2xl px-3 py-2 text-[13px]">
            <p class="text-muted-foreground min-w-0 flex-1">
                "This session is read only. Start a new one to write."
            </p>
            <Button
                r#type="button"
                size=ButtonSize::Sm
                variant=ButtonVariant::Outline
                on_click=move |_| on_new_session.run(())
            >
                "New session"
            </Button>
        </div>
    }
}
