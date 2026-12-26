use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{ArrowLeftIcon, ChevronRightIcon, TruckIcon};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::drawer::{
    Drawer, DrawerBody, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader,
    DrawerTitle, DrawerTrigger,
};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::textarea::Textarea;

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-sm flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const CHOICE: &str = "bg-foreground/[0.03] hover:bg-foreground/[0.06] focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-3 rounded-lg px-3 py-2.5 text-left transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const SEND_MS: u64 = 1100;

const SHORTEST: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Reason,
    Details,
    Sending,
    Sent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Reason {
    title: &'static str,
    hint: &'static str,
    question: &'static str,
}

const REASONS: [Reason; 4] = [
    Reason {
        title: "It never arrived",
        hint: "The tracking says delivered",
        question: "Where should it have been left?",
    },
    Reason {
        title: "Something is broken",
        hint: "Damaged on the way",
        question: "What is damaged, and how was it packed?",
    },
    Reason {
        title: "An item is missing",
        hint: "The box was not complete",
        question: "Which item is not in the box?",
    },
    Reason {
        title: "It is the wrong item",
        hint: "Another colour, size or product",
        question: "What did you receive instead?",
    },
];

fn missing_text_of(text: &str) -> String {
    let written = text.trim().chars().count();
    if written >= SHORTEST {
        return "Enough to look into it.".to_string();
    }
    let left = SHORTEST - written;
    match left {
        1 => "1 more character.".to_string(),
        _ => format!("{left} more characters."),
    }
}

fn is_enough(text: &str) -> bool {
    text.trim().chars().count() >= SHORTEST
}

fn state_label_of(is_reported: bool) -> &'static str {
    if is_reported {
        return "Being looked into";
    }
    "Delivered"
}

fn state_tone_of(is_reported: bool) -> BadgeVariant {
    if is_reported {
        return BadgeVariant::Warning;
    }
    BadgeVariant::Success
}

fn send_label_of(is_sending: bool) -> &'static str {
    if is_sending {
        return "Sending";
    }
    "Send the report"
}

#[component]
pub fn Drawer04() -> impl IntoView {
    let step = RwSignal::new(Step::Reason);
    let reason = RwSignal::new(REASONS[0]);
    let text = RwSignal::new(String::new());
    let is_reported = RwSignal::new(false);
    let restart = move || {
        step.set(Step::Reason);
        text.set(String::new());
    };
    Effect::new(move |_| {
        if step.get() != Step::Sending {
            return;
        }
        let timer = start_timeout(
            move || {
                is_reported.set(true);
                step.set(Step::Sent);
            },
            SEND_MS,
        );
        on_cleanup(move || timer.clear());
    });
    let is_sending = Signal::derive(move || step.get() == Step::Sending);
    let is_blocked = Signal::derive(move || {
        let is_short = !text.with(|text| is_enough(text));
        is_sending.get() || is_short
    });
    let change_open = move |next: bool| {
        let is_new = step.get_untracked() == Step::Sent;
        if next && is_new {
            restart();
        }
    };
    let choices = move || {
        let rows = REASONS.into_iter().map(move |choice| {
            let pick = move |_: ev::MouseEvent| {
                reason.set(choice);
                step.set(Step::Details);
            };
            view! {
                <button type="button" class=CHOICE on:click=pick>
                    <span class="min-w-0 flex-1">
                        <span class="block text-[13px] font-medium">{choice.title}</span>
                        <span class="text-muted-foreground block text-xs">{choice.hint}</span>
                    </span>
                    <ChevronRightIcon class="text-muted-foreground size-4 shrink-0" />
                </button>
            }
        });
        view! {
            <DrawerHeader>
                <DrawerTitle>"What went wrong?"</DrawerTitle>
                <DrawerDescription>
                    "Pick the closest answer, the next step asks for the details."
                </DrawerDescription>
            </DrawerHeader>
            <DrawerBody class="flex flex-col gap-2 pb-6">{rows.collect_view()}</DrawerBody>
        }
        .into_any()
    };
    let details = move || {
        let current = reason.get_untracked();
        view! {
            <DrawerHeader>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    class="-ms-2 w-fit"
                    disabled=is_sending
                    on_click=move |_: ev::MouseEvent| step.set(Step::Reason)
                >
                    <ArrowLeftIcon />
                    "Another reason"
                </Button>
                <DrawerTitle>{current.title}</DrawerTitle>
                <DrawerDescription>{current.question}</DrawerDescription>
            </DrawerHeader>
            <DrawerBody class="flex flex-col gap-2">
                <Textarea
                    class="min-h-24"
                    value=text
                    on_value_change=move |next: String| text.set(next)
                    attr:aria-label=current.question
                    attr:disabled=is_sending
                />
                <p class="text-muted-foreground text-xs tabular-nums">
                    {move || text.with(|text| missing_text_of(text))}
                </p>
            </DrawerBody>
            <DrawerFooter>
                <Button
                    size=ButtonSize::Lg
                    disabled=is_blocked
                    on_click=move |_: ev::MouseEvent| step.set(Step::Sending)
                >
                    {move || send_label_of(is_sending.get())}
                </Button>
            </DrawerFooter>
        }
        .into_any()
    };
    let sent = move || {
        view! {
            <div class="flex flex-col items-center gap-3 px-5 pt-4 pb-6 text-center">
                <DrawnCheck tone=DrawnCheckTone::Success class="size-10" />
                <DrawerTitle>"The report is in"</DrawerTitle>
                <DrawerDescription>
                    "The shop answers within two working days, by email."
                </DrawerDescription>
                <DrawerClose class=button_variants(
                    ButtonVariant::Outline,
                    ButtonSize::Default,
                )>"Back to the parcel"</DrawerClose>
            </div>
        }
        .into_any()
    };
    let page = Memo::new(move |_| match step.get() {
        Step::Sending => Step::Details,
        other => other,
    });
    let content = move || match page.get() {
        Step::Reason => choices(),
        Step::Details | Step::Sending => details(),
        Step::Sent => sent(),
    };
    view! {
        <div class=CARD>
            <div class="flex items-start gap-3">
                <span class="bg-foreground/[0.06] text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-lg">
                    <TruckIcon class="size-5" />
                </span>
                <div class="min-w-0 flex-1">
                    <p class="truncate text-sm font-medium">"Desk lamp and two bulbs"</p>
                    <p class="text-muted-foreground text-xs">"Parcel PX 4471, Monday 11:20"</p>
                </div>
                <Badge variant=Signal::derive(move || {
                    state_tone_of(is_reported.get())
                })>{move || state_label_of(is_reported.get())}</Badge>
            </div>
            <Drawer on_open_change=change_open>
                <DrawerTrigger class=button_variants(
                    ButtonVariant::Outline,
                    ButtonSize::Default,
                )>"Report a problem"</DrawerTrigger>
                <DrawerContent class="max-w-md">
                    <AnimatedSize>{content}</AnimatedSize>
                </DrawerContent>
            </Drawer>
            <Show when=move || is_reported.get()>
                <Button
                    variant=ButtonVariant::Ghost
                    on_click=move |_: ev::MouseEvent| {
                        is_reported.set(false);
                        restart();
                    }
                >
                    "Withdraw the report"
                </Button>
            </Show>
        </div>
    }
}
