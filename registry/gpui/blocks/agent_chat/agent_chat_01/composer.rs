use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::ArrowUpIcon;
use ndekoui_gpui::motion::{
    EASE_IN_OUT, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::ApprovalDecision;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::EMAIL;

fn shell_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .rounded(theme().radius_2xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn field_shell_look() -> Look {
    Look::new()
        .flex()
        .items_end()
        .gap_2()
        .p_2()
        .transition(Moves::SHADOW, 150, Curve::Default)
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn textarea_look() -> Look {
    Look::new()
        .min_h_12()
        .flex_1()
        .bg(transparent_black())
        .px_1p5()
        .py_1()
        .text_base()
        .line_height(relative(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .md(|look| look.text_size(px(13.0)))
}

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

fn is_send_key(event: &KeyDownEvent) -> bool {
    let is_enter = html::key_of(&event) == WebKey::Enter;
    let is_new_line = event.keystroke.modifiers.shift;
    let is_composing = html::is_composing(&event);
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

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

struct ApprovalCard {
    key: Key,
    title: String,
    is_allow_pressed: bool,
    on_decide: EventHandler<ApprovalDecision>,
}

component!(ApprovalCard);

impl ApprovalCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            is_allow_pressed: false,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn is_allow_pressed(mut self, is_allow_pressed: bool) -> Self {
        self.is_allow_pressed = is_allow_pressed;
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(ApprovalDecision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for ApprovalCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            is_allow_pressed,
            on_decide,
            ..
        } = self;

        let allow_look = pressed_solid_of(is_allow_pressed);
        let looks = cn([shell_look(), Look::new().flex().flex_col().gap_3().p_3()]);

        div()
            .look(looks)
            .role(Role::Region)
            .aria_label("Approval needed")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(
                        BrandTile::new()
                            .brand(BrandSlug::Gmail)
                            .size(BrandTileSize::Lg),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(title),
                    )
                    .child(
                        Badge::new()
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
                            .gap_1p5()
                            .rounded(theme().radius_lg)
                            .p_3()
                            .text_size(px(13.0)),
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
                                    .child("To"),
                            )
                            .child(div().look(Look::new().min_w_0().truncate()).child(EMAIL.to)),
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
                                    .child("Subject"),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().truncate())
                                    .child(EMAIL.subject),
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
                                    .child("Message"),
                            )
                            .child(div().look(Look::new().min_w_0()).child(EMAIL.body)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_end().gap_2())
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .on_click({
                                let on_decide = on_decide.clone();
                                move |_| on_decide.call(ApprovalDecision::Denied)
                            })
                            .child("Deny"),
                    )
                    .child(
                        Button::new()
                            .look(allow_look)
                            .r#type("button")
                            .on_click(move |_| on_decide.call(ApprovalDecision::Approved))
                            .child("Allow and send"),
                    ),
            )
    }
}

struct Field {
    key: Key,
    draft: String,
    can_send: bool,
    is_send_pressed: bool,
    on_draft_change: EventHandler<String>,
    on_send: EventHandler<()>,
}

component!(Field);

impl Field {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            draft: String::new(),
            can_send: false,
            is_send_pressed: false,
            on_draft_change: Callback::new(|_| {}),
            on_send: Callback::new(|_| {}),
        }
    }

    pub fn draft(mut self, draft: impl Into<String>) -> Self {
        self.draft = draft.into();
        self
    }

    pub fn can_send(mut self, can_send: bool) -> Self {
        self.can_send = can_send;
        self
    }

    pub fn is_send_pressed(mut self, is_send_pressed: bool) -> Self {
        self.is_send_pressed = is_send_pressed;
        self
    }

    pub fn on_draft_change(mut self, on_draft_change: impl Fn(String) + 'static) -> Self {
        self.on_draft_change = Callback::new(on_draft_change);
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(()) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }
}

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            draft,
            can_send,
            is_send_pressed,
            on_draft_change,
            on_send,
            ..
        } = self;

        let is_mounted = use_signal(window, cx, || false);
        let send_look = pressed_solid_of(is_send_pressed);
        let looks = cn([shell_look(), field_shell_look()]);
        let shown_value = is_mounted().then_some(draft);
        let handle_keys = {
            let can_send = can_send.clone();
            let on_send = on_send.clone();
            move |event: KeyDownEvent| {
                if !is_send_key(&event) {
                    return;
                }
                prevent_default();
                if can_send {
                    on_send.call(());
                }
            }
        };

        div()
            .look(looks)
            .child(
                html::textarea()
                    .look(textarea_look())
                    .when_some(shown_value, |parent, text| parent.value(text))
                    .rows(2)
                    .aria_label("Message to the assistant")
                    .placeholder("Ask about your accounts")
                    .on_input(move |event| on_draft_change.call(event.value()))
                    .on_key_down(handle_keys)
                    .on_mounted(move |_| is_mounted.set(true)),
            )
            .child(
                Button::new()
                    .look(send_look)
                    .r#type("button")
                    .size(ButtonSize::Icon)
                    .aria_label("Send the message")
                    .disabled(!can_send)
                    .on_click(move |_| on_send.call(()))
                    .child(ArrowUpIcon::new()),
            )
    }
}

