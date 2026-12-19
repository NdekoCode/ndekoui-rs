use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::data::RESULT_COUNT;
use super::session::Phase;

const GENERATE: &str = "relative w-full overflow-hidden disabled:opacity-100 @md:w-64";

const FILL: &str = "bg-primary-foreground/25 absolute inset-0 origin-left transition-transform duration-500 ease-linear";

fn fill_of(phase: Phase, progress: u32) -> String {
    if phase != Phase::Generating {
        return String::from("transform:scaleX(0)");
    }
    let share = f64::from(progress) / 100.0;
    format!("transform:scaleX({share})")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LabelKey {
    Generate,
    Again,
    Generating,
}

impl LabelKey {
    fn key(self) -> &'static str {
        match self {
            Self::Generate => "generate",
            Self::Again => "again",
            Self::Generating => "generating",
        }
    }
}

fn label_key_of(phase: Phase) -> LabelKey {
    if phase == Phase::Generating {
        return LabelKey::Generating;
    }
    if phase == Phase::Done {
        return LabelKey::Again;
    }
    LabelKey::Generate
}

/// The button that generates the options, filling up while they are made,
/// and the way back to the start once they are there.
#[component]
pub fn GenerateBar(
    phase: Signal<Phase>,
    progress: Signal<u32>,
    pressed: Signal<Option<&'static str>>,
    on_generate: Callback<()>,
    on_start_over: Callback<()>,
) -> impl IntoView {
    let label_key = Memo::new(move |_| label_key_of(phase.get()));
    let swap_key = Signal::derive(move || label_key.get().key().to_string());
    let is_generating = Signal::derive(move || phase.get() == Phase::Generating);
    let is_done = move || phase.get() == Phase::Done;
    let fill = move || fill_of(phase.get(), progress.get());
    let classes = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("generate");
        cn(&[GENERATE, pressed_solid_of(is_pressed)])
    });
    let generate_line = format!("Generate {RESULT_COUNT} options");
    let label = move || match label_key.get() {
        LabelKey::Generate => generate_line.clone().into_any(),
        LabelKey::Again => "Generate again".into_any(),
        LabelKey::Generating => view! {
            <span>
                "Generating " <span class="tabular-nums">{move || progress.get()} "%"</span>
            </span>
        }
        .into_any(),
    };
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <Button
                r#type="button"
                size=ButtonSize::Lg
                disabled=is_generating
                focusable_when_disabled=true
                on_click=move |_: ev::MouseEvent| on_generate.run(())
                class=classes
            >
                <span aria-hidden="true" style=fill class=FILL></span>
                <Swap swap_key=swap_key class="relative">
                    {label.clone()}
                </Swap>
            </Button>
            <Show when=is_done>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Lg
                    on_click=move |_: ev::MouseEvent| on_start_over.run(())
                    class="text-muted-foreground"
                >
                    "Start over"
                </Button>
            </Show>
        </div>
    }
}
