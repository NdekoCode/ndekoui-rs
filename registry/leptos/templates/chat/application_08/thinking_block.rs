use leptos::prelude::*;
use ndekoui_leptos::icons::{BrainIcon, ChevronDownIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{Timespan, elapsed_of, format_duration};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::streamed_text::StreamedText;

use super::data::THOUGHT;
use super::session::{Stage, WORD_MS};

const CHEVRON: &str = "text-muted-foreground ms-auto size-3.5 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

fn headline_of(stage: Stage, duration: &str) -> String {
    if stage == Stage::Thinking {
        return String::from("Thinking");
    }
    if stage == Stage::Stopped {
        return format!("Stopped after {duration}");
    }
    format!("Thought for {duration}")
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

/// A person's choice to open or close the thought, kept while the stage
/// it was made in lasts: the thought opens while it is written and folds
/// once it is done, unless the person chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OpenChoice {
    is_open: bool,
    was_thinking: bool,
}

fn open_of(choice: Option<OpenChoice>, is_thinking: bool) -> bool {
    let Some(choice) = choice else {
        return is_thinking;
    };
    if choice.was_thinking != is_thinking {
        return is_thinking;
    }
    choice.is_open
}

/// The assistant's thought, streamed while it thinks, then folded under
/// how long it took.
#[component]
pub fn ThinkingBlock(
    #[prop(into)] stage: Signal<Stage>,
    #[prop(into)] is_active: Signal<bool>,
    #[prop(into)] started_at: Signal<Option<f64>>,
    #[prop(into)] thought_ended_at: Signal<Option<f64>>,
) -> impl IntoView {
    let choice = RwSignal::new(None::<OpenChoice>);
    let panel_id = use_id();
    let is_thinking = Signal::derive(move || stage.get() == Stage::Thinking);
    let span = Signal::derive(move || Timespan {
        started_at: started_at.get(),
        ended_at: thought_ended_at.get(),
    });
    let headline = Signal::derive(move || {
        let ended_at = thought_ended_at.get().unwrap_or(0.0);
        let elapsed = elapsed_of(span.get(), ended_at);
        let duration = format_duration(elapsed);
        headline_of(stage.get(), &duration)
    });
    let is_open = Signal::derive(move || open_of(choice.get(), is_thinking.get()));
    let toggle = move |_| {
        let next = OpenChoice {
            is_open: !is_open.get_untracked(),
            was_thinking: is_thinking.get_untracked(),
        };
        choice.set(Some(next));
    };
    let chevron_class = Signal::derive(move || cn(&[CHEVRON, chevron_turn_of(is_open.get())]));
    let fold_id = panel_id.clone();
    view! {
        <div class="bg-foreground/[0.03] dark:bg-foreground/[0.05] rounded-xl p-1.5">
            <button
                type="button"
                aria-expanded=move || is_open.get().to_string()
                aria-controls=panel_id
                on:click=toggle
                class="hover:bg-foreground/[0.04] focus-visible:ring-ring/25 flex h-8 w-full cursor-pointer items-center gap-2 rounded-lg px-2 text-start text-[13px] outline-none focus-visible:ring-[3px]"
            >
                <BrainIcon class="text-muted-foreground size-4 shrink-0" />
                <span class="min-w-0 truncate font-medium">
                    <WordRoll text=headline />
                </span>
                <Show when=move || is_thinking.get()>
                    <LiveDuration
                        item=span
                        is_running=true
                        class="text-muted-foreground w-10 text-xs"
                    />
                </Show>
                <ChevronDownIcon class=chevron_class />
            </button>
            <Fold open=is_open id=fold_id>
                <p class="text-muted-foreground px-2 pt-1.5 pb-2 text-[13px] leading-relaxed">
                    <StreamedText
                        text=THOUGHT
                        is_streaming=is_thinking
                        is_active=is_active
                        word_ms=WORD_MS
                    />
                </p>
            </Fold>
        </div>
    }
}
