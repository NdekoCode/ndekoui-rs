use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CircleXIcon, ReceiptIcon};
use ndekoui_leptos::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::fade_presence;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::spinner::Spinner;

use super::data::REFUND;
use super::session::{Decision, RefundStatus};

const SECTION: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-opacity duration-300 outline-none starting:opacity-0";

const BODY: &str = "focus-visible:ring-ring/25 flex flex-col gap-3 rounded-xl p-3 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const REQUEST_FACE: &str = "request";

const RESULT_FACE: &str = "result";

fn view_key_of(is_asking: bool) -> &'static str {
    if is_asking {
        return REQUEST_FACE;
    }
    RESULT_FACE
}

fn status_key_of(status: RefundStatus) -> &'static str {
    match status {
        RefundStatus::None => "none",
        RefundStatus::Asking => "asking",
        RefundStatus::Issuing => "issuing",
        RefundStatus::Issued => "issued",
        RefundStatus::Denied => "denied",
    }
}

/// On a phone the title is only read out.
fn title_of(is_compact: bool, title_id: String) -> AnyView {
    if is_compact {
        return view! {
            <h3 id=title_id class="sr-only">
                "Issue this refund"
            </h3>
        }
        .into_any();
    }
    view! {
        <div class="flex items-center gap-2.5">
            <span
                aria-hidden="true"
                class="keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md"
            >
                <ReceiptIcon class="size-3.5" />
            </span>
            <h3 id=title_id class="min-w-0 flex-1 text-[13px] font-medium">
                "Issue this refund"
            </h3>
            <Badge variant=BadgeVariant::Warning>"Waiting on you"</Badge>
        </div>
    }
    .into_any()
}

/// On a phone the request keeps to the amount, the reason and the answer.
fn details_of(is_compact: bool) -> AnyView {
    if is_compact {
        return view! { <p class="text-muted-foreground truncate text-xs">{REFUND.reason}</p> }
            .into_any();
    }
    view! {
        <dl class="bg-foreground/[0.04] flex flex-col gap-1.5 rounded-lg p-2.5 text-xs">
            <div class="flex gap-2">
                <dt class="text-muted-foreground w-14 shrink-0">"Reason"</dt>
                <dd class="min-w-0">{REFUND.reason}</dd>
            </div>
            <div class="flex gap-2">
                <dt class="text-muted-foreground w-14 shrink-0">"Order"</dt>
                <dd class="min-w-0 font-mono">{REFUND.order}</dd>
            </div>
        </dl>
    }
    .into_any()
}

/// On a phone the request sits above the reply box, where it keeps to the
/// amount, the reason and the answer. Enter on the card allows, Escape
/// anywhere in it denies.
#[component]
fn RequestBody(
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    is_compact: bool,
    on_decide: Callback<Decision>,
) -> impl IntoView {
    let title_id = use_id();
    let keys_id = use_id();
    let decide_from_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Escape" {
            event.prevent_default();
            on_decide.run(Decision::Denied);
            return;
        }
        let is_on_card = event.target() == event.current_target();
        let is_enter = key == "Enter";
        if is_enter && is_on_card {
            event.prevent_default();
            on_decide.run(Decision::Approved);
        }
    };
    let allow_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("allow");
        pressed_solid_of(is_pressed).to_string()
    });
    let allow = move |_: ev::MouseEvent| on_decide.run(Decision::Approved);
    let deny = move |_: ev::MouseEvent| on_decide.run(Decision::Denied);
    let labelled_by = title_id.clone();
    let described_by = keys_id.clone();

    view! {
        <div
            role="group"
            tabindex="0"
            aria-labelledby=labelled_by
            aria-describedby=described_by
            on:keydown=decide_from_keys
            class=BODY
        >
            {title_of(is_compact, title_id)}
            <div class="flex flex-wrap items-baseline gap-x-2 gap-y-1">
                <span class="text-2xl leading-8 font-semibold tabular-nums">{REFUND.amount}</span>
                <span class="text-muted-foreground flex items-center gap-1.5 text-xs">
                    "to"
                    <BrandTile brand=REFUND.card_brand />
                    {REFUND.card}
                </span>
            </div>
            {details_of(is_compact)}
            <div class="flex flex-wrap items-center gap-2">
                <Button r#type="button" size=ButtonSize::Sm on_click=allow class=allow_class>
                    "Allow"
                    <Kbd class="ms-0.5">"Enter"</Kbd>
                </Button>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    on_click=deny
                >
                    "Deny"
                    <Kbd class="ms-0.5">"Esc"</Kbd>
                </Button>
                <Badge variant=BadgeVariant::Secondary class="ms-auto">
                    "Illustrative"
                </Badge>
                <span id=keys_id class="sr-only">
                    "Enter allows, Escape denies"
                </span>
            </div>
        </div>
    }
}

