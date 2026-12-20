use dioxus::prelude::*;
use ndekoui_dioxus::icons::CircleXIcon;
use ndekoui_dioxus::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::use_id;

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
    approval: ApprovalRequest,
    #[props(!optional)] pressed: Option<&'static str>,
    on_decide: EventHandler<ApprovalDecision>,
) -> Element {
    let title_id = use_id();
    let keys_id = use_id();
    // Focus events do not bubble: this is true only while the card itself
    // holds the focus, as `event.target === event.currentTarget` in React.
    let mut is_card_focused = use_signal(|| false);
    let is_allow_pressed = pressed == Some("allow");
    let allow_class = pressed_solid_of(is_allow_pressed);
    let risk = approval.risk;
    let detail = approval.detail.clone().unwrap_or_default();
    let command = approval.command.clone().unwrap_or_default();
    let decide_from_keys = move |event: KeyboardEvent| {
        let key = event.key();
        if key == Key::Escape {
            event.prevent_default();
            on_decide.call(ApprovalDecision::Denied);
            return;
        }
        let is_on_card = is_card_focused();
        let is_enter = key == Key::Enter;
        if is_enter && is_on_card {
            event.prevent_default();
            on_decide.call(ApprovalDecision::Approved);
        }
    };

    rsx! {
        div {
            role: "group",
            tabindex: "0",
            "data-approval": "true",
            "aria-labelledby": title_id.clone(),
            "aria-describedby": keys_id.clone(),
            onkeydown: decide_from_keys,
            onfocus: move |_| is_card_focused.set(true),
            onblur: move |_| is_card_focused.set(false),
            class: BODY,
            div { class: "flex items-start gap-2",
                h3 {
                    id: title_id,
                    class: "min-w-0 flex-1 text-[13px] font-medium",
                    "{approval.title}"
                }
                Badge { variant: risk_variant_of(risk), "{risk_word_of(risk)}" }
            }
            p { class: "text-muted-foreground text-xs leading-5", "{detail}" }
            pre { class: "bg-foreground/[0.04] overflow-x-auto rounded-lg p-2.5 font-mono text-xs leading-relaxed whitespace-pre-wrap",
                "{command}"
            }
            div { class: "flex flex-wrap items-center gap-2",
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    onclick: move |_| on_decide.call(ApprovalDecision::Approved),
                    class: allow_class,
                    "Allow"
                    Kbd { class: "ms-0.5", "Enter" }
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| on_decide.call(ApprovalDecision::Denied),
                    "Deny"
                    Kbd { class: "ms-0.5", "Esc" }
                }
                Badge { variant: BadgeVariant::Secondary, class: "ms-auto", "Illustrative" }
                span { id: keys_id, class: "sr-only", "Enter allows, Escape denies" }
            }
        }
    }
}

#[component]
fn ResultGlyph(view: ApprovalView) -> Element {
    if view == ApprovalView::Posting {
        return rsx! {
            Spinner { aria_hidden: "true" }
        };
    }
    if view == ApprovalView::Denied {
        return rsx! {
            CircleXIcon { class: "text-muted-foreground size-4 shrink-0" }
        };
    }
    rsx! {
        DrawnCheck { tone: DrawnCheckTone::Success, entrance: DrawnCheckEntrance::Draw }
    }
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
fn ResultLine(view: ApprovalView) -> Element {
    let key = view_name_of(view);
    let line = result_line_of(view);

    rsx! {
        div { class: "flex min-h-11 items-start gap-2.5 p-3 text-[13px] leading-5",
            Swap { swap_key: key, class: "mt-px",
                ResultGlyph { view }
            }
            // Keyed by the view in React: the line comes back and fades in.
            for shown_key in [key] {
                p {
                    key: "{shown_key}",
                    class: "min-w-0 transition-opacity duration-300 starting:opacity-0",
                    "{line}"
                }
            }
        }
    }
}

/// One face of the request, fading in or out as the other takes its place.
#[component]
fn FaceRow(content: Element, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, fade_presence());

    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content}
        }
    }
}

fn face_content_of(
    face: &'static str,
    approval: ApprovalRequest,
    view: ApprovalView,
    pressed: Option<&'static str>,
    on_decide: EventHandler<ApprovalDecision>,
) -> Element {
    if face == REQUEST_FACE {
        return rsx! {
            RequestBody { approval, pressed, on_decide }
        };
    }
    rsx! {
        ResultLine { view }
    }
}

/// The request resizes into one line that keeps a trace of what the person
/// decided.
#[component]
pub fn ApprovalBlock(
    run: RunSnapshot,
    #[props(!optional)] pressed: Option<&'static str>,
    on_decide: EventHandler<ApprovalDecision>,
) -> Element {
    let view = approval_view_of(&run);
    let approval = shown_approval_of(&run);
    let is_asking = view == ApprovalView::Asking;
    let face = view_key_of(is_asking);
    let faces = use_swap(&face, |face: &&'static str| *face);
    let rows = faces.rows();
    if view == ApprovalView::None {
        return rsx! {};
    }

    rsx! {
        section {
            "data-request": "true",
            tabindex: "-1",
            "aria-label": "Request waiting for an answer",
            class: SECTION,
            AnimatedSize {
                for row in rows {
                    FaceRow {
                        key: "{row.key}",
                        content: face_content_of(row.item, approval.clone(), view, pressed, on_decide),
                        presence: row.presence,
                    }
                }
            }
        }
    }
}
