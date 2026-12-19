use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{
    ArrowLeftIcon, ArrowRightIcon, BookOpenIcon, CheckIcon, RefreshCwIcon, SendIcon, UndoIcon,
};
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::streamed_text::StreamedInk;
use crate::components::ui::textarea::Textarea;

use super::data::{Article, Conversation, ME, TopicId, WRITER, articles_of, topic_label_of};
use super::session::{ConversationLive, SendStatus, draft_of};

/// How long one word of a rewritten draft takes to follow the one before
/// it.
const WORD_MS: u32 = 40;

const SOURCE: &str = "bg-card dark:bg-foreground/[0.06] flex h-6 max-w-full items-center gap-1.5 rounded-full ps-2 pe-2.5 text-xs";

const BACK: &str = "text-muted-foreground -ms-1.5 shrink-0 @3xl:hidden";

const HEADING: &str = "focus-visible:ring-ring/25 rounded-sm text-sm leading-7 font-medium text-balance outline-none focus-visible:ring-[3px]";

const MESSAGE: &str =
    "bg-foreground/[0.06] rounded-2xl rounded-es-md px-3.5 py-2 text-[13px] leading-relaxed";

const SENT: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] max-w-[85%] rounded-2xl rounded-ee-md px-3.5 py-2 text-[13px] leading-relaxed whitespace-pre-line shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn send_state_of(status: SendStatus) -> MorphState {
    match status {
        SendStatus::Open => MorphState::Idle,
        SendStatus::Sending => MorphState::Busy,
        SendStatus::Handled => MorphState::Done,
    }
}

fn send_labels() -> MorphLabels {
    MorphLabels::new("Send", "Sending", "Sent")
}

fn topic_variant_of(topic: TopicId) -> BadgeVariant {
    if topic == TopicId::Urgent {
        return BadgeVariant::Destructive;
    }
    BadgeVariant::Secondary
}

/// Draft 2 of 2 while the words are the agent's, and whose they are once a
/// person changed them.
fn version_line_of(conversation: &Conversation, live: &ConversationLive) -> String {
    if live.edited.is_some() {
        return String::from("Edited by you");
    }
    let number = live.variant + 1;
    let count = conversation.drafts.len();
    format!("Draft {number} of {count}")
}

fn editing_text_of(live: &ConversationLive) -> String {
    let editing = live.editing.clone();
    editing.unwrap_or_default()
}

/// The reply that was sent, or the last one while it leaves.
fn kept_text_of(current: Option<String>, last: Option<&String>) -> String {
    if let Some(text) = current {
        return text;
    }
    let Some(kept) = last else {
        return String::new();
    };
    kept.clone()
}

fn is_pressed_in(pressed: Signal<Option<&'static str>>, control: &str) -> bool {
    let held = pressed.get();
    held == Some(control)
}

fn source_item(article: &'static Article) -> impl IntoView {
    view! {
        <li class=SOURCE>
            <BookOpenIcon class="text-muted-foreground size-3.5 shrink-0" />
            <span class="min-w-0 truncate">{article.title}</span>
        </li>
    }
}

