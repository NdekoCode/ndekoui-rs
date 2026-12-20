use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{EventTarget, HtmlElement};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{SearchIcon, XIcon};

use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;

use super::motion_parts::Swap;

const TYPING_TARGETS: &str = r#"input, textarea, select, [contenteditable="true"]"#;

const CLEAR_BUTTON: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 inline-flex size-6 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px]";

fn is_typing_target(target: Option<EventTarget>) -> bool {
    let Some(target) = target else {
        return false;
    };
    let Ok(element) = target.dyn_into::<HtmlElement>() else {
        return false;
    };
    let closest = element.closest(TYPING_TARGETS);
    let found = closest.ok().flatten();
    found.is_some()
}

fn has_modifier(event: &ev::KeyboardEvent) -> bool {
    let is_command = event.meta_key() || event.ctrl_key();
    is_command || event.alt_key()
}

/// Whether `/` should move the focus to the field: a plain `/` typed
/// outside any field.
fn is_focus_shortcut(event: &ev::KeyboardEvent) -> bool {
    if event.key() != "/" {
        return false;
    }
    if has_modifier(event) {
        return false;
    }
    let is_typing = is_typing_target(event.target());
    !is_typing
}

fn focus_input(input_ref: NodeRef<html::Input>) {
    let Some(input) = input_ref.get_untracked() else {
        return;
    };
    let _ = input.focus();
}

fn blur_input(input_ref: NodeRef<html::Input>) {
    let Some(input) = input_ref.get_untracked() else {
        return;
    };
    let _ = input.blur();
}

fn clear_or_hint_of(has_value: bool, on_clear: Callback<()>) -> AnyView {
    if has_value {
        return view! {
            <button
                type="button"
                on:click=move |_| on_clear.run(())
                aria-label="Clear search"
                class=CLEAR_BUTTON
            >
                <XIcon class="size-3.5" />
            </button>
        }
        .into_any();
    }
    view! { <Kbd class="me-0.5">"/"</Kbd> }.into_any()
}

/// The search field; `/` anywhere on the page moves the focus to it.
#[component]
pub fn SearchField(
    #[prop(into)] value: Signal<String>,
    on_change: Callback<String>,
    placeholder: &'static str,
    class: &'static str,
) -> impl IntoView {
    let input_ref = NodeRef::<html::Input>::new();
    let has_value = Signal::derive(move || value.with(|text| !text.is_empty()));
    let swap_key = Signal::derive(move || has_value.get().to_string());
    // Effects never run on the server, which has no window to listen on.
    Effect::new(move |_| {
        let shortcut = window_event_listener(ev::keydown, move |event| {
            if !is_focus_shortcut(&event) {
                return;
            }
            event.prevent_default();
            focus_input(input_ref);
        });
        on_cleanup(move || shortcut.remove());
    });
    let handle_key_down = move |event: ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        if has_value.get_untracked() {
            on_change.run(String::new());
            return;
        }
        blur_input(input_ref);
    };
    let clear = Callback::new(move |()| {
        on_change.run(String::new());
        focus_input(input_ref);
    });
    let classes = cn(&["relative", class]);
    view! {
        <div class=classes>
            <SearchIcon class="text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" />
            <Input
                node_ref=input_ref
                attr:r#type="search"
                value=value
                on_value_change=on_change
                on:keydown=handle_key_down
                attr:placeholder=placeholder
                attr:aria-label=placeholder
                class="ps-8 pe-9"
            />
            <Swap swap_key=swap_key class="absolute end-1.5 top-1/2 -translate-y-1/2">
                {move || clear_or_hint_of(has_value.get(), clear)}
            </Swap>
        </div>
    }
}
