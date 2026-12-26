use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{
    OpenChangeReason, Popover, PopoverContent, PopoverTrigger, Side,
};

struct Hint {
    title: &'static str,
    text: &'static str,
}

const HINTS: [Hint; 3] = [
    Hint {
        title: "Quantities take sums",
        text: "Write 12+6 and leave the field. It becomes 18.",
    },
    Hint {
        title: "Days without a van",
        text: "Greyed days have no delivery. The customer can still come to the shop.",
    },
    Hint {
        title: "Prices follow the plan",
        text: "Weekly customers pay five percent less. You can change it for one order.",
    },
];

const DAYS: [(&str, bool); 5] = [
    ("Mon", false),
    ("Tue", true),
    ("Wed", true),
    ("Thu", false),
    ("Fri", true),
];

const LOAF_CENTS: usize = 608;

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-sm flex-col gap-5 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const DOT: &str = "group/dot focus-visible:ring-ring/50 flex size-6 cursor-pointer items-center justify-center rounded-full outline-none transition-[opacity,scale] duration-200 focus-visible:ring-[3px] starting:scale-50 starting:opacity-0 motion-reduce:transition-opacity";

const DOT_FACE: &str = "bg-primary ring-primary/25 group-hover/dot:ring-primary/40 group-data-popup-open/dot:scale-75 block size-2 rounded-full ring-4 transition-[box-shadow,scale] duration-200 motion-reduce:transition-none";

const DAY: &str = "hairline-ring ring-border focus-visible:ring-ring/50 aria-pressed:bg-primary aria-pressed:text-primary-foreground not-aria-pressed:hover:bg-foreground/5 flex h-9 cursor-pointer items-center justify-center rounded-md text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-40";

fn sum_of(text: &str) -> Option<usize> {
    let numbers = text.split('+').map(|part| part.trim().parse::<usize>());
    let numbers: Result<Vec<usize>, _> = numbers.collect();
    let sum = numbers.ok()?.into_iter().sum::<usize>();
    (sum <= 9999).then_some(sum)
}

fn price_text_of(count: Option<usize>) -> String {
    let Some(count) = count else {
        return "Check the quantity".to_string();
    };
    let cents = count * LOAF_CENTS;
    let whole = cents / 100;
    let rest = cents % 100;
    format!("${whole}.{rest:02}")
}

fn left_text_of(seen: &[usize]) -> String {
    let left = HINTS.len() - seen.len();
    match left {
        0 => "Every hint has been read".to_string(),
        left => format!("{} on this page", count_of(left, "hint", None)),
    }
}

#[component]
fn HintDot(index: usize, seen: RwSignal<Vec<usize>>) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let change_open = move |change: (bool, OpenChangeReason)| is_open.set(change.0);
    let understand = move |_: ev::MouseEvent| {
        is_open.set(false);
        seen.write().push(index);
    };
    view! {
        <Popover open=Signal::derive(move || *is_open.read()) on_open_change=change_open>
            <PopoverTrigger class=DOT attr:aria-label=format!("Hint: {}", HINTS[index].title)>
                <span class=DOT_FACE></span>
            </PopoverTrigger>
            <PopoverContent side=Side::Top class="flex w-64 flex-col gap-3 p-3">
                <div class="flex flex-col gap-1">
                    <p class="text-[13px] font-medium">{HINTS[index].title}</p>
                    <p class="text-muted-foreground text-xs text-pretty">{HINTS[index].text}</p>
                </div>
                <Button size=ButtonSize::Sm class="w-fit" on_click=understand>"Understood"</Button>
            </PopoverContent>
        </Popover>
    }
}

#[component]
pub fn Tour03() -> impl IntoView {
    let id = use_id();
    let field_id = RwSignal::new(id);
    let seen = RwSignal::new(Vec::<usize>::new());
    let quantity = RwSignal::new("12".to_string());
    let day = RwSignal::new(1_usize);
    let settle_quantity = move |_: ev::FocusEvent| {
        let sum = sum_of(&quantity.read_untracked());
        if let Some(sum) = sum {
            quantity.set(sum.to_string());
        }
    };
    let hide_all = move |_: ev::MouseEvent| seen.set((0..HINTS.len()).collect());
    view! {
        <div class="flex w-full max-w-sm flex-col gap-3">
            <section aria-label="New order" class=CARD>
                <div class="flex flex-col gap-1.5">
                    <div class="flex h-6 items-center gap-1">
                        <label
                            for=field_id.read_untracked().clone()
                            class="text-[13px] font-medium"
                        >
                            "Rye loaves"
                        </label>
                        <Show when=move || !seen.read().contains(&0)>
                            <HintDot index=0 seen=seen />
                        </Show>
                    </div>
                    <div on:focusout=settle_quantity>
                        <Input
                            id=field_id.read_untracked().clone()
                            attr:inputmode="numeric"
                            attr:autocomplete="off"
                            attr:aria-invalid=move || sum_of(&quantity.read()).is_none().to_string()
                            class="tabular-nums"
                            value=Signal::derive(move || quantity.read().clone())
                            on_value_change=move |next: String| quantity.set(next)
                        />
                    </div>
                </div>
                <div class="flex flex-col gap-1.5">
                    <div class="flex h-6 items-center gap-1">
                        <span class="text-[13px] font-medium">"Day"</span>
                        <Show when=move || !seen.read().contains(&1)>
                            <HintDot index=1 seen=seen />
                        </Show>
                    </div>
                    <div role="group" aria-label="Day" class="grid grid-cols-5 gap-1.5">
                        <For each=move || 0..DAYS.len() key=|index| *index let:index>
                            <button
                                type="button"
                                aria-pressed=move || (*day.read() == index).to_string()
                                disabled=!DAYS[index].1
                                class=DAY
                                on:click=move |_| day.set(index)
                            >
                                {DAYS[index].0}
                            </button>
                        </For>
                    </div>
                </div>
                <div class="hairline-t border-border flex items-center justify-between pt-4">
                    <div class="flex h-6 items-center gap-1">
                        <span class="text-[13px] font-medium">"Total"</span>
                        <Show when=move || !seen.read().contains(&2)>
                            <HintDot index=2 seen=seen />
                        </Show>
                    </div>
                    <span class="text-base font-semibold tabular-nums" aria-live="polite">
                        {move || price_text_of(sum_of(&quantity.read()))}
                    </span>
                </div>
            </section>
            <div class="flex min-h-7 items-center justify-between gap-2">
                <p role="status" class="text-muted-foreground text-xs">
                    {move || left_text_of(&seen.read())}
                </p>
                <Show
                    when=move || seen.read().len() == HINTS.len()
                    fallback=move || {
                        view! {
                            <Button
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::Sm
                                on_click=hide_all
                            >
                                "Hide the hints"
                            </Button>
                        }
                    }
                >
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=move |_: ev::MouseEvent| seen.set(Vec::new())
                    >
                        "Show them again"
                    </Button>
                </Show>
            </div>
        </div>
    }
}