/// The reply the agent drafted, the articles it is drawn from, and what a
/// person can do with it: send, edit or rewrite.
#[component]
fn DraftCard(
    conversation: &'static Conversation,
    #[prop(into)] live: Signal<ConversationLive>,
    #[prop(into)] is_streaming: Signal<bool>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_send: Callback<()>,
    on_edit: Callback<()>,
    on_type: Callback<String>,
    on_save: Callback<()>,
    on_cancel: Callback<()>,
    on_regenerate: Callback<()>,
) -> impl IntoView {
    let field_id = StoredValue::new(use_id());
    let is_editing = Memo::new(move |_| live.with(|current| current.editing.is_some()));
    let is_sending =
        Signal::derive(move || live.with(|current| current.status == SendStatus::Sending));
    let editing_text = Signal::derive(move || live.with(editing_text_of));
    let is_empty = Signal::derive(move || editing_text.with(|text| text.trim().is_empty()));
    let version_line =
        Signal::derive(move || live.with(|current| version_line_of(conversation, current)));
    let rewrites = Memo::new(move |_| live.with(|current| current.rewrites));
    let draft = Signal::derive(move || live.with(|current| draft_of(conversation, current)));
    let send_state = Signal::derive(move || live.with(|current| send_state_of(current.status)));
    let send_class = Signal::derive(move || {
        let is_pressed = is_pressed_in(pressed, "send");
        pressed_solid_of(is_pressed).to_string()
    });
    let edit_class = Signal::derive(move || {
        let is_pressed = is_pressed_in(pressed, "edit");
        pressed_quiet_of(is_pressed).to_string()
    });
    let regenerate_class = Signal::derive(move || {
        let is_pressed = is_pressed_in(pressed, "regenerate");
        cn(&["text-muted-foreground", pressed_quiet_of(is_pressed)])
    });
    let save_class = Signal::derive(move || {
        let is_pressed = is_pressed_in(pressed, "save");
        pressed_solid_of(is_pressed).to_string()
    });
    let send = move |_: ev::MouseEvent| on_send.run(());
    let edit = move |_: ev::MouseEvent| on_edit.run(());
    let regenerate = move |_: ev::MouseEvent| on_regenerate.run(());
    let save = move |_: ev::MouseEvent| on_save.run(());
    let cancel = move |_: ev::MouseEvent| on_cancel.run(());
    // A rewritten draft arrives as a new text, so its words fade in again.
    let paragraph = move || {
        rewrites.track();
        view! {
            <p class="text-[13px] leading-relaxed whitespace-pre-line">
                <StreamedInk text=draft is_streaming=is_streaming word_ms=WORD_MS />
            </p>
        }
    };
    let reply_label = format!("Reply to {}", conversation.customer);
    let reply_label = StoredValue::new(reply_label);
    let sources = articles_of(conversation);
    let source_items = sources.into_iter().map(source_item);

    view! {
        <section
            aria-label="Draft reply"
            class="bg-foreground/[0.04] flex flex-col gap-3 rounded-xl p-3.5"
        >
            <header class="flex items-center gap-2">
                <MeshTile seed=WRITER.name color=series_color_of(WRITER.series) />
                <h3 class="min-w-0 flex-1 truncate text-[13px] font-medium">
                    "Draft by "
                    {WRITER.name}
                </h3>
                <Swap swap_key=version_line class="text-muted-foreground text-xs tabular-nums">
                    {move || version_line.get()}
                </Swap>
            </header>
            <Show when=move || !is_editing.get()>{paragraph}</Show>
            <Show when=move || is_editing.get()>
                <div class="flex flex-col gap-1.5">
                    <label for=field_id.get_value() class="sr-only">
                        {reply_label.get_value()}
                    </label>
                    <Textarea
                        value=editing_text
                        on_value_change=on_type
                        attr:id=field_id.get_value()
                        attr:data-draft-field="true"
                    />
                </div>
            </Show>
            <ul aria-label="Sources" class="flex flex-wrap gap-1.5">
                {source_items.collect_view()}
            </ul>
            <Show when=move || !is_editing.get()>
                <div class="flex flex-wrap items-center gap-2">
                    <MorphButton
                        r#type="button"
                        size=ButtonSize::Sm
                        attr:data-send="true"
                        state=send_state
                        labels=send_labels()
                        idle_icon=|| view! { <SendIcon /> }
                        on_click=send
                        class=send_class
                    />
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Outline
                        attr:data-edit="true"
                        disabled=is_sending
                        on_click=edit
                        class=edit_class
                    >
                        "Edit"
                    </Button>
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Ghost
                        disabled=is_sending
                        on_click=regenerate
                        class=regenerate_class
                    >
                        <RefreshCwIcon />
                        "Regenerate"
                    </Button>
                </div>
            </Show>
            <Show when=move || is_editing.get()>
                <div class="flex flex-wrap items-center gap-2">
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        disabled=is_empty
                        focusable_when_disabled=true
                        on_click=save
                        class=save_class
                    >
                        "Save draft"
                    </Button>
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Ghost
                        on_click=cancel
                    >
                        "Cancel"
                    </Button>
                </div>
            </Show>
        </section>
    }
}

