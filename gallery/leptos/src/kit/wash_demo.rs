//! The wash demo, as `app/kit/_demos/wash-demo.tsx` draws it in ndekoui.

use leptos::prelude::*;

use crate::components::ui::switch::Switch;
use crate::components::ui::wash::{Wash, WashShape};

/// The words after the agent's name.
fn run_word_of(is_running: bool) -> &'static str {
    if is_running {
        return "is running";
    }
    "is idle"
}

/// The featured card of a pricing table, then a bar whose wash follows a
/// switch.
#[component]
pub fn WashDemo() -> impl IntoView {
    let is_running = RwSignal::new(true);
    let set_running = Callback::new(move |checked: bool| is_running.set(checked));
    let is_shown = Signal::derive(move || is_running.get());
    let run_word = move || {
        let running = is_running.get();
        run_word_of(running)
    };

    view! {
        <div class="flex w-full max-w-sm flex-col gap-3">
            <div class="bg-card hairline-ring ring-border relative isolate rounded-xl p-4">
                <Wash />
                <p class="text-sm font-medium">"Team plan"</p>
                <p class="text-muted-foreground text-[13px]">
                    "The one featured card of a pricing table"
                </p>
                <p class="mt-6 text-2xl font-semibold tabular-nums">"29 EUR"</p>
            </div>
            <div class="bg-card hairline-ring ring-border relative isolate flex h-10 items-center gap-2 rounded-lg px-3 text-[13px]">
                <Wash shape=WashShape::Bar color="var(--info)" is_shown=is_shown />
                <span class="min-w-0 flex-1 truncate">"Researcher " {run_word}</span>
                <Switch
                    checked=is_running
                    on_checked_change=set_running
                    attr:aria-label="Researcher is running"
                />
            </div>
        </div>
    }
}

/// The demo, as the catalogue draws it.
pub fn render() -> AnyView {
    view! { <WashDemo /> }.into_any()
}
