use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{BoxIcon, FingerprintIcon, LoaderCircleIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{control, toast};

use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};
use crate::components::ui::auth_card::{
    AuthCard, AuthDivider, AuthHead, AuthMark, ErrorPresence, SubmitButton,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

const WORK_MS: u64 = 1100;

fn provider_look() -> Look {
    Look::new().relative().w_full()
}

fn last_used_look() -> Look {
    Look::new()
        .bg(mix(theme().primary, theme().card, 0.12))
        .text_color(theme().primary_ink)
        .absolute()
        .top_neg_2p5()
        .right_2()
        .rounded(theme().radius_sm)
        .px_1p5()
        .py_0p5()
        .text_size(px(11.0))
        .line_height(relative(1.0))
        .font_weight(FontWeight::MEDIUM)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Way {
    Google,
    GitHub,
    Passkey,
    Email,
}

#[derive(Clone)]
struct Provider {
    way: Way,
    brand: BrandSlug,
    label: &'static str,
    is_last_used: bool,
}

const PROVIDERS: [Provider; 2] = [
    Provider {
        way: Way::Google,
        brand: BrandSlug::Google,
        label: "Google",
        is_last_used: true,
    },
    Provider {
        way: Way::GitHub,
        brand: BrandSlug::GitHub,
        label: "GitHub",
        is_last_used: false,
    },
];

fn notice_of(way: Way) -> &'static str {
    match way {
        Way::Google => "Google would open here",
        Way::GitHub => "GitHub would open here",
        Way::Passkey => "Your device would ask for your passkey here",
        Way::Email => "The password step would open here",
    }
}

fn problem_of(email: &str) -> Option<String> {
    let trimmed = email.trim();
    if trimmed.is_empty() {
        return Some("Enter your email".to_string());
    }
    let has_at = trimmed.contains('@');
    let has_dot = trimmed.contains('.');
    let is_complete = has_at && has_dot;
    if !is_complete {
        return Some("Enter an email like name@company.com".to_string());
    }
    None
}

pub struct AuthKit01 {
    key: Key,
}

component!(AuthKit01);
ndekoui_gpui::default_new!(AuthKit01);

#[allow(dead_code)]
impl AuthKit01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let email = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let busy = use_signal(window, cx, || None::<Way>);
        let current = busy();
        let is_busy = current.is_some();
        let has_error = error.read().is_some();
        let is_sending = current == Some(Way::Email);
        let is_asking_passkey = current == Some(Way::Passkey);

        use_cleanup_effect(window, cx, {
            let busy = busy.clone();
            move || {
                let Some(way) = busy() else {
                    return;
                };
                let finish = {
                    let busy = busy.clone();
                    move || {
                        busy.set(None);
                        toast::message(notice_of(way), ToastOptions::new());
                    }
                };
                let timer = start_timeout(finish, WORK_MS);
                on_cleanup(move || timer.clear());
            }
        });

        let change_email = {
            let email = email.clone();
            let error = error.clone();
            move |value: String| {
                email.set(value);
                error.set(None);
            }
        };
        let submit = {
            let busy = busy.clone();
            let email = email.clone();
            let error = error.clone();
            move |_: FormEvent| {
                prevent_default();
                if busy.peek().is_some() {
                    return;
                }
                let problem = problem_of(&email.peek());
                let is_ready = problem.is_none();
                error.set(problem);
                if is_ready {
                    busy.set(Some(Way::Email));
                }
            }
        };

        AuthCard::new()
            .footer(
                Roots::new()
                    .child("New to Halden? ")
                    .child(
                        Button::new()
                            .look(Look::new().h_auto().px_0())
                            .variant(ButtonVariant::Link)
                            .on_click(move |_| {
                                toast::message(
                                    "The sign up screen would open here",
                                    ToastOptions::new(),
                                );
                            })
                            .child("Create an account"),
                    )
                    .into_any_element(),
            )
            .child(
                AuthHead::new()
                    .mark(AuthMark::new().child(BoxIcon::new()).into_any_element())
                    .title("Sign in to Halden")
                    .child("Welcome back. Choose how you want to continue."),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(2).gap_2())
                    .children(PROVIDERS.iter().map(|provider| {
                        Button::new()
                            .key(provider.label)
                            .look(provider_look())
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Lg)
                            .disabled(is_busy)
                            .on_click({
                                let busy = busy.clone();
                                let provider = provider.clone();
                                move |_| busy.set(Some(provider.way))
                            })
                            .map(|parent| {
                                if current == Some(provider.way) {
                                    return parent.child(
                                        LoaderCircleIcon::new()
                                            .look(Look::new().animate(Animation::Spin)),
                                    );
                                }
                                parent.child(BrandLogo::new().brand(provider.brand))
                            })
                            .child(provider.label)
                            .when(provider.is_last_used, |parent| {
                                parent.child(div().look(last_used_look()).child("Last used"))
                            })
                    })),
            )
            .child(AuthDivider::new().label("or with your email"))
            .child(control::form(
                submit,
                div()
                    .look(Look::new().flex().flex_col().gap_4())
                    .child(
                        Field::new()
                            .look(Look::new().gap_0())
                            .invalid(has_error)
                            .child(FieldLabel::new().look(Look::new().mb_1p5()).child("Email"))
                            .child(
                                Input::new()
                                    .r#type("email")
                                    .placeholder("name@company.com")
                                    .value(email())
                                    .on_value_change(change_email),
                            )
                            .child(ErrorPresence::new().error(error())),
                    )
                    .child(
                        SubmitButton::new()
                            .label("Continue")
                            .working_label("Checking")
                            .is_working(is_sending)
                            .disabled(is_busy),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Lg)
                            .disabled(is_busy)
                            .on_click(move |_| busy.set(Some(Way::Passkey)))
                            .map(|parent| {
                                if is_asking_passkey {
                                    return parent.child(
                                        LoaderCircleIcon::new()
                                            .look(Look::new().animate(Animation::Spin)),
                                    );
                                }
                                parent.child(FingerprintIcon::new())
                            })
                            .child("Use a passkey"),
                    ),
            ))
    }
}
