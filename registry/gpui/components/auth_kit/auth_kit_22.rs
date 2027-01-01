use gpui::ClickEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{EyeIcon, EyeOffIcon, FingerprintIcon, KeyIcon, ShieldCheckIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::auth_kit::parts::password_field::PasswordField;
use crate::components::auth_kit::parts::preview_note::PreviewNote;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::ui::auth_card::{AuthDivider, SubmitButton, clock_of, use_countdown};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};

const WORK_MS: u64 = 900;

const TRUST_SECONDS: u32 = 120;

const PREVIEW_PASSWORD: &str = "Harbour-lane-42";

const ACCESS_KEY: &str = "hld_key_7Qm2Xv9Rt4Wb8Nz3";

const HIDDEN_KEY: &str = "hld_key_················";

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .w_full()
        .min_w_0()
        .max_w(rems(36.0))
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .text_size(px(13.0))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Proof {
    Password,
    Passkey,
}

fn proof_problem_of(proof: Proof, password: &str) -> Option<String> {
    if proof == Proof::Passkey {
        return None;
    }
    if password == PREVIEW_PASSWORD {
        return None;
    }
    Some("That password is not right".to_string())
}

fn shown_key_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return ACCESS_KEY;
    }
    HIDDEN_KEY
}

fn action_label_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return "Hide";
    }
    "Reveal"
}

fn action_glyph_of(is_revealed: bool) -> AnyElement {
    if is_revealed {
        return EyeOffIcon::new().into_any_element();
    }
    EyeIcon::new().into_any_element()
}

pub struct AuthKit22 {
    key: Key,
}

component!(AuthKit22);
ndekoui_gpui::default_new!(AuthKit22);

#[allow(dead_code)]
impl AuthKit22 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit22 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let wants_key = use_signal(window, cx, || false);
        let proof = use_signal(window, cx, || None::<Proof>);
        let password = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let seconds = use_countdown(window, cx);

        let check = {
            let error = error.clone();
            let is_open = is_open.clone();
            let password = password.clone();
            let proof = proof.clone();
            let seconds = seconds.clone();
            let wants_key = wants_key.clone();
            move || {
                let Some(given) = *proof.peek() else {
                    return;
                };
                proof.set(None);
                let problem = proof_problem_of(given, &password.peek());
                let is_confirmed = problem.is_none();
                error.set(problem);
                if is_confirmed {
                    seconds.set(TRUST_SECONDS);
                    wants_key.set(true);
                    is_open.set(false);
                }
            }
        };
        use_after(
            window,
            cx,
            {
                let proof = proof.clone();
                move || proof.read().is_some()
            },
            WORK_MS,
            check,
        );

        let toggle_key = {
            let error = error.clone();
            let is_open = is_open.clone();
            let password = password.clone();
            let seconds = seconds.clone();
            let wants_key = wants_key.clone();
            move |_: ClickEvent| {
                let is_trusted = *seconds.peek() > 0;
                if is_trusted {
                    wants_key.toggle();
                    return;
                }
                password.set(String::new());
                error.set(None);
                is_open.set(true);
            }
        };
        let change_open = {
            let is_open = is_open.clone();
            let proof = proof.clone();
            move |next: bool| {
                if !next {
                    proof.set(None);
                }
                is_open.set(next);
            }
        };
        let change_password = {
            let error = error.clone();
            let password = password.clone();
            move |text: String| {
                password.set(text);
                error.set(None);
            }
        };
        let submit = {
            let error = error.clone();
            let password = password.clone();
            let proof = proof.clone();
            move |_: FormEvent| {
                prevent_default();
                if password.peek().is_empty() {
                    error.set(Some("Enter your password".to_string()));
                    return;
                }
                proof.set(Some(Proof::Password));
            }
        };
        let use_passkey = {
            let proof = proof.clone();
            move |_: ()| proof.set(Some(Proof::Passkey))
        };

        let is_trusted = seconds() > 0;
        let is_revealed = is_trusted && wants_key();
        let is_checking = proof.read().is_some();
        let clock = clock_of(seconds());
        div()
            .look(panel_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .border_color(theme().border)
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .border_b_1()
                            .px_4()
                            .py_3()
                            .sm(|look| look.px_5()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Access key"),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("Anyone who has it can read your workspace."),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_3()
                            .px_4()
                            .py_4()
                            .sm(|look| look.px_5()),
                    )
                    .child(
                        KeyIcon::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .size_4()
                                    .flex_shrink_0(),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                cn([
                                    Look::new().font_family(MONO),
                                    Look::new()
                                        .min_w_0()
                                        .flex_1()
                                        .flex_basis(rems(12.0))
                                        .font_family(MONO)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                ]),
                            )
                            .child(shown_key_of(is_revealed)),
                    )
                    .when(
                        is_revealed,
                        |parent| {
                            parent
                                .child(
                                    CopyButton::new()
                                        .text(ACCESS_KEY)
                                        .label("Copy the access key"),
                                )
                        },
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .on_click(toggle_key)
                            .child(
                                Swap::new()
                                    .swap_key(is_revealed.to_string())
                                    .content({
                                        let is_revealed = is_revealed.clone();
                                        move || action_glyph_of(is_revealed)
                                    }),
                            )
                            .child(action_label_of(is_revealed)),
                    ),
            )
            .child(
                Fold::new()
                    .open(is_trusted)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.025))
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .px_4()
                                    .py_3()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .sm(|look| look.px_5()),
                            )
                            .child(
                                ShieldCheckIcon::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().success_foreground)
                                            .size_4()
                                            .flex_shrink_0(),
                                    ),
                            )
                            .child(
                                html::inline()
                                    .child("You confirmed it is you. We ask again in ")
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().foreground).tabular())
                                            .child(clock),
                                    ),
                            ),
                    ),
            )
            .child(
                Dialog::new()
                    .open(is_open())
                    .on_open_change(change_open)
                    .child(
                        DialogContent::new()
                            .look(Look::new().max_w_96())
                            .child(
                                DialogHeader::new()
                                    .child(DialogTitle::new().child("Confirm it is you"))
                                    .child(
                                        DialogDescription::new()
                                            .child(
                                                "The access key opens your workspace, so we check before showing it.",
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_4())
                                    .child(
                                        control::form(
                                            submit,
                                            div()
                                                .look(Look::new().flex().flex_col().gap_4())
                                                .child(
                                                    PasswordField::new()
                                                        .label("Password")
                                                        .value(password())
                                                        .when_some(error(), |parent, error| parent.error(error))
                                                        .autocomplete("current-password")
                                                        .read_only(is_checking)
                                                        .on_value_change(change_password),
                                                )
                                                .child(
                                                    SubmitButton::new()
                                                        .label("Confirm and reveal")
                                                        .working_label("Checking")
                                                        .is_working(is_checking),
                                                ),
                                        ),
                                    )
                                    .child(AuthDivider::new().label("or"))
                                    .child(
                                        StepAction::new()
                                            .disabled(is_checking)
                                            .on_action(use_passkey)
                                            .child(FingerprintIcon::new())
                                            .child("Use a passkey"),
                                    )
                                    .child(
                                        PreviewNote::new()
                                            .text("The password this preview accepts is")
                                            .secret(PREVIEW_PASSWORD),
                                    ),
                            ),
                    ),
            )
    }
}
