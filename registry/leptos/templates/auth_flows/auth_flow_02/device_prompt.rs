use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{FaceIdIcon, LoaderCircleIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};

use super::data::{PRODUCT_NAME, PROMPT_MS, Step};
use super::parts::use_delay;
use super::session::Session;

fn title_of(is_signing_in: bool) -> String {
    if is_signing_in {
        return format!("Sign in to {PRODUCT_NAME}?");
    }
    format!("Save a passkey for {PRODUCT_NAME}?")
}

fn line_of(is_checking: bool) -> &'static str {
    if is_checking {
        return "Checking that it is you";
    }
    "Your device asks for your face, fingerprint or screen lock."
}

fn glyph_of(is_checking: bool) -> AnyView {
    if is_checking {
        return view! { <LoaderCircleIcon class="size-7 animate-spin" /> }.into_any();
    }
    view! { <FaceIdIcon class="size-7" /> }.into_any()
}

#[component]
pub fn DevicePrompt(session: Session) -> impl IntoView {
    let is_checking = RwSignal::new(false);
    let title = move || {
        let is_signing_in = session.step.get() == Step::Start;
        title_of(is_signing_in)
    };
    let glyph_key = Signal::derive(move || is_checking.get().to_string());

    use_delay(is_checking, PROMPT_MS, move || {
        is_checking.set(false);
        session.confirm_prompt();
    });

    let cancel = move || {
        is_checking.set(false);
        session.cancel_prompt();
    };
    let change_open = move |next: bool| {
        if !next {
            cancel();
        }
    };

    view! {
        <Dialog open=session.is_prompt_open on_open_change=change_open>
            <DialogContent class="max-w-xs" show_close_button=false>
                <span
                    aria-hidden="true"
                    class="keycap-3d text-primary-ink mx-auto flex size-16 items-center justify-center rounded-2xl"
                >
                    <Swap swap_key=glyph_key>{move || glyph_of(is_checking.get())}</Swap>
                </span>
                <DialogHeader class="items-center pr-0 text-center">
                    <DialogTitle>{title}</DialogTitle>
                    <DialogDescription attr:aria-live="polite">
                        {move || line_of(is_checking.get())}
                    </DialogDescription>
                </DialogHeader>
                <div class="grid grid-cols-2 gap-2">
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Lg
                        on_click=move |_: ev::MouseEvent| cancel()
                    >
                        "Cancel"
                    </Button>
                    <Button
                        size=ButtonSize::Lg
                        disabled=is_checking
                        focusable_when_disabled=true
                        on_click=move |_: ev::MouseEvent| is_checking.set(true)
                    >
                        "Unlock"
                    </Button>
                </div>
            </DialogContent>
        </Dialog>
    }
}
