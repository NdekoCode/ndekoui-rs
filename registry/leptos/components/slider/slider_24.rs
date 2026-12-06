use leptos::prelude::*;
use ndekoui_leptos::Orientation;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const INITIAL_DIFFICULTIES: [f64; 2] = [2.0, 7.0];
const MAX_DIFFICULTY: f64 = 10.0;

const VALUE_BUBBLE: &str = concat!(
    "pointer-events-none absolute start-full top-1/2 ms-2.5 -translate-y-1/2 origin-left whitespace-nowrap ",
    "rounded-lg px-2 py-1 text-xs font-medium tabular-nums text-popover-foreground ",
    "[--bubble-top:var(--popover)] [--bubble-bottom:color-mix(in_oklab,var(--popover),var(--primary)_9%)] ",
    "bg-linear-to-b from-(--bubble-top) to-(--bubble-bottom) hairline-ring ring-border shadow-md shadow-black/6 ",
    "scale-95 opacity-0 transition-[opacity,scale] duration-150 ease-(--ease-out-strong) ",
    "group-data-dragging/thumb:scale-100 group-data-dragging/thumb:opacity-100 ",
    "group-has-focus-visible/thumb:scale-100 group-has-focus-visible/thumb:opacity-100",
);

/// The difficulty of the thumb at `index`, as text.
fn difficulty_text_at(difficulties: &[f64], index: usize) -> String {
    let found = difficulties.get(index);
    let difficulty = found.copied().unwrap_or_default();
    difficulty.to_string()
}

fn thumb_labels() -> Vec<String> {
    vec![
        "Lowest difficulty".to_string(),
        "Highest difficulty".to_string(),
    ]
}

/// A vertical range whose thumbs show their value in a bubble while they
/// are dragged or focused.
#[component]
pub fn Slider24() -> impl IntoView {
    let difficulties = RwSignal::new(INITIAL_DIFFICULTIES.to_vec());
    let value = Signal::derive(move || difficulties.get());
    let change_difficulties =
        move |next_difficulties: Vec<f64>| difficulties.set(next_difficulties);
    let render_difficulty = move |index: usize| {
        let difficulty = move || difficulties.with(|values| difficulty_text_at(values, index));
        view! {
            <span class=VALUE_BUBBLE aria-hidden="true">
                {difficulty}
            </span>
        }
        .into_any()
    };
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Label>"Difficulty range"</Label>
            <div class="flex h-40 justify-center">
                <Slider
                    value=value
                    on_value_change=change_difficulties
                    max=MAX_DIFFICULTY
                    orientation=Orientation::Vertical
                    thumb_labels=thumb_labels()
                    thumb_content=render_difficulty
                />
            </div>
        </div>
    }
}
