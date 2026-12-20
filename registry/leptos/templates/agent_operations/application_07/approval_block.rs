use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::CircleXIcon;
use ndekoui_leptos::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::use_id;

use crate::components::lib::agent_run::{
    ApprovalDecision, ApprovalRequest, ApprovalStatus, CallStatus, RiskLevel, RunSnapshot,
    pending_approvals_of,
};
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::fade_presence;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::spinner::Spinner;

use super::data::{DECLINED_LINE, POSTED_LINE};
use super::session::POSTING_CALL;

const SECTION: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.04] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-opacity duration-300 outline-none starting:opacity-0";

const BODY: &str = "focus-visible:ring-ring/25 flex flex-col gap-3 rounded-xl p-3 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const REQUEST_FACE: &str = "request";

const RESULT_FACE: &str = "result";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ApprovalView {
    None,
    Asking,
    Posting,
    Posted,
    Denied,
}

fn is_posted(run: &RunSnapshot) -> bool {
    let call = run
        .calls
        .iter()
        .find(|candidate| candidate.id == POSTING_CALL);
    call.is_some_and(|call| call.status == CallStatus::Done)
}

fn approval_view_of(run: &RunSnapshot) -> ApprovalView {
    let Some(approval) = run.approvals.first() else {
        return ApprovalView::None;
    };
    if approval.status == ApprovalStatus::Pending {
        return ApprovalView::Asking;
    }
    if approval.status == ApprovalStatus::Denied {
        return ApprovalView::Denied;
    }
    if is_posted(run) {
        return ApprovalView::Posted;
    }
    ApprovalView::Posting
}

/// The request that waits, else the one the run already answered.
fn shown_approval_of(run: &RunSnapshot) -> ApprovalRequest {
    let pending = pending_approvals_of(run);
    if let Some(first) = pending.first() {
        let waiting: &ApprovalRequest = first;
        return waiting.clone();
    }
    let answered = run.approvals.first().cloned();
    answered.unwrap_or_default()
}

fn view_name_of(view: ApprovalView) -> &'static str {
    match view {
        ApprovalView::None => "none",
        ApprovalView::Asking => "asking",
        ApprovalView::Posting => "posting",
        ApprovalView::Posted => "posted",
        ApprovalView::Denied => "denied",
    }
}

fn view_key_of(is_asking: bool) -> &'static str {
    if is_asking {
        return REQUEST_FACE;
    }
    RESULT_FACE
}

fn risk_word_of(risk: RiskLevel) -> &'static str {
    match risk {
        RiskLevel::Low => "Low risk",
        RiskLevel::Medium => "Medium risk",
        RiskLevel::High => "High risk",
    }
}

fn risk_variant_of(risk: RiskLevel) -> BadgeVariant {
    match risk {
        RiskLevel::Low => BadgeVariant::Success,
        RiskLevel::Medium => BadgeVariant::Warning,
        RiskLevel::High => BadgeVariant::Destructive,
    }
}

