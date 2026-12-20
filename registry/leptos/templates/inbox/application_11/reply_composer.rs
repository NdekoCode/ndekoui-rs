use leptos::ev;
use leptos::html::P;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::icons::{CircleCheckIcon, SendIcon, UndoIcon};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::EMPTY_SEND_HINT;
use super::draft_card::DraftCard;
use super::session::{DraftStatus, SendStatus, TicketLive};

const SHELL: &str = "bg-card hairline-ring ring-foreground/12 has-[textarea:focus-visible]:ring-ring/25 dark:bg-foreground/[0.04] dark:ring-foreground/15 flex flex-col rounded-2xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[box-shadow] duration-150 has-[textarea:focus-visible]:ring-[3px]";

const FIELD: &str = "placeholder:text-muted-foreground/75 field-sizing-content max-h-[9lh] min-h-[2lh] resize-none bg-transparent px-1.5 py-1 text-base leading-normal outline-none md:text-[13px]";

/// The gap under the draft sits inside what resizes, so an empty draft area
/// takes no room at all.
const TRACE: &str = "text-muted-foreground mb-2 flex min-h-7 items-center gap-1.5 px-1 text-xs transition-opacity duration-300 starting:opacity-0";

/// `NUDGE`: motion's `x` keyframes, played once over 0.28 seconds.
const NUDGE_KEYFRAMES: &str = r#"[{"transform":"translateX(0px)","easing":"ease-in-out"},{"transform":"translateX(-4px)","easing":"ease-in-out"},{"transform":"translateX(4px)","easing":"ease-in-out"},{"transform":"translateX(0px)"}]"#;

const NUDGE_TIMING: &str = r#"{"duration":280}"#;

/// What the draft area shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DraftArea {
    Card,
    Inserted,
    Discarded,
    Empty,
}

fn draft_area_of(draft: DraftStatus) -> DraftArea {
    match draft {
        DraftStatus::Streaming | DraftStatus::Ready => DraftArea::Card,
        DraftStatus::Inserted => DraftArea::Inserted,
        DraftStatus::Discarded => DraftArea::Discarded,
        DraftStatus::None | DraftStatus::Closed => DraftArea::Empty,
    }
}

const fn morph_state_of(send: SendStatus) -> MorphState {
    match send {
        SendStatus::Idle => MorphState::Idle,
        SendStatus::Sending => MorphState::Busy,
        SendStatus::Sent => MorphState::Done,
    }
}

fn send_labels() -> MorphLabels {
    MorphLabels::new("Send", "Sending", "Sent")
}

fn described_by_of(shows_hint: bool, hint_id: &str) -> Option<String> {
    if shows_hint {
        return Some(hint_id.to_string());
    }
    None
}

fn placeholder_of(draft: DraftStatus) -> &'static str {
    if draft == DraftStatus::Streaming {
        return "The copilot is drafting a reply";
    }
    "Write a reply"
}

/// `element.animate(keyframes, options)`, both written as JSON.
fn animate(element: &Element, keyframes: &str, options: &str) {
    let Ok(keyframes) = JSON::parse(keyframes) else {
        return;
    };
    let Ok(options) = JSON::parse(options) else {
        return;
    };
    let key = JsValue::from_str("animate");
    let Ok(method) = Reflect::get(element, &key) else {
        return;
    };
    let Ok(method) = method.dyn_into::<Function>() else {
        return;
    };
    let _ = method.call2(element, &keyframes, &options);
}

/// A refused send nudges its reason once. Reduced motion keeps it still.
fn use_nudge_on_refusal(empty_sends: Signal<u32>, shows_hint: Signal<bool>) -> NodeRef<P> {
    let hint = NodeRef::<P>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let count = empty_sends.get();
        let is_shown = shows_hint.get_untracked();
        let is_still = should_reduce_motion.get_untracked();
        let is_refusal = count > 0;
        let can_nudge = is_refusal && is_shown;
        if !can_nudge || is_still {
            return;
        }
        request_animation_frame(move || {
            let Some(element) = hint.get_untracked() else {
                return;
            };
            animate(&element, NUDGE_KEYFRAMES, NUDGE_TIMING);
        });
    });
    hint
}

