use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::textarea::Textarea;

use super::comment_parts::PersonAvatar;
use super::people::current_user;

fn is_send_key(event: &KeyboardEvent) -> bool {
    let modifiers = event.modifiers();
    let is_command = modifiers.meta() || modifiers.ctrl();
    let is_enter = event.key() == Key::Enter;
    is_command && is_enter
}

/// Moves the focus to the field that just mounted, as React's `autoFocus`
/// does.
fn focus_mounted(event: MountedEvent) {
    spawn(async move {
        let _ = event.set_focus(true).await;
    });
}

/// Takes the focus off the field that has it.
fn blur_field() {
    document::eval("document.activeElement?.blur()");
}

/// A comment field that grows with its text; Cmd or Ctrl and Enter sends,
/// Escape leaves.
#[component]
pub fn CommentField(
    placeholder: &'static str,
    #[props(default = "Comment")] submit_label: &'static str,
    on_submit: EventHandler<String>,
    on_cancel: Option<EventHandler<()>>,
    #[props(default)] auto_focus: bool,
    #[props(default)] class: &'static str,
) -> Element {
    let mut body = use_signal(String::new);
    let me = current_user();
    let trimmed = body.read().trim().to_string();
    let can_send = !trimmed.is_empty();
    let mut submit = move || {
        let trimmed = body.peek().trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        on_submit.call(trimmed);
        body.set(String::new());
    };
    let handle_submit = move |event: FormEvent| {
        event.prevent_default();
        submit();
    };
    let handle_key_down = move |event: KeyboardEvent| {
        if is_send_key(&event) {
            event.prevent_default();
            submit();
            return;
        }
        if event.key() != Key::Escape {
            return;
        }
        event.stop_propagation();
        if let Some(on_cancel) = on_cancel {
            on_cancel.call(());
            return;
        }
        blur_field();
    };
    let handle_mounted = move |event: MountedEvent| {
        if auto_focus {
            focus_mounted(event);
        }
    };
    let classes = cn(&["flex items-start gap-3", class]);
    rsx! {
        form { onsubmit: handle_submit, class: classes,
            PersonAvatar { person: me, class: "mt-1" }
            div { class: "relative min-w-0 flex-1",
                Textarea {
                    value: body(),
                    on_value_change: move |text: String| body.set(text),
                    onkeydown: handle_key_down,
                    onmounted: handle_mounted,
                    rows: "1",
                    aria_label: placeholder,
                    placeholder,
                    class: "min-h-9 py-2 pe-24",
                }
                Button {
                    r#type: "submit",
                    size: ButtonSize::Sm,
                    disabled: !can_send,
                    class: "absolute end-1 bottom-1",
                    "{submit_label}"
                }
            }
        }
    }
}
