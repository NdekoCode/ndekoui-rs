use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{BellIcon, CheckIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::session::{Subscription, is_email};

const fn morph_state_of(subscription: Subscription) -> MorphState {
    match subscription {
        Subscription::Idle | Subscription::Invalid => MorphState::Idle,
        Subscription::Busy => MorphState::Busy,
        Subscription::Done => MorphState::Done,
    }
}

fn morph_labels() -> MorphLabels {
    MorphLabels::new("Subscribe", "Subscribing", "Subscribed")
}

pub struct Subscribe {
    key: Key,
    email: String,
    subscription: Subscription,
    is_pressed: bool,
    on_email_change: EventHandler<String>,
    on_subscribe: EventHandler<()>,
    on_unsubscribe: EventHandler<()>,
}

component!(Subscribe);

#[allow(dead_code)]
impl Subscribe {
    #[track_caller]
    pub fn new(subscription: Subscription) -> Self {
        Self {
            key: Key::here(),
            email: String::new(),
            subscription,
            is_pressed: false,
            on_email_change: Callback::new(|_| {}),
            on_subscribe: Callback::new(|_| {}),
            on_unsubscribe: Callback::new(|_| {}),
        }
    }

    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = email.into();
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_email_change(mut self, on_email_change: impl Fn(String) + 'static) -> Self {
        self.on_email_change = Callback::new(on_email_change);
        self
    }

    pub fn on_subscribe(mut self, on_subscribe: impl Fn(()) + 'static) -> Self {
        self.on_subscribe = Callback::new(on_subscribe);
        self
    }

    pub fn on_unsubscribe(mut self, on_unsubscribe: impl Fn(()) + 'static) -> Self {
        self.on_unsubscribe = Callback::new(on_unsubscribe);
        self
    }
}

impl RenderOnce for Subscribe {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            email,
            subscription,
            is_pressed,
            on_email_change,
            on_subscribe,
            on_unsubscribe,
            ..
        } = self;

        let field_id = use_id(window, cx);
        let error_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_invalid = subscription == Subscription::Invalid;
        let is_done = subscription == Subscription::Done;
        let is_busy = subscription == Subscription::Busy;
        let is_locked = is_busy || is_done;
        let button_look = pressed_solid_of(is_pressed);
        let label_for = field_id.clone();
        let nudged_id = field_id.clone();
        let is_refused = !is_email(&email);
        let submit = move |_: FormEvent| {
            prevent_default();
            let is_still = should_reduce_motion();
            let should_nudge = is_refused && !is_still;
            if should_nudge {
                nudge_script(&nudged_id);
            }
            on_subscribe.call(());
        };

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .dark(|look| look.bg(theme().foreground.opacity(0.05))),
            )
            .role(Role::Region)
            .aria_label("Subscribe to updates")
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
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
                            .child(BellIcon::new().look(Look::new().size_3p5())),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Subscribe to updates"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        "One email when an incident opens and one when it is resolved",
                                    ),
                            ),
                    ),
            )
            .child(
                control::form(
                    submit,
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .at_container(
                                    px(384.0),
                                    |look| look.flex_row().items_start(),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                .child(
                                    html::label()
                                        .look(Look::new().sr_only())
                                        .r#for(label_for)
                                        .child("Email for updates"),
                                )
                                .child(
                                    Input::new()
                                        .id(field_id.clone())
                                        .r#type("email")
                                        .placeholder("you@company.com")
                                        .value(email.clone())
                                        .disabled(is_locked)
                                        .aria_invalid(is_invalid)
                                        .on_value_change(move |event| on_email_change.call(event)),
                                )
                                .carried(page::shaken(format!("{}-box", field_id))),
                        )
                        .child(
                            MorphButton::new()
                                .look(button_look)
                                .r#type("submit")
                                .state(morph_state_of(subscription))
                                .labels(morph_labels()),
                        ),
                ),
            )
            .child(
                div()
                    .child(
                        Fold::new()
                            .open(is_invalid)
                            .child(
                                html::tag()
                                    .look(
                                        Look::new()
                                            .text_color(theme().destructive_ink)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .id(error_id)
                                    .child("Enter an address like name@company.com"),
                            ),
                    )
                    .child(
                        Fold::new()
                            .open(is_done)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_3()
                                            .gap_y_1(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_w_0()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(
                                                CheckIcon::new()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().success_foreground)
                                                            .size_3p5()
                                                            .flex_shrink_0(),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().truncate())
                                                    .child(format!("Updates go to {email}")),
                                            ),
                                    )
                                    .child(
                                        Button::new()
                                            .look(
                                                Look::new().text_color(theme().muted_foreground).my_neg_1(),
                                            )
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .on_click(move |_| on_unsubscribe.call(()))
                                            .child("Unsubscribe"),
                                    ),
                            ),
                    ),
            )
    }
}

pub(super) fn nudge_script(field_id: &str) {
    page::shake(&format!("{field_id}-box"));
}