/// The draft card while it streams and waits, then a line that keeps a
/// trace of what happened to it.
#[component]
fn DraftAreaView(
    area: Memo<DraftArea>,
    is_streaming: Signal<bool>,
    is_active: Signal<bool>,
    is_insert_pressed: Signal<bool>,
    on_insert: Callback<()>,
    on_edit: Callback<()>,
    on_discard: Callback<()>,
    on_restore: Callback<()>,
) -> impl IntoView {
    move || match area.get() {
        DraftArea::Card => view! {
            <div class="pb-2">
                <DraftCard
                    is_streaming=is_streaming
                    is_active=is_active
                    is_insert_pressed=is_insert_pressed
                    on_insert=on_insert
                    on_edit=on_edit
                    on_discard=on_discard
                />
            </div>
        }
        .into_any(),
        DraftArea::Inserted => view! {
            <p class=TRACE>
                <CircleCheckIcon class="text-success-foreground size-3.5 shrink-0" />
                "Draft inserted. Read it through before you send"
            </p>
        }
        .into_any(),
        DraftArea::Discarded => view! {
            <p class=TRACE>
                "Draft discarded"
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:data-draft-restore="true"
                    on_click=move |_: ev::MouseEvent| on_restore.run(())
                    class="text-muted-foreground h-6 px-1.5"
                >
                    <UndoIcon class="size-3.5" />
                    "Restore"
                </Button>
            </p>
        }
        .into_any(),
        DraftArea::Empty => ().into_any(),
    }
}

/// The draft arrives in the box a person answers from, above the field it
/// will be inserted into.
#[component]
pub fn ReplyComposer(
    #[prop(into)] live: Signal<TicketLive>,
    #[prop(into)] draft: Signal<DraftStatus>,
    #[prop(into)] shows_send_hint: Signal<bool>,
    #[prop(into)] empty_sends: Signal<u32>,
    #[prop(into)] is_active: Signal<bool>,
    #[prop(into)] is_insert_pressed: Signal<bool>,
    #[prop(into)] is_send_pressed: Signal<bool>,
    on_type: Callback<String>,
    on_send: Callback<()>,
    on_insert: Callback<()>,
    on_edit: Callback<()>,
    on_discard: Callback<()>,
    on_restore: Callback<()>,
) -> impl IntoView {
    let hint_id = StoredValue::new(use_id());
    let hint = use_nudge_on_refusal(empty_sends, shows_send_hint);
    let area = Memo::new(move |_| draft_area_of(draft.get()));
    let is_streaming = Signal::derive(move || draft.get() == DraftStatus::Streaming);
    let reply = move || live.with(|live| live.reply.clone());
    let send_state = Signal::derive(move || {
        let send = live.with(|live| live.send);
        morph_state_of(send)
    });
    let send_class = Signal::derive(move || {
        let class = pressed_solid_of(is_send_pressed.get());
        class.to_string()
    });
    let is_invalid = move || {
        let shows_hint = shows_send_hint.get();
        shows_hint.to_string()
    };
    let described_by = move || {
        let shows_hint = shows_send_hint.get();
        hint_id.with_value(|id| described_by_of(shows_hint, id))
    };
    let placeholder = move || placeholder_of(draft.get());
    let change = move |event: ev::Event| {
        let text = event_target_value(&event);
        on_type.run(text);
    };
    let send_from_keys = move |event: ev::KeyboardEvent| {
        let has_modifier = event.meta_key() || event.ctrl_key();
        let is_send_key = event.key() == "Enter" && has_modifier;
        if !is_send_key {
            return;
        }
        event.prevent_default();
        on_send.run(());
    };
    let shortcut = || {
        view! {
            <p class="text-muted-foreground hidden items-center gap-1.5 text-xs @md:flex">
                <KbdGroup attr:aria-hidden="true">
                    <Kbd>"Ctrl"</Kbd>
                    <Kbd>"Enter"</Kbd>
                </KbdGroup>
                <span class="sr-only">"Control or Command with Enter"</span>
                "sends"
            </p>
        }
    };

    view! {
        <div class=SHELL>
            <AnimatedSize>
                <DraftAreaView
                    area=area
                    is_streaming=is_streaming
                    is_active=is_active
                    is_insert_pressed=is_insert_pressed
                    on_insert=on_insert
                    on_edit=on_edit
                    on_discard=on_discard
                    on_restore=on_restore
                />
            </AnimatedSize>
            <textarea
                data-reply-field="true"
                prop:value=reply
                rows="2"
                aria-label="Reply to the customer"
                aria-invalid=is_invalid
                aria-describedby=described_by
                placeholder=placeholder
                on:input=change
                on:keydown=send_from_keys
                class=FIELD
            ></textarea>
            <div class="flex min-h-7 items-center gap-2 pt-2">
                <div class="min-w-0 flex-1 px-1.5">
                    <Show when=move || shows_send_hint.get() fallback=shortcut>
                        <p
                            node_ref=hint
                            id=hint_id.get_value()
                            class="text-destructive-ink text-xs"
                        >
                            {EMPTY_SEND_HINT}
                        </p>
                    </Show>
                </div>
                <MorphButton
                    r#type="button"
                    size=ButtonSize::Sm
                    attr:data-reply-send="true"
                    state=send_state
                    labels=send_labels()
                    idle_icon=|| view! { <SendIcon /> }
                    on_click=move |_: ev::MouseEvent| on_send.run(())
                    class=send_class
                />
            </div>
        </div>
    }
}
