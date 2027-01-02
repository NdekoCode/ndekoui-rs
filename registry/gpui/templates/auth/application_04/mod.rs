pub mod auth_kit;
pub mod brand_mark;
pub mod data;
pub mod email_check;
pub mod password_parts;
pub mod reset_flow;
pub mod sign_in_flow;
pub mod sign_up_flow;

use ndekoui_gpui::drawing::Drawing;
use ndekoui_gpui::prelude::*;

use self::auth_kit::{AuthFrame, StepSwap};
use self::reset_flow::ResetFlow;
use self::sign_in_flow::SignInFlow;
use self::sign_up_flow::SignUpFlow;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Flow {
    SignIn,
    SignUp,
    Reset,
}

fn key_of(flow: Flow) -> &'static str {
    match flow {
        Flow::SignIn => "sign-in",
        Flow::SignUp => "sign-up",
        Flow::Reset => "reset",
    }
}

fn footer_of(flow: Flow) -> &'static str {
    match flow {
        Flow::SignIn => "Trouble signing in? A workspace admin can send you a new invitation.",
        Flow::SignUp => {
            "By creating an account you accept the terms of service and the privacy notice"
        }
        Flow::Reset => "For your safety, this page never says whether an account uses an address",
    }
}

pub struct Application04 {
    key: Key,
}

component!(Application04);
ndekoui_gpui::default_new!(Application04);

#[allow(dead_code)]
impl Application04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Application04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let flow = use_signal(window, cx, || Flow::SignIn);
        let has_moved = use_signal(window, cx, || false);
        let current_flow = flow();
        let starts_focused = has_moved();

        let open = move |next_flow: Flow| {
            flow.set(next_flow);
            has_moved.set(true);
        };

        let shown_flow = Drawing::new({
            let current_flow = current_flow.clone();
            move || match current_flow {
                Flow::SignIn => SignInFlow::new()
                    .starts_focused(starts_focused)
                    .on_create_account({
                        let open = open.clone();
                        move |_| open(Flow::SignUp)
                    })
                    .on_forgot_password({
                        let open = open.clone();
                        move |_| open(Flow::Reset)
                    })
                    .into_any_element(),
                Flow::SignUp => SignUpFlow::new()
                    .starts_focused(starts_focused)
                    .on_sign_in({
                        let open = open.clone();
                        move |_| open(Flow::SignIn)
                    })
                    .into_any_element(),
                Flow::Reset => ResetFlow::new()
                    .starts_focused(starts_focused)
                    .on_sign_in({
                        let open = open.clone();
                        move |_| open(Flow::SignIn)
                    })
                    .into_any_element(),
            }
        });

        AuthFrame::new().footer(footer_of(current_flow)).children(
            StepSwap::new()
                .step_key(key_of(current_flow))
                .content(move || shown_flow.clone())
                .roots(window, cx),
        )
    }
}
