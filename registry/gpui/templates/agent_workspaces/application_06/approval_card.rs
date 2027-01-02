use gpui::{Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::CircleXIcon;
use ndekoui_gpui::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::prelude::*;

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
    DECLINED_LINE, REMINDER_PREVIEW, REQUEST_RECIPIENTS, SENT_LINE, StepId, UNPAID_TOTAL,
};
use super::session::{Decision, StepStatus, Turn, TurnStage};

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
        .relative()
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

fn request_key_of(request: RequestView) -> &'static str {
    match request {
        RequestView::None => "none",
        RequestView::Asking => "asking",
        RequestView::Sending => "sending",
        RequestView::Sent => "sent",
        RequestView::Denied => "denied",
    }
}

struct RequestBody {
    key: Key,
    pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
}

component!(RequestBody);

impl RequestBody {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(Decision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for RequestBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            pressed, on_decide, ..
        } = self;

        let others = UNPAID_TOTAL.count - REQUEST_RECIPIENTS.len();
        let first = REQUEST_RECIPIENTS[0].name;
        let second = REQUEST_RECIPIENTS[1].name;
        let is_card_focused = use_signal(window, cx, || false);
        let is_allow_pressed = pressed == Some("allow");
        let allow_look = pressed_solid_of(is_allow_pressed);
        let decide_from_keys = {
            let is_card_focused = is_card_focused.clone();
            let on_decide = on_decide.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if key == WebKey::Escape {
                    prevent_default();
                    on_decide.call(Decision::Denied);
                    return;
                }
                let is_on_card = is_card_focused();
                let is_enter = key == WebKey::Enter;
                if is_enter && is_on_card {
                    prevent_default();
                    on_decide.call(Decision::Approved);
                }
            }
        };

        html::tag()
            .look(body_look())
            .role(Role::Group)
            .tabindex(0)
            .on_key_down(decide_from_keys)
            .on_focus({
                let is_card_focused = is_card_focused.clone();
                move |_| is_card_focused.set(true)
            })
            .on_blur(move |_| is_card_focused.set(false))
            .child(Wash::new().color(theme().warning))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(
                        BrandTile::new()
                            .brand(BrandSlug::WhatsApp)
                            .size(BrandTileSize::Lg)
                            .title("WhatsApp"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(format!(
                                        "Send {} reminders on WhatsApp",
                                        UNPAID_TOTAL.count
                                    )),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("One message to each customer"),
                            ),
                    )
                    .child(
                        Badge::new()
                            .look(
                                Look::new()
                                    .hidden()
                                    .at_container(px(448.0), |look| look.flex()),
                            )
                            .variant(BadgeVariant::Warning)
                            .child("Waiting on you"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .flex()
                            .flex_col()
                            .gap_2()
                            .rounded(theme().radius_lg)
                            .p_2p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_1p5())
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().children_look(|look| {
                                        look.not_first(|look| look.ml_neg_1p5())
                                    }))
                                    .children(REQUEST_RECIPIENTS.iter().map(|person| {
                                        Avatar::new()
                                            .key(person.name)
                                            .look(Look::new().ring(px(2.0), theme().card).size_5())
                                            .seed(person.name)
                                    })),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .min_w_0()
                                            .truncate(),
                                    )
                                    .child(format!("{first}, {second} and {others} more")),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().line_height(relative(1.625)))
                            .child(REMINDER_PREVIEW),
                    ),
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
                                move |_| on_decide.call(Decision::Approved)
                            })
                            .child("Allow")
                            .child(Kbd::new().look(Look::new().ml_0p5()).child("Enter")),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| on_decide.call(Decision::Denied))
                            .child("Deny")
                            .child(Kbd::new().look(Look::new().ml_0p5()).child("Esc")),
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
    request: RequestView,
}

component!(ResultGlyph);

impl ResultGlyph {
    #[track_caller]
    pub fn new(request: RequestView) -> Self {
        Self {
            key: Key::here(),
            request,
        }
    }
}

impl RenderOnce for ResultGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { request, .. } = self;

        if request == RequestView::Sending {
            return Spinner::new().data("aria-hidden", true).into_any_element();
        }
        if request == RequestView::Denied {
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

fn result_line_of(request: RequestView) -> String {
    if request == RequestView::Sending {
        return format!("Sending {} reminders", UNPAID_TOTAL.count);
    }
    if request == RequestView::Denied {
        return DECLINED_LINE.to_string();
    }
    SENT_LINE.to_string()
}

struct ResultLine {
    key: Key,
    request: RequestView,
}

component!(ResultLine);

impl ResultLine {
    #[track_caller]
    pub fn new(request: RequestView) -> Self {
        Self {
            key: Key::here(),
            request,
        }
    }
}

impl RenderOnce for ResultLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { request, .. } = self;

        let key = request_key_of(request);
        let line = result_line_of(request);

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
                    .content(move || ResultGlyph::new(request)),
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
                    .child(line.clone())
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
    request: RequestView,
    pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
) -> AnyElement {
    if face == REQUEST_FACE {
        return RequestBody::new()
            .pressed(pressed)
            .on_decide(move |event| on_decide.call(event))
            .into_any_element();
    }
    ResultLine::new(request).into_any_element()
}

pub struct ApprovalCard {
    key: Key,
    request: RequestView,
    pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
}

component!(ApprovalCard);

#[allow(dead_code)]
impl ApprovalCard {
    #[track_caller]
    pub fn new(request: RequestView) -> Self {
        Self {
            key: Key::here(),
            request,
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(Decision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for ApprovalCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            request,
            pressed,
            on_decide,
            ..
        } = self;

        let is_asking = request == RequestView::Asking;
        let face = view_key_of(is_asking);
        let faces = use_swap(window, cx, &face, |face: &&'static str| *face);
        let rows = faces.rows();

        html::tag()
            .look(section_look())
            .role(Role::Region)
            .data("request", true)
            .tabindex(-1)
            .aria_label("Request to send the reminders")
            .child(AnimatedSize::new().children(rows.into_iter().map(|row| {
                FaceRow::new(row.presence)
                    .key(row.key)
                    .content(face_content_of(
                        row.item,
                        request,
                        pressed,
                        on_decide.clone(),
                    ))
            })))
    }
}