struct FaceRow {
    key: Key,
    face: Face,
    presence: PresenceRow,
    motion: PresenceMotion,
    draft: String,
    can_send: bool,
    is_send_pressed: bool,
    is_allow_pressed: bool,
    on_draft_change: EventHandler<String>,
    on_send: EventHandler<()>,
    on_decide: EventHandler<ApprovalDecision>,
}

component!(FaceRow);

impl FaceRow {
    #[track_caller]
    pub fn new(face: Face, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            face,
            presence,
            motion,
            draft: String::new(),
            can_send: false,
            is_send_pressed: false,
            is_allow_pressed: false,
            on_draft_change: Callback::new(|_| {}),
            on_send: Callback::new(|_| {}),
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn draft(mut self, draft: impl Into<String>) -> Self {
        self.draft = draft.into();
        self
    }

    pub fn can_send(mut self, can_send: bool) -> Self {
        self.can_send = can_send;
        self
    }

    pub fn is_send_pressed(mut self, is_send_pressed: bool) -> Self {
        self.is_send_pressed = is_send_pressed;
        self
    }

    pub fn is_allow_pressed(mut self, is_allow_pressed: bool) -> Self {
        self.is_allow_pressed = is_allow_pressed;
        self
    }

    pub fn on_draft_change(mut self, on_draft_change: impl Fn(String) + 'static) -> Self {
        self.on_draft_change = Callback::new(on_draft_change);
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(()) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(ApprovalDecision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for FaceRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            face,
            presence,
            motion,
            draft,
            can_send,
            is_send_pressed,
            is_allow_pressed,
            on_draft_change,
            on_send,
            on_decide,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let content = match face {
            Face::Approval(title) => ApprovalCard::new()
                .title(title)
                .is_allow_pressed(is_allow_pressed)
                .on_decide(move |event| on_decide.call(event))
                .into_any_element(),
            Face::Field => Field::new()
                .draft(draft)
                .can_send(can_send)
                .is_send_pressed(is_send_pressed)
                .on_draft_change(move |event| on_draft_change.call(event))
                .on_send(move |event| on_send.call(event))
                .into_any_element(),
        };

        div().look(presence.look()).child(content).carried(presence)
    }
}

pub struct Composer {
    key: Key,
    approval: Option<String>,
    draft: String,
    can_send: bool,
    pressed: Option<&'static str>,
    on_draft_change: EventHandler<String>,
    on_send: EventHandler<()>,
    on_decide: EventHandler<ApprovalDecision>,
}

component!(Composer);
ndekoui_gpui::default_new!(Composer);

#[allow(dead_code)]
impl Composer {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            approval: None,
            draft: String::new(),
            can_send: false,
            pressed: None,
            on_draft_change: Callback::new(|_| {}),
            on_send: Callback::new(|_| {}),
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn approval(mut self, approval: impl Into<String>) -> Self {
        self.approval = Some(approval.into());
        self
    }

    pub fn draft(mut self, draft: impl Into<String>) -> Self {
        self.draft = draft.into();
        self
    }

    pub fn can_send(mut self, can_send: bool) -> Self {
        self.can_send = can_send;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_draft_change(mut self, on_draft_change: impl Fn(String) + 'static) -> Self {
        self.on_draft_change = Callback::new(on_draft_change);
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(()) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(ApprovalDecision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for Composer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            approval,
            draft,
            can_send,
            pressed,
            on_draft_change,
            on_send,
            on_decide,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let morph = morph_of(should_reduce_motion());
        let face = face_of(approval);
        let swap = use_swap(window, cx, &face, face_key_of);
        let rows = swap.rows();
        let is_send_pressed = pressed == Some("send");
        let is_allow_pressed = pressed == Some("allow");

        AnimatedSize::new().children(rows.into_iter().map(|row| {
            FaceRow::new(row.item, row.presence, morph)
                .key(row.key)
                .draft(draft.clone())
                .can_send(can_send)
                .is_send_pressed(is_send_pressed)
                .is_allow_pressed(is_allow_pressed)
                .on_draft_change({
                    let on_draft_change = on_draft_change.clone();
                    move |event| on_draft_change.call(event)
                })
                .on_send({
                    let on_send = on_send.clone();
                    move |event| on_send.call(event)
                })
                .on_decide({
                    let on_decide = on_decide.clone();
                    move |event| on_decide.call(event)
                })
        }))
    }
}
