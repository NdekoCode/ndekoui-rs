use gpui::{Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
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
    DECLINED_LINE, FORWARDER_NAME, FORWARDER_ROLE, REQUEST_ACCESS, REQUEST_FILE, REQUEST_REASON,
};
use super::session::{Decision, RequestView};

fn card_look() -> Look {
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

fn decide_from_keys(event: &KeyDownEvent, on_decide: EventHandler<Decision>) {
    let key = html::key_of(&event);
    if key == WebKey::Escape {
        prevent_default();
        on_decide.call(Decision::Denied);
        return;
    }
    if key == WebKey::Enter {
        prevent_default();
        on_decide.call(Decision::Approved);
    }
}

fn keep_enter_on_button(event: &KeyDownEvent) {
    if html::key_of(&event) == WebKey::Enter {
        stop_propagation();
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

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(Decision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for RequestBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            pressed, on_decide, ..
        } = self;

        let is_allow_pressed = pressed == Some("allow");
        html::tag()
            .look(body_look())
            .role(Role::Group)
            .tabindex(0)
            .on_key_down({
                let on_decide = on_decide.clone();
                move |event: KeyDownEvent| decide_from_keys(&event, on_decide.clone())
            })
            .child(Wash::new().color(theme().warning))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(
                        BrandTile::new()
                            .brand(BrandSlug::GoogleDrive)
                            .size(BrandTileSize::Lg)
                            .title("Google Drive"),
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
                                    .child("Read a file shared with you"),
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
                                    .child(REQUEST_FILE),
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
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .w(rems(3.5))
                                            .flex_shrink_0(),
                                    )
                                    .child("Owner"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().items_center().gap_1p5())
                                    .child(
                                        Avatar::new()
                                            .look(Look::new().size_5())
                                            .seed(FORWARDER_NAME),
                                    )
                                    .child(
                                        html::sentence()
                                            .look(Look::new().min_w_0().truncate())
                                            .child(FORWARDER_NAME)
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground),
                                                    )
                                                    .child(format!(", {FORWARDER_ROLE}")),
                                            ),
                                    ),
                            ),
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
                                    .child("Access"),
                            )
                            .child(div().look(Look::new().min_w_0()).child(REQUEST_ACCESS)),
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
                                    .child("Why"),
                            )
                            .child(div().look(Look::new().min_w_0()).child(REQUEST_REASON)),
                    ),
            )
            .child(
                html::tag()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .on_key_down(move |event: KeyDownEvent| keep_enter_on_button(&event))
                    .child(
                        Button::new()
                            .look(pressed_solid_of(is_allow_pressed))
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

fn glyph_of(view: RequestView) -> AnyElement {
    if view == RequestView::Reading {
        return Spinner::new().data("aria-hidden", true).into_any_element();
    }
    if view == RequestView::Read {
        return DrawnCheck::new()
            .tone(DrawnCheckTone::Success)
            .entrance(DrawnCheckEntrance::Draw)
            .into_any_element();
    }
    CircleXIcon::new()
        .look(
            Look::new()
                .text_color(theme().muted_foreground)
                .size_4()
                .flex_shrink_0(),
        )
        .into_any_element()
}

fn result_line_of(view: RequestView) -> &'static str {
    if view == RequestView::Reading {
        return "Reading the rate sheet";
    }
    if view == RequestView::Read {
        return "Allowed. The rate sheet was read, with two quotes in it";
    }
    if view == RequestView::Denied {
        return DECLINED_LINE;
    }
    "Not answered. The run was stopped before the sheet was read"
}

struct ResultLine {
    key: Key,
    view: RequestView,
}

component!(ResultLine);

impl ResultLine {
    #[track_caller]
    pub fn new(view: RequestView) -> Self {
        Self {
            key: Key::here(),
            view,
        }
    }
}

impl RenderOnce for ResultLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { view, .. } = self;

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
                    .swap_key(view.key())
                    .content({
                        let view = view.clone();
                        move || glyph_of(view)
                    }),
            )
            .children([view].into_iter().map(|shown| {
                div()
                    .id(shown.key())
                    .look(
                        Look::new()
                            .min_w_0()
                            .transition(Moves::OPACITY, 300, Curve::Default)
                            .starting(|look| look.opacity(0.0)),
                    )
                    .child(result_line_of(shown))
            }))
    }
}

fn view_key_of(is_asking: &bool) -> &'static str {
    if *is_asking {
        return "request";
    }
    "result"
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

pub struct ApprovalCard {
    key: Key,
    view: RequestView,
    pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
}

component!(ApprovalCard);

#[allow(dead_code)]
impl ApprovalCard {
    #[track_caller]
    pub fn new(view: RequestView) -> Self {
        Self {
            key: Key::here(),
            view,
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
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
            view,
            pressed,
            on_decide,
            ..
        } = self;

        let is_asking = view == RequestView::Asking;
        let faces = use_swap(window, cx, &is_asking, view_key_of);
        let rows = faces.rows();
        let content_of = move |is_request: bool| {
            if is_request {
                return RequestBody::new()
                    .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                    .on_decide({
                        let on_decide = on_decide.clone();
                        move |event| on_decide.call(event)
                    })
                    .into_any_element();
            }
            ResultLine::new(view).into_any_element()
        };
        html::tag()
            .look(card_look())
            .role(Role::Region)
            .data("request", true)
            .tabindex(-1)
            .aria_label("Request to read the rate sheet")
            .child(AnimatedSize::new().children(rows.into_iter().map(|row| {
                FaceRow::new(row.presence)
                    .key(row.key)
                    .content(content_of(row.item))
            })))
    }
}