/// What is left once the reply is sent: reopen it, or go to the next
/// conversation that waits.
#[component]
fn Handled(
    #[prop(into)] has_next: Signal<bool>,
    on_reopen: Callback<()>,
    on_next: Callback<()>,
) -> impl IntoView {
    let reopen = move |_: ev::MouseEvent| on_reopen.run(());
    let next = move |_: ev::MouseEvent| on_next.run(());
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <p class="text-muted-foreground flex min-w-0 flex-1 items-center gap-1.5 text-xs">
                <CheckIcon class="text-success-foreground size-3.5 shrink-0" />
                "Handled. Your reply is in the thread"
            </p>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                attr:data-reopen="true"
                on_click=reopen
                class="text-muted-foreground"
            >
                <UndoIcon />
                "Reopen"
            </Button>
            <Show when=move || has_next.get()>
                <Button r#type="button" size=ButtonSize::Sm attr:data-next="true" on_click=next>
                    "Next conversation"
                    <ArrowRightIcon />
                </Button>
            </Show>
        </div>
    }
}

/// The conversation on one side of the thread, the reply on the other, and
/// under them what is left to do.
#[component]
pub fn ReadingPane(
    conversation: &'static Conversation,
    #[prop(into)] live: Signal<ConversationLive>,
    #[prop(into)] is_streaming: Signal<bool>,
    #[prop(into)] has_next: Signal<bool>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_back: Callback<()>,
    on_send: Callback<()>,
    on_edit: Callback<()>,
    on_type: Callback<String>,
    on_save: Callback<()>,
    on_cancel: Callback<()>,
    on_regenerate: Callback<()>,
    on_reopen: Callback<()>,
    on_next: Callback<()>,
) -> impl IntoView {
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_presence = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let is_handled = Memo::new(move |_| live.with(|current| current.status == SendStatus::Handled));
    let has_sent = Signal::derive(move || live.with(|current| current.sent.is_some()));
    let presence = use_presence(has_sent, row_presence);
    // The reply leaves with the words it showed.
    let shown_sent = Memo::new(move |last: Option<&String>| {
        let current = live.with(|current| current.sent.clone());
        kept_text_of(current, last)
    });
    let back = move |_: ev::MouseEvent| on_back.run(());
    let back_class = Signal::derive(move || {
        let is_pressed = is_pressed_in(pressed, "back");
        cn(&[BACK, pressed_quiet_of(is_pressed)])
    });
    let byline = format!("{}, {}", conversation.customer, conversation.company);
    let received = format!("{} ago", conversation.received_ago);
    let topic_label = topic_label_of(conversation.topic);

    view! {
        <section aria-labelledby=labelled_by class="flex min-w-0 flex-1 flex-col gap-4">
            <header class="flex items-start gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:data-back="true"
                    attr:aria-label="Back to the conversations"
                    on_click=back
                    class=back_class
                >
                    <ArrowLeftIcon />
                </Button>
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <h2 id=heading_id data-pane-heading="true" tabindex="-1" class=HEADING>
                        {conversation.subject}
                    </h2>
                    <p class="text-muted-foreground flex min-w-0 items-center gap-1.5 text-xs">
                        <CompanyMark seed=conversation.company size=CompanyMarkSize::Sm />
                        <span class="truncate">{byline}</span>
                    </p>
                </div>
                <Badge variant=topic_variant_of(conversation.topic) class="mt-1">
                    {topic_label}
                </Badge>
            </header>
            <div class="flex flex-col">
                <div class="flex items-end gap-2 pb-3">
                    <Avatar seed=conversation.customer class="size-7" />
                    <div class="flex max-w-[85%] flex-col gap-1">
                        <p class=MESSAGE>{conversation.message}</p>
                        <p class="text-muted-foreground ps-1 text-xs tabular-nums">{received}</p>
                    </div>
                </div>
                <Show when=move || presence.is_mounted()>
                    <div
                        class="-mx-1 overflow-hidden px-1"
                        style=move || presence.style()
                        node_ref=presence.node()
                    >
                        <div class="flex items-end justify-end gap-2 pb-3">
                            <p class=SENT>{move || shown_sent.get()}</p>
                            <Avatar seed=ME.name class="size-7" />
                        </div>
                    </div>
                </Show>
            </div>
            <AnimatedSize>
                <Show when=move || !is_handled.get()>
                    <DraftCard
                        conversation=conversation
                        live=live
                        is_streaming=is_streaming
                        pressed=pressed
                        on_send=on_send
                        on_edit=on_edit
                        on_type=on_type
                        on_save=on_save
                        on_cancel=on_cancel
                        on_regenerate=on_regenerate
                    />
                </Show>
                <Show when=move || is_handled.get()>
                    <Handled has_next=has_next on_reopen=on_reopen on_next=on_next />
                </Show>
            </AnimatedSize>
        </section>
    }
}
