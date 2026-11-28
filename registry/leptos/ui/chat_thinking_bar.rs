// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronRightIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_loader::TextLoader;

const THINKING_BAR: &str = "flex w-full items-center justify-between gap-3";
const LABEL_BUTTON: &str = "group/thinking focus-visible:ring-ring/25 -ms-1 inline-flex cursor-pointer items-center gap-0.5 rounded-md px-1 outline-none focus-visible:ring-[3px]";
const CHEVRON: &str =
    "text-muted-foreground group-hover/thinking:text-foreground size-3.5 transition-colors";

/// A breathing word while the assistant thinks, with a button that stops
/// the thinking when `on_stop` is given.
#[component]
pub fn ThinkingBar(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// The word, `Thinking` by default.
    #[prop(into, default = "Thinking".into())]
    text: Signal<String>,
    /// Lets the reader cut the thinking short and get the answer now.
    #[prop(into, optional)]
    on_stop: Option<Callback<()>>,
    #[prop(into, default = "Answer now".into())] stop_label: Signal<String>,
    /// Makes the label a button, for example to open the reasoning.
    #[prop(into, optional)]
    on_click: Option<Callback<()>>,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[THINKING_BAR, &caller_classes])
    };
    let label = match on_click {
        Some(on_click) => {
            let click = move |_| on_click.run(());
            view! {
                <button type="button" on:click=click class=LABEL_BUTTON>
                    <TextLoader text=text />
                    <ChevronRightIcon class=CHEVRON />
                </button>
            }
            .into_any()
        }
        None => view! { <TextLoader text=text /> }.into_any(),
    };
    let stop = on_stop.map(|on_stop| {
        let stop = Callback::new(move |_: leptos::ev::MouseEvent| on_stop.run(()));
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on_click=stop
                class="text-muted-foreground"
            >
                {stop_label}
            </Button>
        }
    });

    view! {
        <div data-slot="thinking-bar" class=classes>
            {label}
            {stop}
        </div>
    }
}
