use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::MailIcon;

use super::parts::submit_content::{SubmitContent, SubmitIcon, SubmitView};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::input::Input;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SubmitState {
    Idle,
    Sending,
    Sent,
}

const SENDING_DURATION_MS: u64 = 1000;

const BRAND_STYLE: &str = "--gem:var(--primary)";

const LINK: &str = concat!(
    "text-primary-ink rounded-sm font-medium underline-offset-4 hover:underline ",
    "focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25",
);

#[component]
fn AcmeMark() -> impl IntoView {
    view! {
        <span
            aria-hidden="true"
            style=BRAND_STYLE
            class="gem-plate flex size-10 shrink-0 items-center justify-center rounded-xl"
        >
            <svg
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2.25"
                stroke-linecap="round"
                stroke-linejoin="round"
                class="size-5"
            >
                <path d="M12 4.5 20 19H4l8-14.5Z" />
                <path d="M8.75 14h6.5" />
            </svg>
        </span>
    }
}

/// What the submit button shows in each state.
fn submit_view_of(state: SubmitState) -> SubmitView {
    match state {
        SubmitState::Sending => SubmitView {
            key: "sending",
            icon: Some(SubmitIcon::Loader),
            label: "Subscribing…".to_string(),
        },
        SubmitState::Sent => SubmitView {
            key: "sent",
            icon: Some(SubmitIcon::Check),
            label: "Subscribed".to_string(),
        },
        SubmitState::Idle => SubmitView {
            key: "idle",
            icon: None,
            label: "Subscribe".to_string(),
        },
    }
}

/// An email field whose button turns into Subscribed.
#[component]
pub fn Dialog09() -> impl IntoView {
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
    let subscribe = move |event: leptos::ev::SubmitEvent| {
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
            <DialogTrigger class=class>"Subscribe to updates"</DialogTrigger>
            <DialogContent class="max-w-md">
                <div class="flex flex-col items-center gap-4">
                    <AcmeMark />
                    <DialogHeader class="px-8 text-center">
                        <DialogTitle>"Never miss a release"</DialogTitle>
                        <DialogDescription>
                            "One email a month with new features and fixes. Unsubscribe in one click."
                        </DialogDescription>
                    </DialogHeader>
                </div>
                <form class="flex flex-col gap-3" on:submit=subscribe>
                    <div class="relative">
                        <Input
                            attr:r#type="email"
                            attr:autocomplete="email"
                            attr:aria-label="Email"
                            attr:placeholder="you@company.com"
                            class="peer ps-8"
                            attr:readonly=move || !is_idle()
                            attr:required=true
                        />
                        <MailIcon
                            class="text-muted-foreground/80 pointer-events-none absolute inset-y-0 start-2.5 my-auto size-4 peer-disabled:opacity-50"
                        />
                    </div>
                    <Button
                        r#type="submit"
                        size=ButtonSize::Lg
                        class="w-full data-disabled:opacity-100"
                        disabled=disabled
                        focusable_when_disabled=true
                    >
                        <SubmitContent view=submit_view />
                    </Button>
                </form>
                <p class="text-muted-foreground text-center text-xs">
                    "By subscribing you agree to our"
                    {" "}
                    <a href="#" class=LINK>"Privacy Policy"</a>
                    "."
                </p>
            </DialogContent>
        </Dialog>
    }
}
