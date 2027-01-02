use gpui::{Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::CircleXIcon;
use ndekoui_gpui::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::prelude::*;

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

fn section_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::OPACITY, 300, Curve::Default)
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
        .starting(|look| look.opacity(0.0))
}

fn body_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_3()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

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

struct RequestBody {
    key: Key,
    approval: ApprovalRequest,
    pressed: Option<&'static str>,
    on_decide: EventHandler<ApprovalDecision>,
}

component!(RequestBody);

impl RequestBody {
    #[track_caller]
    pub fn new(approval: ApprovalRequest) -> Self {
        Self {
            key: Key::here(),
            approval,
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(ApprovalDecision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for RequestBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            approval,
            pressed,
            on_decide,
            ..
        } = self;

        let is_card_focused = use_signal(window, cx, || false);
        let is_allow_pressed = pressed == Some("allow");
        let allow_look = pressed_solid_of(is_allow_pressed);
        let risk = approval.risk;
        let detail = approval.detail.clone().unwrap_or_default();
        let command = approval.command.clone().unwrap_or_default();
        let decide_from_keys = {
            let on_decide = on_decide.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if key == WebKey::Escape {
                    prevent_default();
                    on_decide.call(ApprovalDecision::Denied);
                    return;
                }
                let is_on_card = is_card_focused();
                let is_enter = key == WebKey::Enter;
                if is_enter && is_on_card {
                    prevent_default();
                    on_decide.call(ApprovalDecision::Approved);
                }
            }
        };

        html::tag()
            .look(body_look())
            .role(Role::Group)
            .tabindex(0)
            .data("approval", true)
            .on_key_down(decide_from_keys)
            .on_focus(move |_| is_card_focused.set(true))
            .on_blur(move |_| is_card_focused.set(false))
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(approval.title.clone()),
                    )
                    .child(
                        Badge::new()
                            .variant(risk_variant_of(risk))
                            .child(risk_word_of(risk)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.25)),
                    )
                    .child(detail),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().font_family(MONO),
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .overflow_x_scroll()
                            .rounded(theme().radius_lg)
                            .p_2p5()
                            .font_family(MONO)
                            .text_xs()
                            .line_height(relative(1.625))
                            .whitespace_normal(),
                    ]))
                    .child(command),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        Button::new()
                            .look(allow_look)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .on_click({
                                let on_decide = on_decide.clone();
                                move |_| on_decide.call(ApprovalDecision::Approved)
                            })
                            .child("Allow")
                            .child(Kbd::new().look(Look::new().ml_0p5()).child("Enter")),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| on_decide.call(ApprovalDecision::Denied))
                            .child("Deny")
                            .child(Kbd::new().look(Look::new().ml_0p5()).child("Esc")),
                    )
                    .child(
                        Badge::new()
                            .look(Look::new().ml_auto())
                            .variant(BadgeVariant::Secondary)
                            .child("Illustrative"),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child("Enter allows, Escape denies"),
                    ),
            )
    }
}

struct ResultGlyph {
    key: Key,
    view: ApprovalView,
}

component!(ResultGlyph);

impl ResultGlyph {
    #[track_caller]
    pub fn new(view: ApprovalView) -> Self {
        Self {
            key: Key::here(),
            view,
        }
    }
}

impl RenderOnce for ResultGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { view, .. } = self;

        if view == ApprovalView::Posting {
            return Spinner::new().data("aria-hidden", true).into_any_element();
        }
        if view == ApprovalView::Denied {
            return CircleXIcon::new()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .size_4()
                        .flex_shrink_0(),
                )
                .into_any_element();
        }
        DrawnCheck::new()
            .tone(DrawnCheckTone::Success)
            .entrance(DrawnCheckEntrance::Draw)
            .into_any_element()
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

struct ResultLine {
    key: Key,
    view: ApprovalView,
}

component!(ResultLine);

impl ResultLine {
    #[track_caller]
    pub fn new(view: ApprovalView) -> Self {
        Self {
            key: Key::here(),
            view,
        }
    }
}

impl RenderOnce for ResultLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { view, .. } = self;

        let key = view_name_of(view);
        let line = result_line_of(view);

        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_11()
                    .items_start()
                    .gap_2p5()
                    .p_3()
                    .text_size(px(13.0))
                    .line_height(rems(1.25)),
            )
            .child(
                Swap::new()
                    .look(Look::new().mt_px())
                    .swap_key(key)
                    .content(move || ResultGlyph::new(view)),
            )
            .children([key].into_iter().map(|shown_key| {
                div()
                    .id(shown_key)
                    .look(
                        Look::new()
                            .min_w_0()
                            .transition(Moves::OPACITY, 300, Curve::Default)
                            .starting(|look| look.opacity(0.0)),
                    )
                    .child(line)
            }))
    }
}

struct FaceRow {
    key: Key,
    content: AnyElement,
    presence: PresenceRow,
}

component!(FaceRow);

impl FaceRow {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            content: Empty.into_any_element(),
            presence,
        }
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }
}

impl RenderOnce for FaceRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            content, presence, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());

        div().look(presence.look()).child(content).carried(presence)
    }
}

fn face_content_of(
    face: &'static str,
    approval: ApprovalRequest,
    view: ApprovalView,
    pressed: Option<&'static str>,
    on_decide: EventHandler<ApprovalDecision>,
) -> AnyElement {
    if face == REQUEST_FACE {
        return RequestBody::new(approval)
            .pressed(pressed)
            .on_decide(move |event| on_decide.call(event))
            .into_any_element();
    }
    ResultLine::new(view).into_any_element()
}

pub struct ApprovalBlock {
    key: Key,
    run: RunSnapshot,
    pressed: Option<&'static str>,
    on_decide: EventHandler<ApprovalDecision>,
}

component!(ApprovalBlock);

#[allow(dead_code)]
impl ApprovalBlock {
    #[track_caller]
    pub fn new(run: RunSnapshot) -> Self {
        Self {
            key: Key::here(),
            run,
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(ApprovalDecision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for ApprovalBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            run,
            pressed,
            on_decide,
            ..
        } = self;

        let view = approval_view_of(&run);
        let approval = shown_approval_of(&run);
        let is_asking = view == ApprovalView::Asking;
        let face = view_key_of(is_asking);
        let faces = use_swap(window, cx, &face, |face: &&'static str| *face);
        let rows = faces.rows();
        if view == ApprovalView::None {
            return Empty.into_any_element();
        }

        html::tag()
            .look(section_look())
            .role(Role::Region)
            .data("request", true)
            .tabindex(-1)
            .aria_label("Request waiting for an answer")
            .child(AnimatedSize::new().children(rows.into_iter().map(|row| {
                FaceRow::new(row.presence)
                    .key(row.key)
                    .content(face_content_of(
                        row.item,
                        approval.clone(),
                        view,
                        pressed,
                        on_decide.clone(),
                    ))
            })))
            .into_any_element()
    }
}
