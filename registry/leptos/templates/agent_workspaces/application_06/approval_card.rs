use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::CircleXIcon;
use ndekoui_leptos::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::use_id;

use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::fade_presence;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::spinner::Spinner;
use crate::components::ui::wash::Wash;

use super::data::{
    DECLINED_LINE, Person, REMINDER_PREVIEW, REQUEST_RECIPIENTS, SENT_LINE, StepId, UNPAID_TOTAL,
};
use super::session::{Decision, StepStatus, Turn, TurnStage};

const SECTION: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-opacity duration-300 outline-none starting:opacity-0";

const BODY: &str = "focus-visible:ring-ring/25 relative isolate flex flex-col gap-3 rounded-xl p-3 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const REQUEST_FACE: &str = "request";

const RESULT_FACE: &str = "result";

/// Where the request to send the reminders stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestView {
    None,
    Asking,
    Sending,
    Sent,
    Denied,
}

fn is_reminders_done(turn: &Turn) -> bool {
    let mut steps = turn.steps.iter();
    let run = steps.find(|candidate| candidate.id == StepId::Reminders);
    run.is_some_and(|found| found.status == StepStatus::Done)
}

/// The request while it waits, then a line that keeps a trace of the
/// decision.
pub fn request_view_of(turn: &Turn) -> RequestView {
    if turn.stage == TurnStage::Asking {
        return RequestView::Asking;
    }
    match turn.decision {
        Some(Decision::Denied) => RequestView::Denied,
        Some(Decision::Approved) if is_reminders_done(turn) => RequestView::Sent,
        Some(Decision::Approved) => RequestView::Sending,
        None => RequestView::None,
    }
}

fn view_key_of(is_asking: bool) -> &'static str {
    if is_asking {
        return REQUEST_FACE;
    }
    RESULT_FACE
}

fn request_key_of(view: RequestView) -> &'static str {
    match view {
        RequestView::None => "none",
        RequestView::Asking => "asking",
        RequestView::Sending => "sending",
        RequestView::Sent => "sent",
        RequestView::Denied => "denied",
    }
}

fn recipient_of(person: &'static Person) -> impl IntoView + use<> {
    view! { <Avatar seed=person.name class="ring-card size-5 ring-2" /> }
}

/// What would be sent and to whom, with Allow and Deny. Enter on the card
/// allows, Escape anywhere in it denies.
#[component]
fn RequestBody(
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_decide: Callback<Decision>,
) -> impl IntoView {
    let title_id = use_id();
    let keys_id = use_id();
    let others = UNPAID_TOTAL.count - REQUEST_RECIPIENTS.len();
    let first = REQUEST_RECIPIENTS[0].name;
    let second = REQUEST_RECIPIENTS[1].name;
    let named = format!("{first}, {second} and {others} more");
    let title = format!("Send {} reminders on WhatsApp", UNPAID_TOTAL.count);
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
    let recipients = REQUEST_RECIPIENTS.iter().map(recipient_of);
    let recipients = recipients.collect_view();

    view! {
        <div
            role="group"
            tabindex="0"
            aria-labelledby=labelled_by
            aria-describedby=described_by
            on:keydown=decide_from_keys
            class=BODY
        >
            <Wash color="var(--warning)" />
            <div class="flex items-center gap-2.5">
                <BrandTile brand=BrandSlug::WhatsApp size=BrandTileSize::Lg title="WhatsApp" />
                <div class="flex min-w-0 flex-1 flex-col leading-tight">
                    <h2 id=title_id class="text-sm font-medium">
                        {title}
                    </h2>
                    <span class="text-muted-foreground truncate text-xs">
                        "One message to each customer"
                    </span>
                </div>
                <Badge variant=BadgeVariant::Warning class="hidden @md:inline-flex">
                    "Waiting on you"
                </Badge>
            </div>
            <div class="bg-foreground/[0.04] flex flex-col gap-2 rounded-lg p-2.5 text-xs">
                <p class="flex items-center gap-1.5">
                    <span class="flex items-center -space-x-1.5">{recipients}</span>
                    <span class="text-muted-foreground min-w-0 truncate">{named}</span>
                </p>
                <p class="leading-relaxed">{REMINDER_PREVIEW}</p>
            </div>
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
                <span id=keys_id class="sr-only">
                    "Enter allows, Escape denies"
                </span>
            </div>
        </div>
    }
}

fn result_glyph_of(request: RequestView) -> AnyView {
    if request == RequestView::Sending {
        return view! { <Spinner attr:aria-hidden="true" /> }.into_any();
    }
    if request == RequestView::Denied {
        return view! { <CircleXIcon class="text-muted-foreground size-4 shrink-0" /> }.into_any();
    }
    view! { <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw /> }
        .into_any()
}

fn result_line_of(request: RequestView) -> String {
    if request == RequestView::Sending {
        return format!("Sending {} reminders", UNPAID_TOTAL.count);
    }
    if request == RequestView::Denied {
        return DECLINED_LINE.to_string();
    }
    SENT_LINE.to_string()
}

/// The trace a decision leaves: what is being sent, what was, or that
/// nothing was.
#[component]
fn ResultLine(#[prop(into)] request: Signal<RequestView>) -> impl IntoView {
    let swap_key = Signal::derive(move || {
        let key = request_key_of(request.get());
        key.to_string()
    });
    // Keyed by view in React: the line comes back and fades in.
    let line = move || {
        let current = request.get();
        view! {
            <p class="min-w-0 transition-opacity duration-300 starting:opacity-0">
                {result_line_of(current)}
            </p>
        }
    };

    view! {
        <div class="flex min-h-11 items-start gap-2.5 p-3 text-[13px] leading-5">
            <Swap swap_key=swap_key class="mt-px">
                {result_glyph_of(request.get_untracked())}
            </Swap>
            {line}
        </div>
    }
}

/// One face of the card, fading in or out as the other takes its place.
#[component]
fn FaceRow(
    face: &'static str,
    presence: PresenceRow,
    request: Signal<RequestView>,
    pressed: Signal<Option<&'static str>>,
    on_decide: Callback<Decision>,
) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    let is_request = face == REQUEST_FACE;

    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            <Show when=move || is_request fallback=move || view! { <ResultLine request=request /> }>
                <RequestBody pressed=pressed on_decide=on_decide />
            </Show>
        </div>
    }
}

/// The request resizes into one line that says what was sent, or that
/// nothing was.
#[component]
pub fn ApprovalCard(
    #[prop(into)] request: Signal<RequestView>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_decide: Callback<Decision>,
) -> impl IntoView {
    let request = Memo::new(move |_| request.get());
    let face = Signal::derive(move || {
        let is_asking = request.get() == RequestView::Asking;
        view_key_of(is_asking)
    });
    let faces = use_swap(face, |face: &&'static str| *face);
    let request = Signal::from(request);

    view! {
        <section
            data-request="true"
            tabindex="-1"
            aria-label="Request to send the reminders"
            class=SECTION
        >
            <AnimatedSize>
                <For each=move || faces.rows() key=|row| row.key let:row>
                    <FaceRow
                        face=row.item
                        presence=row.presence
                        request=request
                        pressed=pressed
                        on_decide=on_decide
                    />
                </For>
            </AnimatedSize>
        </section>
    }
}
