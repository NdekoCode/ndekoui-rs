pub mod auth_kit;
pub mod brand_mark;
pub mod data;
pub mod email_check;
pub mod password_parts;
pub mod reset_flow;
pub mod sign_in_flow;
pub mod sign_up_flow;

use leptos::prelude::*;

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
pub fn Application04() -> impl IntoView {
    let flow = RwSignal::new(Flow::SignIn);
    let has_moved = RwSignal::new(false);
    let flow_key = Signal::derive(move || key_of(flow.get()));
    let footer = Signal::derive(move || footer_of(flow.get()));

    // The next flow opens focused, so it reads that the person moved.
    let open = move |next_flow: Flow| {
        has_moved.set(true);
        flow.set(next_flow);
    };
    let open_sign_in = Callback::new(move |_: ()| open(Flow::SignIn));
    let open_sign_up = Callback::new(move |_: ()| open(Flow::SignUp));
    let open_reset = Callback::new(move |_: ()| open(Flow::Reset));

    let shown_flow = move || {
        let starts_focused = has_moved.get_untracked();
        match flow.get() {
            Flow::SignIn => view! {
                <SignInFlow
                    starts_focused=starts_focused
                    on_create_account=open_sign_up
                    on_forgot_password=open_reset
                />
            }
            .into_any(),
            Flow::SignUp => {
                view! { <SignUpFlow starts_focused=starts_focused on_sign_in=open_sign_in /> }
                    .into_any()
            }
            Flow::Reset => {
                view! { <ResetFlow starts_focused=starts_focused on_sign_in=open_sign_in /> }
                    .into_any()
            }
        }
    };

    view! {
        <AuthFrame footer=footer>
            <StepSwap step_key=flow_key>{shown_flow}</StepSwap>
        </AuthFrame>
    }
}
