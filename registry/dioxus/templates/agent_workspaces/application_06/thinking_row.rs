use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BrainIcon, ChevronDownIcon};
use ndekoui_dioxus::{cn, use_id};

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
    stage: TurnStage,
    effort: Effort,
    is_active: bool,
    started_at: f64,
    #[props(!optional)] thought_ended_at: Option<f64>,
) -> Element {
    let mut choice = use_signal(|| None::<OpenChoice>);
    let panel_id = use_id();
    let is_thinking = stage == TurnStage::Thinking;
    let span = Timespan {
        started_at: Some(started_at),
        ended_at: thought_ended_at,
    };
    let end = thought_ended_at.unwrap_or_default();
    let elapsed = elapsed_of(span, end);
    let duration = format_duration(elapsed);
    let headline = headline_of(is_thinking, &duration, effort);
    let is_open = is_open_of(choice(), is_thinking);
    let chevron_class = cn(&[CHEVRON, chevron_turn_of(is_open)]);
    let toggle = move |_| {
        let next = OpenChoice {
            made_while_thinking: is_thinking,
            is_open: !is_open,
        };
        choice.set(Some(next));
    };

    let fold_id = panel_id.clone();
    rsx! {
        div { class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] rounded-xl p-1.5",
            button {
                r#type: "button",
                aria_expanded: "{is_open}",
                aria_controls: panel_id,
                onclick: toggle,
                class: TOGGLE,
                BrainIcon { class: "text-muted-foreground size-4 shrink-0" }
                span { class: "min-w-0 truncate font-medium",
                    WordRoll { text: headline }
                }
                if is_thinking {
                    LiveDuration {
                        item: span,
                        is_running: true,
                        class: "text-muted-foreground w-10 text-xs",
                    }
                }
                ChevronDownIcon { class: chevron_class }
            }
            Fold { open: is_open, id: fold_id,
                p { class: "text-muted-foreground px-2 pt-1.5 pb-2 text-[13px] leading-relaxed",
                    StreamedText {
                        text,
                        is_streaming: is_thinking,
                        is_active,
                        word_ms: WORD_MS,
                    }
                }
            }
        }
    }
}
