use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowUpIcon;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize};

const SHELL: &str = "bg-card hairline-ring ring-foreground/12 has-[textarea:focus-visible]:ring-ring/25 dark:bg-foreground/[0.04] dark:ring-foreground/15 flex items-end gap-2 rounded-2xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[box-shadow] duration-150 has-[textarea:focus-visible]:ring-[3px]";

const TEXTAREA: &str = "placeholder:text-muted-foreground/75 field-sizing-content max-h-[6lh] min-h-8 flex-1 resize-none bg-transparent px-1.5 py-1.5 text-base leading-normal outline-none md:text-[13px]";

fn is_send_key(event: &ev::KeyboardEvent) -> bool {
    let is_enter = event.key() == "Enter";
    let is_new_line = event.shift_key();
    let is_composing = event.is_composing();
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

/// Where the person types the question, sending on Enter while the field
/// can send.
#[component]
pub fn Composer(
    #[prop(into)] draft: Signal<String>,
    #[prop(into)] placeholder: Signal<String>,
    #[prop(into)] can_send: Signal<bool>,
    #[prop(into)] is_send_pressed: Signal<bool>,
    #[prop(into)] on_draft_change: Callback<String>,
    #[prop(into)] on_send: Callback<()>,
) -> impl IntoView {
    let send_class = Signal::derive(move || {
        let is_pressed = is_send_pressed.get();
        pressed_solid_of(is_pressed).to_string()
    });
    let is_disabled = Signal::derive(move || !can_send.get());
    let handle_keys = move |event: ev::KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        if can_send.get_untracked() {
            on_send.run(());
        }
    };
    let change = move |event: ev::Event| {
        let text = event_target_value(&event);
        on_draft_change.run(text);
    };
    view! {
        <div class=SHELL>
            <textarea
                prop:value=move || draft.get()
                rows="1"
                aria-label="Question for the researcher"
                placeholder=move || placeholder.get()
                on:input=change
                on:keydown=handle_keys
                class=TEXTAREA
            ></textarea>
            <Button
                r#type="button"
                size=ButtonSize::Icon
                attr:aria-label="Send the question"
                disabled=is_disabled
                on_click=move |_| on_send.run(())
                class=send_class
            >
                <ArrowUpIcon />
            </Button>
        </div>
    }
}
