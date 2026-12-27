use leptos::prelude::*;
use ndekoui_leptos::icons::CheckIcon;

use crate::components::ui::chat_motion::Swap;

use super::data::{Step, Way, stage_index_of, stages_of};

const DOT_IDLE: &str = "bg-foreground/[0.04] text-muted-foreground flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-medium tabular-nums transition-colors duration-200";

const DOT_CURRENT: &str = "bg-primary text-primary-foreground flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-medium tabular-nums transition-colors duration-200";

const DOT_PAST: &str = "bg-success/10 text-success-foreground flex size-6 shrink-0 items-center justify-center rounded-full text-xs font-medium tabular-nums transition-colors duration-200";

fn dot_class_of(index: usize, current: usize) -> &'static str {
    if index < current {
        return DOT_PAST;
    }
    if index == current {
        return DOT_CURRENT;
    }
    DOT_IDLE
}

fn label_class_of(index: usize, current: usize) -> &'static str {
    if index == current {
        return "text-foreground text-[13px] font-medium transition-colors duration-200";
    }
    "text-muted-foreground text-[13px] transition-colors duration-200"
}

fn current_mark_of(index: usize, current: usize) -> Option<&'static str> {
    (index == current).then_some("step")
}

fn short_line_of(current: usize, stages: &[&'static str]) -> String {
    let count = stages.len();
    let Some(label) = stages.get(current) else {
        return "All done".to_string();
    };
    let position = current + 1;
    format!("Step {position} of {count}, {label}")
}

fn stage_row(index: usize, label: &'static str, current: Memo<usize>) -> impl IntoView {
    let glyph_key = Signal::derive(move || (index < current.get()).to_string());
    let glyph = move || {
        if index < current.get() {
            return view! { <CheckIcon class="size-3.5" /> }.into_any();
        }
        (index + 1).to_string().into_any()
    };
    view! {
        <li
            aria-current=move || current_mark_of(index, current.get())
            class="flex items-center gap-3"
        >
            <span aria-hidden="true" class=move || dot_class_of(index, current.get())>
                <Swap swap_key=glyph_key>{glyph}</Swap>
            </span>
            <span class=move || label_class_of(index, current.get())>{label}</span>
        </li>
    }
}

#[component]
pub fn StageRail(step: RwSignal<Step>, way: RwSignal<Way>) -> impl IntoView {
    let current = Memo::new(move |_| stage_index_of(step.get(), way.get()));
    let short_line = move || short_line_of(current.get(), stages_of(way.get()));
    let rows = move || {
        let stages = stages_of(way.get()).iter().copied().enumerate();
        let rows = stages.map(|(index, label)| stage_row(index, label, current));
        rows.collect_view()
    };
    view! {
        <p class="text-muted-foreground text-xs tabular-nums lg:hidden">{short_line}</p>
        <ol aria-label="Setup progress" class="hidden flex-col gap-5 lg:flex">
            {rows}
        </ol>
    }
}