/// The request: what it does, its risk, the exact command, and Allow or
/// Deny. Enter on the card allows, Escape anywhere in it denies.
#[component]
fn RequestBody(
    #[prop(into)] approval: Signal<ApprovalRequest>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_decide: Callback<ApprovalDecision>,
) -> impl IntoView {
    let title_id = use_id();
    let keys_id = use_id();
    let risk = Memo::new(move |_| approval.with(|approval| approval.risk));
    let risk_variant = Signal::derive(move || risk_variant_of(risk.get()));
    let risk_word = move || risk_word_of(risk.get());
    let title = move || approval.with(|approval| approval.title.clone());
    let detail = move || approval.with(|approval| approval.detail.clone());
    let command = move || approval.with(|approval| approval.command.clone());
    let decide_from_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Escape" {
            event.prevent_default();
            on_decide.run(ApprovalDecision::Denied);
            return;
        }
        let is_on_card = event.target() == event.current_target();
        let is_enter = key == "Enter";
        if is_enter && is_on_card {
            event.prevent_default();
            on_decide.run(ApprovalDecision::Approved);
        }
    };
    let allow_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("allow");
        pressed_solid_of(is_pressed).to_string()
    });
    let allow = move |_: ev::MouseEvent| on_decide.run(ApprovalDecision::Approved);
    let deny = move |_: ev::MouseEvent| on_decide.run(ApprovalDecision::Denied);
    let labelled_by = title_id.clone();
    let described_by = keys_id.clone();

    view! {
        <div
            role="group"
            tabindex="0"
            data-approval="true"
            aria-labelledby=labelled_by
            aria-describedby=described_by
            on:keydown=decide_from_keys
            class=BODY
        >
            <div class="flex items-start gap-2">
                <h3 id=title_id class="min-w-0 flex-1 text-[13px] font-medium">
                    {title}
                </h3>
                <Badge variant=risk_variant>{risk_word}</Badge>
            </div>
            <p class="text-muted-foreground text-xs leading-5">{detail}</p>
            <pre class="bg-foreground/[0.04] overflow-x-auto rounded-lg p-2.5 font-mono text-xs leading-relaxed whitespace-pre-wrap">
                {command}
            </pre>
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

fn result_glyph_of(view: ApprovalView) -> AnyView {
    if view == ApprovalView::Posting {
        return view! { <Spinner attr:aria-hidden="true" /> }.into_any();
    }
    if view == ApprovalView::Denied {
        return view! { <CircleXIcon class="text-muted-foreground size-4 shrink-0" /> }.into_any();
    }
    view! { <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw /> }
        .into_any()
}

fn result_line_of(view: ApprovalView) -> &'static str {
    if view == ApprovalView::Posting {
        return "Posting the entries";
    }
    if view == ApprovalView::Denied {
        return DECLINED_LINE;
    }
    POSTED_LINE
}

#[component]
fn ResultLine(#[prop(into)] view: Signal<ApprovalView>) -> impl IntoView {
    let view = Memo::new(move |_| view.get());
    let swap_key = Signal::derive(move || view_name_of(view.get()).to_string());
    // Keyed by the view in React: the line comes back and fades in.
    let line = move || {
        let current = view.get();
        view! {
            <p class="min-w-0 transition-opacity duration-300 starting:opacity-0">
                {result_line_of(current)}
            </p>
        }
    };

    view! {
        <div class="flex min-h-11 items-start gap-2.5 p-3 text-[13px] leading-5">
            <Swap swap_key=swap_key class="mt-px">
                {result_glyph_of(view.get_untracked())}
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
    approval: Signal<ApprovalRequest>,
    view: Signal<ApprovalView>,
    pressed: Signal<Option<&'static str>>,
    on_decide: Callback<ApprovalDecision>,
) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    let is_request = face == REQUEST_FACE;

    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            <Show when=move || is_request fallback=move || view! { <ResultLine view=view /> }>
                <RequestBody approval=approval pressed=pressed on_decide=on_decide />
            </Show>
        </div>
    }
}

/// The request resizes into one line that keeps a trace of what the person
/// decided.
#[component]
pub fn ApprovalBlock(
    #[prop(into)] run: Signal<RunSnapshot>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_decide: Callback<ApprovalDecision>,
) -> impl IntoView {
    let view = Memo::new(move |_| run.with(approval_view_of));
    let approval = Memo::new(move |_| run.with(shown_approval_of));
    let is_shown = move || view.get() != ApprovalView::None;
    let face = Signal::derive(move || {
        let is_asking = view.get() == ApprovalView::Asking;
        view_key_of(is_asking)
    });
    let faces = use_swap(face, |face: &&'static str| *face);
    let view = Signal::from(view);
    let approval = Signal::from(approval);

    view! {
        <Show when=is_shown>
            <section
                data-request="true"
                tabindex="-1"
                aria-label="Request waiting for an answer"
                class=SECTION
            >
                <AnimatedSize>
                    <For each=move || faces.rows() key=|row| row.key let:row>
                        <FaceRow
                            face=row.item
                            presence=row.presence
                            approval=approval
                            view=view
                            pressed=pressed
                            on_decide=on_decide
                        />
                    </For>
                </AnimatedSize>
            </section>
        </Show>
    }
}
