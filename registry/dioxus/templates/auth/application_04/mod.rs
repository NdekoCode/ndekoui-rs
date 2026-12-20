pub mod auth_kit;
pub mod brand_mark;
pub mod data;
pub mod email_check;
pub mod password_parts;
pub mod reset_flow;
pub mod sign_in_flow;
pub mod sign_up_flow;

use dioxus::prelude::*;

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

/// Sign in, create an account and reset a password on one page: each flow
/// links to the others and the card swaps from one to the next.
#[component]
pub fn Application04() -> Element {
    let mut flow = use_signal(|| Flow::SignIn);
    let mut has_moved = use_signal(|| false);
    let current_flow = flow();
    let starts_focused = has_moved();

    let mut open = move |next_flow: Flow| {
        flow.set(next_flow);
        has_moved.set(true);
    };

    let shown_flow = match current_flow {
        Flow::SignIn => rsx! {
            SignInFlow {
                starts_focused,
                on_create_account: move |_| open(Flow::SignUp),
                on_forgot_password: move |_| open(Flow::Reset),
            }
        },
        Flow::SignUp => rsx! {
            SignUpFlow { starts_focused, on_sign_in: move |_| open(Flow::SignIn) }
        },
        Flow::Reset => rsx! {
            ResetFlow { starts_focused, on_sign_in: move |_| open(Flow::SignIn) }
        },
    };

    rsx! {
        AuthFrame { footer: footer_of(current_flow),
            StepSwap { step_key: key_of(current_flow), {shown_flow} }
        }
    }
}
