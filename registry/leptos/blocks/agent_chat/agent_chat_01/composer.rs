use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowUpIcon;
use ndekoui_leptos::motion::{
    EASE_IN_OUT, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::lib::agent_run::ApprovalDecision;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::EMAIL;

const SHELL: &str = "bg-card hairline-ring ring-foreground/12 rounded-2xl shadow-[0_1px_2px_rgb(0_0_0/0.05)] dark:bg-foreground/[0.04] dark:ring-foreground/15";

const FIELD_SHELL: &str = "has-[textarea:focus-visible]:ring-ring/25 flex items-end gap-2 p-2 transition-[box-shadow] duration-150 has-[textarea:focus-visible]:ring-[3px]";

const TEXTAREA: &str = "placeholder:text-muted-foreground/75 min-h-12 flex-1 resize-none bg-transparent px-1.5 py-1 text-base leading-normal outline-none md:text-[13px]";

const MORPH_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.98),
    blur: Some(4.0),
    ..Target::NONE
};

const MORPH_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const EXIT: Transition = Transition::tween(0.1, EASE_IN_OUT);

const MORPH: PresenceMotion = PresenceMotion {
    initial: MORPH_HIDDEN,
    animate: MORPH_SHOWN,
    exit: FADE_HIDDEN,
    transition: Transition::tween(0.22, EASE_OUT_STRONG),
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const MORPH_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: Transition::tween(0.15, EASE_IN_OUT),
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

fn morph_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return MORPH_FADE;
    }
    MORPH
}

fn is_send_key(event: &leptos::ev::KeyboardEvent) -> bool {
    let is_enter = event.key() == "Enter";
    let is_new_line = event.shift_key();
    let is_composing = event.is_composing();
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

/// What the composer shows: the request for a yes, with its title, or the
/// field. A leaving request keeps its title.
#[derive(Clone, PartialEq)]
enum Face {
    Approval(String),
    Field,
}

fn face_of(approval: Option<String>) -> Face {
    let Some(title) = approval else {
        return Face::Field;
    };
    Face::Approval(title)
}

fn face_key_of(face: &Face) -> &'static str {
    match face {
        Face::Approval(_) => "approval",
        Face::Field => "field",
    }
}

/// The email the assistant asks to send, with Deny and Allow.
#[component]
fn ApprovalCard(
    title: String,
    pressed: Signal<Option<&'static str>>,
    on_decide: Callback<ApprovalDecision>,
) -> impl IntoView {
    let allow_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("allow");
        pressed_solid_of(is_pressed).to_string()
    });
    let classes = cn(&[SHELL, "flex flex-col gap-3 p-3"]);

    view! {
        <section aria-label="Approval needed" class=classes>
            <header class="flex items-center gap-2.5">
                <BrandTile brand=BrandSlug::Gmail size=BrandTileSize::Lg />
                <h3 class="min-w-0 flex-1 truncate text-sm font-medium">{title}</h3>
                <Badge variant=BadgeVariant::Warning>"Waiting on you"</Badge>
            </header>
            <dl class="bg-foreground/[0.04] flex flex-col gap-1.5 rounded-lg p-3 text-[13px]">
                <div class="flex gap-2">
                    <dt class="text-muted-foreground w-14 shrink-0">"To"</dt>
                    <dd class="min-w-0 truncate">{EMAIL.to}</dd>
                </div>
                <div class="flex gap-2">
                    <dt class="text-muted-foreground w-14 shrink-0">"Subject"</dt>
                    <dd class="min-w-0 truncate">{EMAIL.subject}</dd>
                </div>
                <div class="flex gap-2">
                    <dt class="text-muted-foreground w-14 shrink-0">"Message"</dt>
                    <dd class="min-w-0">{EMAIL.body}</dd>
                </div>
            </dl>
            <div class="flex items-center justify-end gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Outline
                    on_click=move |_| on_decide.run(ApprovalDecision::Denied)
                >
                    "Deny"
                </Button>
                <Button
                    r#type="button"
                    on_click=move |_| on_decide.run(ApprovalDecision::Approved)
                    class=allow_class
                >
                    "Allow and send"
                </Button>
            </div>
        </section>
    }
}

/// Where the person types, sending on Enter while the field can send.
#[component]
fn Field(
    draft: Signal<String>,
    can_send: Signal<bool>,
    pressed: Signal<Option<&'static str>>,
    on_draft_change: Callback<String>,
    on_send: Callback<()>,
) -> impl IntoView {
    let send_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("send");
        pressed_solid_of(is_pressed).to_string()
    });
    let is_disabled = Signal::derive(move || !can_send.get());
    let handle_keys = move |event: leptos::ev::KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        if can_send.get_untracked() {
            on_send.run(());
        }
    };
    let change = move |event: leptos::ev::Event| {
        let text = event_target_value(&event);
        on_draft_change.run(text);
    };
    let classes = cn(&[SHELL, FIELD_SHELL]);

    view! {
        <div class=classes>
            <textarea
                prop:value=move || draft.get()
                rows="2"
                aria-label="Message to the assistant"
                placeholder="Ask about your accounts"
                on:input=change
                on:keydown=handle_keys
                class=TEXTAREA
            ></textarea>
            <Button
                r#type="button"
                size=ButtonSize::Icon
                attr:aria-label="Send the message"
                disabled=is_disabled
                on_click=move |_| on_send.run(())
                class=send_class
            >
                <ArrowUpIcon />
            </Button>
        </div>
    }
}

/// One face of the composer, entering, at rest or leaving.
#[component]
fn FaceRow(
    face: Face,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    draft: Signal<String>,
    can_send: Signal<bool>,
    pressed: Signal<Option<&'static str>>,
    on_draft_change: Callback<String>,
    on_send: Callback<()>,
    on_decide: Callback<ApprovalDecision>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let content = match face {
        Face::Approval(title) => {
            view! { <ApprovalCard title=title pressed=pressed on_decide=on_decide /> }.into_any()
        }
        Face::Field => view! {
            <Field
                draft=draft
                can_send=can_send
                pressed=pressed
                on_draft_change=on_draft_change
                on_send=on_send
            />
        }
        .into_any(),
    };

    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {content}
        </div>
    }
}

/// The request for a yes takes the place of the field, where the person was
/// typing, and gives it back.
#[component]
pub fn Composer(
    #[prop(into)] approval: Signal<Option<String>>,
    #[prop(into)] draft: Signal<String>,
    #[prop(into)] can_send: Signal<bool>,
    pressed: Signal<Option<&'static str>>,
    on_draft_change: Callback<String>,
    on_send: Callback<()>,
    on_decide: Callback<ApprovalDecision>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let morph = Signal::derive(move || morph_of(should_reduce_motion.get()));
    let face = Signal::derive(move || face_of(approval.get()));
    let swap = use_swap(face, face_key_of);

    view! {
        <AnimatedSize>
            <For each=move || swap.rows() key=|row| row.key let:row>
                <FaceRow
                    face=row.item
                    presence=row.presence
                    motion=morph
                    draft=draft
                    can_send=can_send
                    pressed=pressed
                    on_draft_change=on_draft_change
                    on_send=on_send
                    on_decide=on_decide
                />
            </For>
        </AnimatedSize>
    }
}
