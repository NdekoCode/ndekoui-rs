use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;

use super::parts::submit_content::{SubmitContent, SubmitIcon, SubmitView};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::textarea::Textarea;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SubmitState {
    Idle,
    Sending,
    Sent,
}

const SENDING_DURATION_MS: u64 = 1000;

const LINK: &str = concat!(
    "text-primary-ink rounded-sm font-medium underline-offset-4 hover:underline ",
    "focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25",
);

/// What the submit button shows in each state.
fn submit_view_of(state: SubmitState) -> SubmitView {
    match state {
        SubmitState::Sending => SubmitView {
            key: "sending",
            icon: Some(SubmitIcon::Loader),
            label: "Sending…".to_string(),
        },
        SubmitState::Sent => SubmitView {
            key: "sent",
            icon: Some(SubmitIcon::Check),
            label: "Feedback sent".to_string(),
        },
        SubmitState::Idle => SubmitView {
            key: "idle",
            icon: None,
            label: "Send feedback".to_string(),
        },
    }
}

/// A short message with links to help, sent in place.
#[component]
pub fn Dialog10() -> impl IntoView {
    let submit_state: RwSignal<SubmitState> = RwSignal::new(SubmitState::Idle);
    let submit_view = Signal::derive(move || submit_view_of(submit_state.get()));
    let is_idle = move || submit_state.get() == SubmitState::Idle;
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    let disabled = Signal::derive(move || !is_idle());
    let reset_on_open = move |open: bool| {
        if open {
            submit_state.set(SubmitState::Idle);
        }
    };
    let send_feedback = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        if !is_idle() {
            return;
        }
        submit_state.set(SubmitState::Sending);
    };
    Effect::new(move |_| {
        if submit_state.get() != SubmitState::Sending {
            return;
        }
        let timeout = start_timeout(
            move || submit_state.set(SubmitState::Sent),
            SENDING_DURATION_MS,
        );
        on_cleanup(move || timeout.clear());
    });
    view! {
        <Dialog on_open_change=reset_on_open>
            <DialogTrigger class=class>"Send feedback"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Send us feedback"</DialogTitle>
                    <DialogDescription>
                        "Watch the"
                        {" "}
                        <a href="#" class=LINK>"tutorials"</a>
                        ", read the"
                        {" "}
                        <a href="#" class=LINK>"documentation"</a>
                        {" "}
                        "or ask the"
                        {" "}
                        <a href="#" class=LINK>"community forum"</a>
                        {" "}
                        "for help."
                    </DialogDescription>
                </DialogHeader>
                <form class="flex flex-col gap-4" on:submit=send_feedback>
                    <Textarea
                        attr:aria-label="Feedback"
                        attr:placeholder="What should we improve first?"
                        attr:readonly=move || !is_idle()
                        attr:required=true
                    />
                    <div class="flex flex-col sm:flex-row sm:justify-end">
                        <Button
                            r#type="submit"
                            size=ButtonSize::Lg
                            class="min-w-36 data-disabled:opacity-100"
                            disabled=disabled
                            focusable_when_disabled=true
                        >
                            <SubmitContent view=submit_view />
                        </Button>
                    </div>
                </form>
            </DialogContent>
        </Dialog>
    }
}
