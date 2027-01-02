use gpui::{Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{CircleXIcon, ReceiptIcon};
use ndekoui_gpui::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::prelude::*;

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

struct RequestBody {
    key: Key,
    pressed: Option<&'static str>,
    is_compact: bool,
    on_decide: EventHandler<Decision>,
}

component!(RequestBody);

impl RequestBody {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            pressed: None,
            is_compact: false,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn is_compact(mut self, is_compact: bool) -> Self {
        self.is_compact = is_compact;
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
            pressed,
            is_compact,
            on_decide,
            ..
        } = self;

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
            .when(is_compact, |parent| {
                parent.child(div().look(Look::new().sr_only()).child("Issue this refund"))
            })
            .when(!is_compact, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().items_center().gap_2p5())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .keycap_3d()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .size_7()
                                        .flex_shrink_0()
                                        .items_center()
                                        .justify_center()
                                        .rounded(theme().radius_md),
                                )
                                .data("aria-hidden", true)
                                .child(ReceiptIcon::new().look(Look::new().size_3p5())),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .min_w_0()
                                        .flex_1()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Issue this refund"),
                        )
                        .child(
                            Badge::new()
                                .variant(BadgeVariant::Warning)
                                .child("Waiting on you"),
                        ),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .gap_x_2()
                            .gap_y_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child(REFUND.amount),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("to")
                            .child(BrandTile::new().brand(REFUND.card_brand))
                            .child(REFUND.card),
                    ),
            )
            .when(is_compact, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .truncate()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(REFUND.reason),
                )
            })
            .when(!is_compact, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.04))
                                .flex()
                                .flex_col()
                                .gap_1p5()
                                .rounded(theme().radius_lg)
                                .p_2p5()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().gap_2())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .w(rems(3.5))
                                                .flex_shrink_0(),
                                        )
                                        .child("Reason"),
                                )
                                .child(div().look(Look::new().min_w_0()).child(REFUND.reason)),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().gap_2())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .w(rems(3.5))
                                                .flex_shrink_0(),
                                        )
                                        .child("Order"),
                                )
                                .child(
                                    div()
                                        .look(Look::new().min_w_0().font_family(MONO))
                                        .child(REFUND.order),
                                ),
                        ),
                )
            })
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
    status: RefundStatus,
}

component!(ResultGlyph);

impl ResultGlyph {
    #[track_caller]
    pub fn new(status: RefundStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for ResultGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        if status == RefundStatus::Issuing {
            return Spinner::new().data("aria-hidden", true).into_any_element();
        }
        if status == RefundStatus::Denied {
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

fn result_line_of(status: RefundStatus) -> String {
    if status == RefundStatus::Issuing {
        return format!("Issuing {}", REFUND.amount);
    }
    if status == RefundStatus::Denied {
        return "No refund issued. The reply only says one was asked for".to_string();
    }
    format!("Refunded {} to {}", REFUND.amount, REFUND.card)
}

struct ResultLine {
    key: Key,
    status: RefundStatus,
}

component!(ResultLine);

impl ResultLine {
    #[track_caller]
    pub fn new(status: RefundStatus) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for ResultLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        let key = status_key_of(status);
        let line = result_line_of(status);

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
                    .content(move || ResultGlyph::new(status)),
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
    status: RefundStatus,
    pressed: Option<&'static str>,
    is_compact: bool,
    on_decide: EventHandler<Decision>,
) -> AnyElement {
    if face == REQUEST_FACE {
        return RequestBody::new()
            .pressed(pressed)
            .is_compact(is_compact)
            .on_decide(move |event| on_decide.call(event))
            .into_any_element();
    }
    ResultLine::new(status).into_any_element()
}

pub struct RefundRequest {
    key: Key,
    status: RefundStatus,
    pressed: Option<&'static str>,
    is_compact: bool,
    on_decide: EventHandler<Decision>,
    look: Look,
}

component!(RefundRequest);

#[allow(dead_code)]
impl RefundRequest {
    #[track_caller]
    pub fn new(status: RefundStatus) -> Self {
        Self {
            key: Key::here(),
            status,
            pressed: None,
            is_compact: false,
            on_decide: Callback::new(|_| {}),
            look: Look::new(),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn is_compact(mut self, is_compact: bool) -> Self {
        self.is_compact = is_compact;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(Decision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for RefundRequest {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            status,
            pressed,
            is_compact,
            on_decide,
            look,
            ..
        } = self;

        let is_asking = status == RefundStatus::Asking;
        let face = view_key_of(is_asking);
        let faces = use_swap(window, cx, &face, |face: &&'static str| *face);
        let rows = faces.rows();
        let own_section_look = cn([section_look(), look]);

        html::tag()
            .look(own_section_look)
            .role(Role::Region)
            .data("request", true)
            .tabindex(-1)
            .aria_label("Refund request")
            .child(AnimatedSize::new().children(rows.into_iter().map(|row| {
                FaceRow::new(row.presence)
                    .key(row.key)
                    .content(face_content_of(
                        row.item,
                        status,
                        pressed,
                        is_compact,
                        on_decide.clone(),
                    ))
            })))
    }
}
