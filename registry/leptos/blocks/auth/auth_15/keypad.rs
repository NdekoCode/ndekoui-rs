use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowLeftIcon;

use super::data::{CODE_LENGTH, DELETE_KEY, KEYS, typed_key_of};

const KEY: &str = "hover:bg-foreground/[0.05] active:bg-foreground/[0.09] focus-visible:ring-ring/25 flex h-12 cursor-pointer items-center justify-center rounded-full text-lg font-medium tabular-nums outline-none transition-[background-color,scale] duration-150 select-none focus-visible:ring-[3px] active:scale-[0.95] disabled:pointer-events-none disabled:opacity-40 motion-reduce:active:scale-100";

fn slot_class_of(index: usize, count: usize, has_error: bool) -> &'static str {
    if has_error {
        return "bg-destructive/10 text-destructive-ink flex h-13 w-12 items-center justify-center rounded-md text-xl font-semibold tabular-nums transition-colors duration-150";
    }
    if index == count {
        return "bg-card hairline-ring ring-primary/60 flex h-13 w-12 items-center justify-center rounded-md text-xl font-semibold tabular-nums transition-colors duration-150";
    }
    "bg-foreground/[0.05] flex h-13 w-12 items-center justify-center rounded-md text-xl font-semibold tabular-nums transition-colors duration-150"
}

#[component]
pub fn CodeSlots(code: RwSignal<String>, #[prop(into)] has_error: Signal<bool>) -> impl IntoView {
    let count = Signal::derive(move || code.with(String::len));
    let slots = (0..CODE_LENGTH).map(|index| {
        let digit = move || code.with(|code| code.chars().nth(index));
        view! {
            <span class=move || slot_class_of(index, count.get(), has_error.get())>{digit}</span>
        }
    });
    view! {
        <div aria-hidden="true" class="flex justify-center gap-2.5">
            {slots.collect_view()}
        </div>
        <p aria-live="polite" class="sr-only">
            {move || format!("{} of {CODE_LENGTH} digits typed", count.get())}
        </p>
    }
}

fn key_view(
    name: &'static str,
    is_locked: Signal<bool>,
    on_key: Callback<&'static str>,
) -> AnyView {
    if name.is_empty() {
        return view! { <span></span> }.into_any();
    }
    if name == DELETE_KEY {
        return view! {
            <button
                type="button"
                aria-label="Delete the last digit"
                disabled=move || is_locked.get()
                on:click=move |_| on_key.run(name)
                class=KEY
            >
                <ArrowLeftIcon class="size-5" />
            </button>
        }
        .into_any();
    }
    view! {
        <button
            type="button"
            disabled=move || is_locked.get()
            on:click=move |_| on_key.run(name)
            class=KEY
        >
            {name}
        </button>
    }
    .into_any()
}

#[component]
pub fn Keypad(
    #[prop(into)] is_locked: Signal<bool>,
    #[prop(into)] on_key: Callback<&'static str>,
) -> impl IntoView {
    let type_key = move |event: ev::KeyboardEvent| {
        if is_locked.get_untracked() {
            return;
        }
        if let Some(key) = typed_key_of(&event.key()) {
            on_key.run(key);
        }
    };
    let keys = KEYS.map(|name| key_view(name, is_locked, on_key));
    view! {
        <div
            role="group"
            aria-label="Keypad"
            on:keydown=type_key
            class="grid grid-cols-3 gap-1"
        >
            {keys.collect_view()}
        </div>
    }
}
