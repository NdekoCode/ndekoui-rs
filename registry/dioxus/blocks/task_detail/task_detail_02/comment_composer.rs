use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::textarea::Textarea;

use super::detail_model::current_user;
use super::task_glyphs::PersonAvatar;

fn is_send_key(event: &KeyboardEvent) -> bool {
    let modifiers = event.modifiers();
    let is_command = modifiers.meta() || modifiers.ctrl();
    let is_enter = event.key() == Key::Enter;
    is_command && is_enter
}

fn trimmed_of(text: &str) -> String {
    let trimmed = text.trim();
    trimmed.to_string()
}

/// Takes the focus off the field that has it.
fn blur_field() {
    document::eval("document.activeElement?.blur()");
}

/// The comment field pinned under the feed; Cmd or Ctrl and Enter sends,
/// Escape leaves the field without closing the drawer.
#[component]
pub fn CommentComposer(on_submit: EventHandler<String>, class: &'static str) -> Element {
    let form_class = cn(&["flex items-start gap-2.5", class]);
    let mut body = use_signal(String::new);
    let me = current_user();
    let trimmed = trimmed_of(&body.read());
    let can_send = !trimmed.is_empty();
    let mut submit = move || {
        let text = trimmed_of(&body.peek());
        if text.is_empty() {
            return;
        }
        on_submit.call(text);
        body.set(String::new());
    };
    let handle_submit = move |event: FormEvent| {
        event.prevent_default();
        submit();
    };
    let handle_key_down = move |event: KeyboardEvent| {
        if event.key() == Key::Escape {
            event.stop_propagation();
            blur_field();
            return;
        }
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        submit();
    };
    let label = format!("Comment as {}", me.name);
    rsx! {
        form { onsubmit: handle_submit, class: form_class,
            PersonAvatar { person: me, class: "mt-1 size-7 text-[10px]" }
            div { class: "relative min-w-0 flex-1",
                Textarea {
                    value: body(),
                    on_value_change: move |text: String| body.set(text),
                    onkeydown: handle_key_down,
                    rows: "1",
                    aria_label: label,
                    placeholder: "Leave a comment",
                    class: "min-h-9 py-2 pe-24",
                }
                Button {
                    r#type: "submit",
                    size: ButtonSize::Sm,
                    disabled: !can_send,
                    class: "absolute end-1 bottom-1",
                    "Comment"
                }
            }
        }
    }
}
