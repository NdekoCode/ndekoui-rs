use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::use_id;

use super::parts::submit_content::{SubmitContent, SubmitIcon, SubmitView};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::textarea::Textarea;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SubmitState {
    Idle,
    Sending,
    Sent,
}

const SENDING_DURATION_MS: u64 = 1000;

const SCORES: [usize; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8];

const SEGMENT: &str = concat!(
    "relative flex h-8 flex-1 cursor-pointer items-center justify-center bg-card text-[13px] font-medium tabular-nums ",
    "shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 transition-[color,background-color,box-shadow] duration-150 ",
    "rounded-none first:rounded-s-full last:rounded-e-full hover:bg-foreground/[0.03] ",
    "has-data-checked:z-10 has-data-checked:bg-primary has-data-checked:text-primary-foreground has-data-checked:ring-(--ring-color) ",
    "[--ring-color:color-mix(in_oklab,black_15%,var(--primary))] dark:[--ring-color:color-mix(in_oklab,white_15%,var(--primary))] ",
    "has-focus-visible:z-10 has-focus-visible:ring-[3px] has-focus-visible:ring-ring/25",
);

fn score_of(score: usize) -> impl IntoView + use<> {
    let value = score.to_string();
    view! {
        <label class=SEGMENT>
            <RadioGroupItem value=value class="sr-only" />
            {score}
        </label>
    }
}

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

/// A scale from 0 to 8 on joined pills, then a reason.
#[component]
pub fn Dialog11() -> impl IntoView {
    let submit_state: RwSignal<SubmitState> = RwSignal::new(SubmitState::Idle);
    let submit_view = Signal::derive(move || submit_view_of(submit_state.get()));
    let id = use_id();
    let question_id = format!("{id}-question");
    let scale_id = format!("{id}-scale");
    let reason_id = format!("{id}-reason");
    let is_idle = move || submit_state.get() == SubmitState::Idle;
    let scores = move || {
        let scores = SCORES.into_iter().map(score_of);
        scores.collect_view()
    };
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
            <DialogTrigger class=class>"Rate your setup"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Help us improve"</DialogTitle>
                </DialogHeader>
                <form class="flex flex-col gap-5" on:submit=send_feedback>
                    <div class="flex flex-col gap-3">
                        <span
                            id=question_id.clone()
                            class="text-foreground text-[13px] leading-none font-medium"
                        >
                            "How hard was it to set up your account?"
                        </span>
                        <div class="flex flex-col gap-2">
                            <RadioGroup
                                attr:aria-labelledby=question_id.clone()
                                attr:aria-describedby=scale_id.clone()
                                class="flex gap-0 -space-x-px"
                            >
                                {scores}
                            </RadioGroup>
                            <div
                                id=scale_id.clone()
                                class="text-muted-foreground flex justify-between text-xs"
                            >
                                <span>"0 is very easy"</span>
                                <span>"8 is very hard"</span>
                            </div>
                        </div>
                    </div>
                    <div class="grid gap-2">
                        <Label attr:r#for=reason_id.clone()>"Why did you give this rating?"</Label>
                        <Textarea
                            attr:id=reason_id.clone()
                            attr:placeholder="The step that took the longest was..."
                            attr:readonly=move || !is_idle()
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
            </DialogContent>
        </Dialog>
    }
}
