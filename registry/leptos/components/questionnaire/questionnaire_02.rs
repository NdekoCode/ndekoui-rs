use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::CheckIcon;
use ndekoui_leptos::{cn, use_id};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::page_moves::focus_on;
use crate::components::ui::textarea::Textarea;

use super::parts::looks::CARD;

const MARKS: usize = 11;

const REASONS_LOW: [&str; 4] = ["Late van", "Wrong loaf", "Price", "Hard to reach you"];

const REASONS_HIGH: [&str; 4] = ["The crust", "On time", "Kind people", "Fair price"];

const MARK: &str = "hairline-ring ring-border focus-visible:ring-ring/50 aria-checked:bg-primary aria-checked:text-primary-foreground hover:bg-foreground/5 flex h-11 min-w-0 cursor-pointer items-center justify-center rounded-md text-sm font-medium tabular-nums outline-none transition-[background-color,color,scale] duration-150 focus-visible:ring-[3px] active:scale-95 motion-reduce:transition-colors";

const REASON: &str = "hairline-ring ring-border focus-visible:ring-ring/50 aria-pressed:bg-primary/12 aria-pressed:text-primary-ink hover:bg-foreground/5 flex h-8 cursor-pointer items-center rounded-full px-3 text-xs outline-none transition-colors duration-150 focus-visible:ring-[3px]";

#[derive(Clone, Debug, Default, PartialEq)]
struct Opinion {
    mark: Option<usize>,
    reasons: Vec<&'static str>,
    note: String,
    is_sent: bool,
}

impl Opinion {
    fn set_mark(&mut self, mark: usize) {
        let was_high = self.is_high();
        self.mark = Some(mark);
        if was_high != self.is_high() {
            self.reasons.clear();
        }
    }

    fn is_high(&self) -> bool {
        self.mark.is_some_and(|mark| mark >= 7)
    }

    fn reasons_offered(&self) -> Vec<&'static str> {
        if self.is_high() {
            return REASONS_HIGH.to_vec();
        }
        REASONS_LOW.to_vec()
    }

    fn question(&self) -> &'static str {
        if self.is_high() {
            return "What did we do well?";
        }
        "What went wrong?"
    }

    fn toggle(&mut self, reason: &'static str) {
        if self.reasons.contains(&reason) {
            self.reasons.retain(|kept| *kept != reason);
            return;
        }
        self.reasons.push(reason);
    }

    fn press(&mut self, key: &str) -> Option<usize> {
        let last = MARKS - 1;
        let current = self.mark;
        let next = match key {
            "ArrowRight" | "ArrowUp" => current.map_or(0, |mark| (mark + 1).min(last)),
            "ArrowLeft" | "ArrowDown" => current.map_or(last, |mark| mark.saturating_sub(1)),
            "Home" => 0,
            "End" => last,
            _ => return None,
        };
        self.set_mark(next);
        Some(next)
    }

    fn is_stop(&self, mark: usize) -> bool {
        self.mark.unwrap_or(0) == mark
    }

    fn summary(&self) -> String {
        let mark = self.mark.unwrap_or_default();
        if self.reasons.is_empty() {
            return format!("You gave {mark} out of 10.");
        }
        format!(
            "You gave {mark} out of 10 for: {}.",
            self.reasons.join(", ")
        )
    }
}

fn mark_id_of(base: &str, mark: usize) -> String {
    format!("{base}-{mark}")
}

fn tab_stop_of(is_stop: bool) -> &'static str {
    if is_stop {
        return "0";
    }
    "-1"
}

#[component]
pub fn Questionnaire02() -> impl IntoView {
    let opinion = RwSignal::new(Opinion::default());
    let id = use_id();
    let base = RwSignal::new(id);
    let press_key = move |event: ev::KeyboardEvent| {
        let next = opinion.write().press(&event.key());
        if let Some(mark) = next {
            event.prevent_default();
            focus_on(&mark_id_of(&base.read_untracked(), mark));
        }
    };
    view! {
        <section aria-label="Your last delivery" class=cn(&[CARD, "max-w-xl p-5"])>
            <AnimatedSize>
                <Show
                    when=move || opinion.read().is_sent
                    fallback=move || {
                        view! {
                            <div class="flex flex-col gap-5">
                                <div class="flex flex-col gap-3">
                                    <h3 class="text-base font-semibold text-balance">
                                        "Would you tell a neighbour about our delivery?"
                                    </h3>
                                    <div
                                        role="radiogroup"
                                        aria-label="From 0, never, to 10, certainly"
                                        class="grid grid-cols-6 gap-1 sm:grid-cols-11"
                                        on:keydown=press_key
                                    >
                                        <For each=move || 0..MARKS key=|mark| *mark let:mark>
                                            <button
                                                type="button"
                                                role="radio"
                                                id=mark_id_of(&base.read_untracked(), mark)
                                                tabindex=move || tab_stop_of(opinion.read().is_stop(mark))
                                                aria-checked=move || (opinion.read().mark == Some(mark)).to_string()
                                                class=MARK
                                                on:click=move |_| opinion.write().set_mark(mark)
                                            >
                                                {mark.to_string()}
                                            </button>
                                        </For>
                                    </div>
                                    <div
                                        aria-hidden="true"
                                        class="text-muted-foreground flex justify-between text-xs"
                                    >
                                        <span>"Never"</span>
                                        <span>"Certainly"</span>
                                    </div>
                                </div>
                                <Show when=move || opinion.read().mark.is_some()>
                                    <div
                                        class="flex flex-col gap-3 transition-opacity duration-200 starting:opacity-0"
                                    >
                                        <p class="text-[13px] font-medium" aria-live="polite">
                                            {move || opinion.read().question()}
                                        </p>
                                        <div
                                            role="group"
                                            aria-label="Reasons"
                                            class="flex flex-wrap gap-1.5"
                                        >
                                            <For
                                                each=move || opinion.read().reasons_offered()
                                                key=|reason| *reason
                                                let:reason
                                            >
                                                <button
                                                    type="button"
                                                    aria-pressed=move || opinion.read().reasons.contains(&reason).to_string()
                                                    class=REASON
                                                    on:click=move |_| opinion.write().toggle(reason)
                                                >
                                                    {reason}
                                                </button>
                                            </For>
                                        </div>
                                        <Textarea
                                            attr:aria-label="Anything to add"
                                            attr:placeholder="Anything to add"
                                            class="min-h-16"
                                            value=Signal::derive(move || opinion.read().note.clone())
                                            on_value_change=move |next: String| opinion.write().note = next
                                        />
                                        <Button
                                            class="w-fit"
                                            on_click=move |_: ev::MouseEvent| opinion.write().is_sent = true
                                        >
                                            "Send my answer"
                                        </Button>
                                    </div>
                                </Show>
                            </div>
                        }
                    }
                >
                    <div
                        role="status"
                        class="flex flex-col items-center gap-3 py-8 text-center transition-opacity duration-300 starting:opacity-0"
                    >
                        <span
                            class="bg-success/10 text-success-foreground flex size-11 items-center justify-center rounded-full"
                        >
                            <CheckIcon class="size-5" />
                        </span>
                        <p class="text-[13px]">{move || opinion.read().summary()}</p>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            on_click=move |_: ev::MouseEvent| opinion.write().is_sent = false
                        >
                            "Change my answer"
                        </Button>
                    </div>
                </Show>
            </AnimatedSize>
        </section>
    }
}
