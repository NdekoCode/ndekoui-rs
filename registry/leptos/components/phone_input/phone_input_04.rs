use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{PhoneIcon, PhoneOffIcon};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::phone_input::{PhoneInput, PhoneNumber};

const CARD: &str = "bg-card hairline-ring ring-border w-full min-w-0 max-w-sm rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const STAGE: &str =
    "relative flex h-8 items-center gap-3 text-[13px] transition-opacity duration-200";

const DOT: &str = "size-2 rounded-full transition-[background-color,scale] duration-200";

const STAGE_MS: u64 = 1500;

const STAGES: [&str; 3] = [
    "Your phone rings first",
    "Then the workshop rings",
    "You are both on the line",
];

fn stage_tone_of(index: usize, reached: usize) -> &'static str {
    if index <= reached {
        return "opacity-100";
    }
    "opacity-45"
}

fn dot_tone_of(index: usize, reached: usize) -> &'static str {
    if index < reached {
        return "bg-success";
    }
    if index == reached {
        return "bg-primary scale-125";
    }
    "bg-foreground/20"
}

fn title_of(stage: Option<usize>) -> &'static str {
    match stage {
        None => "Talk to the workshop now",
        Some(stage) if stage + 1 < STAGES.len() => "Placing the call",
        Some(_) => "Connected to the workshop",
    }
}

#[component]
pub fn PhoneInput04() -> impl IntoView {
    let phone = RwSignal::new(PhoneNumber::new("DE", ""));
    let stage = RwSignal::new(None::<usize>);
    Effect::new(move |_| {
        let Some(current) = stage.get() else {
            return;
        };
        let is_last = current + 1 == STAGES.len();
        if is_last {
            return;
        }
        let timer = start_timeout(move || stage.set(Some(current + 1)), STAGE_MS);
        on_cleanup(move || timer.clear());
    });
    let call = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if phone.with_untracked(PhoneNumber::is_complete) {
            stage.set(Some(0));
        }
    };
    let is_blocked = Signal::derive(move || !phone.with(PhoneNumber::is_complete));
    let is_calling = Memo::new(move |_| stage.with(Option::is_some));
    let reached = move || stage.get().unwrap_or_default();
    let calling = move || {
        let stages = STAGES.into_iter().enumerate().map(move |(index, text)| {
            view! {
                <li class=move || cn(&[STAGE, stage_tone_of(index, reached())])>
                    <span
                        aria-hidden="true"
                        class=move || cn(&[DOT, dot_tone_of(index, reached())])
                    ></span>
                    {text}
                </li>
            }
        });
        view! {
            <div class="flex flex-col gap-3 pt-3 transition-opacity duration-200 starting:opacity-0">
                <ol>{stages.collect_view()}</ol>
                <p class="text-muted-foreground text-xs tabular-nums">
                    {move || format!("Calling {}", phone.with(PhoneNumber::international))}
                </p>
                <Button
                    variant=ButtonVariant::Destructive
                    on_click=move |_: ev::MouseEvent| stage.set(None)
                >
                    <PhoneOffIcon />
                    "Hang up"
                </Button>
            </div>
        }
        .into_any()
    };
    let form = move || {
        view! {
            <form
                class="flex flex-col gap-4 pt-1 transition-opacity duration-200 starting:opacity-0"
                on:submit=call
            >
                <p class="text-muted-foreground text-xs">
                    "We call you, so the call is free for you."
                </p>
                <PhoneInput
                    label="Your number"
                    value=phone
                    on_value_change=move |next: PhoneNumber| phone.set(next)
                />
                <Button r#type="submit" disabled=is_blocked>
                    <PhoneIcon />
                    "Call me now"
                </Button>
            </form>
        }
        .into_any()
    };
    let content = move || {
        if is_calling.get() {
            return calling();
        }
        form()
    };
    view! {
        <section aria-label="Call the workshop" class=CARD>
            <h3 aria-live="polite" class="text-sm font-medium">
                {move || title_of(stage.get())}
            </h3>
            <AnimatedSize>{content}</AnimatedSize>
        </section>
    }
}