fn result_glyph_of(status: RefundStatus) -> AnyView {
    if status == RefundStatus::Issuing {
        return view! { <Spinner attr:aria-hidden="true" /> }.into_any();
    }
    if status == RefundStatus::Denied {
        return view! { <CircleXIcon class="text-muted-foreground size-4 shrink-0" /> }.into_any();
    }
    view! { <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw /> }
        .into_any()
}

fn result_line_of(status: RefundStatus) -> String {
    if status == RefundStatus::Issuing {
        return format!("Issuing {}", REFUND.amount);
    }
    if status == RefundStatus::Denied {
        return "No refund issued. The reply only says one was asked for".to_string();
    }
    format!("Refunded {} to {}", REFUND.amount, REFUND.card)
}

#[component]
fn ResultLine(#[prop(into)] status: Signal<RefundStatus>) -> impl IntoView {
    let swap_key = Signal::derive(move || {
        let key = status_key_of(status.get());
        key.to_string()
    });
    // Keyed by status in React: the line comes back and fades in.
    let line = move || {
        let current = status.get();
        view! {
            <p class="min-w-0 transition-opacity duration-300 starting:opacity-0">
                {result_line_of(current)}
            </p>
        }
    };

    view! {
        <div class="flex min-h-11 items-start gap-2.5 p-3 text-[13px] leading-5">
            <Swap swap_key=swap_key class="mt-px">
                {result_glyph_of(status.get_untracked())}
            </Swap>
            {line}
        </div>
    }
}

/// One face of the request, fading in or out as the other takes its place.
#[component]
fn FaceRow(
    face: &'static str,
    presence: PresenceRow,
    status: Signal<RefundStatus>,
    pressed: Signal<Option<&'static str>>,
    is_compact: bool,
    on_decide: Callback<Decision>,
) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    let is_request = face == REQUEST_FACE;

    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            <Show
                when=move || is_request
                fallback=move || view! { <ResultLine status=status /> }
            >
                <RequestBody pressed=pressed is_compact=is_compact on_decide=on_decide />
            </Show>
        </div>
    }
}

/// The request resizes into one line that keeps a trace of what the person
/// decided.
#[component]
pub fn RefundRequest(
    #[prop(into)] status: Signal<RefundStatus>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    #[prop(optional)] is_compact: bool,
    on_decide: Callback<Decision>,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let status = Memo::new(move |_| status.get());
    let face = Signal::derive(move || {
        let is_asking = status.get() == RefundStatus::Asking;
        view_key_of(is_asking)
    });
    let faces = use_swap(face, |face: &&'static str| *face);
    let section_class = cn(&[SECTION, class]);
    let status = Signal::from(status);

    view! {
        <section data-request="true" tabindex="-1" aria-label="Refund request" class=section_class>
            <AnimatedSize>
                <For each=move || faces.rows() key=|row| row.key let:row>
                    <FaceRow
                        face=row.item
                        presence=row.presence
                        status=status
                        pressed=pressed
                        is_compact=is_compact
                        on_decide=on_decide
                    />
                </For>
            </AnimatedSize>
        </section>
    }
}
