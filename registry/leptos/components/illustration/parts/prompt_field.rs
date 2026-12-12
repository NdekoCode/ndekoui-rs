use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ArrowUpIcon;

use crate::components::lib::demonstration::pressed_solid_of;

const FIELD_CLASS: &str = "bg-card hairline-ring ring-border flex h-10 items-center gap-2 rounded-xl ps-3.5 pe-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.05)]";

const LINE_CLASS: &str = "min-w-0 flex-1 truncate text-[13px] leading-5 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) data-[sent=true]:-translate-y-2 data-[sent=true]:opacity-0";

const SEND_CLASS: &str = "bg-primary text-primary-foreground flex size-7 shrink-0 items-center justify-center rounded-full transition-[scale,background-color] duration-150 ease-(--ease-out-strong)";

/// The drawing of a prompt field for a scene: a line that a script types,
/// and a send key it presses.
#[component]
pub fn PromptField(
    #[prop(into)] typed: Signal<String>,
    /// Shows the caret after the text.
    #[prop(into)]
    is_typing: Signal<bool>,
    /// Holds the send key down.
    #[prop(into)]
    is_sending: Signal<bool>,
    /// The line leaves upwards, as a request that has just been sent.
    #[prop(into, optional)]
    is_sent: Signal<bool>,
    /// A new key starts the next line in place, so it does not come back
    /// down the way the last one left.
    #[prop(into, optional)]
    line_key: Signal<usize>,
) -> impl IntoView {
    let send_class = move || {
        let pressed = pressed_solid_of(is_sending.get());
        cn(&[SEND_CLASS, pressed])
    };
    // A keyed list of one: a new key mounts a new line, as React mounts a
    // new element for a new `key`, where a closure would patch the old one.
    let line = move |_key: usize| {
        let sent = move || is_sent.get().to_string();
        let caret = move || {
            let typing = is_typing.get();
            typing.then(|| view! { <span class="bg-foreground ms-px inline-block h-4 w-px align-text-bottom"></span> })
        };
        view! {
            <p data-sent=sent class=LINE_CLASS>
                {move || typed.get()}
                {caret}
            </p>
        }
    };
    view! {
        <div class=FIELD_CLASS>
            <For each=move || [line_key.get()] key=|key| *key children=line />
            <span class=send_class>
                <ArrowUpIcon class="size-4" />
            </span>
        </div>
    }
}
