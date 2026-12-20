use leptos::prelude::*;
use ndekoui_leptos::icons::{BrainIcon, ChevronDownIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{Timespan, elapsed_of, format_duration};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::LiveDuration;
use crate::components::ui::streamed_text::StreamedText;

use super::data::{Effort, effort_word_of};
use super::session::{TurnStage, WORD_MS};

const TOGGLE: &str = "hover:bg-foreground/[0.04] focus-visible:ring-ring/25 flex h-8 w-full cursor-pointer items-center gap-2 rounded-lg px-2 text-start text-[13px] outline-none focus-visible:ring-[3px]";

const CHEVRON: &str = "text-muted-foreground ms-auto size-3.5 shrink-0 transition-transform duration-200 ease-(--ease-out-strong)";

/// A person's choice to open or fold the thought, which holds only while
/// the agent stays in the state it was made in.
#[derive(Clone, Copy, Debug, PartialEq)]
struct OpenChoice {
    made_while_thinking: bool,
    is_open: bool,
}

fn headline_of(is_thinking: bool, duration: &str, effort: Effort) -> String {
    if is_thinking {
        return "Thinking".to_string();
    }
    let word = effort_word_of(effort);
    let word = word.to_lowercase();
    format!("Thought for {duration}, {word} effort")
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

/// Open while the agent thinks, unless the person chose otherwise since.
fn is_open_of(choice: Option<OpenChoice>, is_thinking: bool) -> bool {
    let Some(choice) = choice else {
        return is_thinking;
    };
    if choice.made_while_thinking != is_thinking {
        return is_thinking;
    }
    choice.is_open
}

/// The agent's thought, open while it thinks, then folded into one line
/// that says how long it thought and how hard.
#[component]
pub fn ThinkingRow(
    text: &'static str,
    #[prop(into)] stage: Signal<TurnStage>,
    effort: Effort,
    #[prop(into)] is_active: Signal<bool>,
    started_at: f64,
    #[prop(into)] thought_ended_at: Signal<Option<f64>>,
) -> impl IntoView {
    let choice = RwSignal::new(None::<OpenChoice>);
    let panel_id = use_id();
    let is_thinking = Memo::new(move |_| stage.get() == TurnStage::Thinking);
    let span = Signal::derive(move || Timespan {
        started_at: Some(started_at),
        ended_at: thought_ended_at.get(),
    });
    let headline = Signal::derive(move || {
        let end = thought_ended_at.get().unwrap_or_default();
        let elapsed = elapsed_of(span.get(), end);
        let duration = format_duration(elapsed);
        headline_of(is_thinking.get(), &duration, effort)
    });
    let is_open = Signal::derive(move || is_open_of(choice.get(), is_thinking.get()));
    let expanded = move || is_open.get().to_string();
    let chevron_class = Signal::derive(move || cn(&[CHEVRON, chevron_turn_of(is_open.get())]));
    let toggle = move |_| {
        let next = OpenChoice {
            made_while_thinking: is_thinking.get_untracked(),
            is_open: !is_open.get_untracked(),
        };
        choice.set(Some(next));
    };
    let controls = panel_id.clone();

    view! {
        <div class="bg-foreground/[0.03] dark:bg-foreground/[0.05] rounded-xl p-1.5">
            <button
                type="button"
                aria-expanded=expanded
                aria-controls=controls
                on:click=toggle
                class=TOGGLE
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
            <Fold open=is_open id=panel_id>
                <p class="text-muted-foreground px-2 pt-1.5 pb-2 text-[13px] leading-relaxed">
                    <StreamedText
                        text=text.to_string()
                        is_streaming=is_thinking
                        is_active=is_active
                        word_ms=WORD_MS
                    />
                </p>
            </Fold>
        </div>
    }
}
