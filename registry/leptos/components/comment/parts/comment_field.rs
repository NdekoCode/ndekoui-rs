use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::cn;

use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::textarea::Textarea;

use super::comment_parts::PersonAvatar;
use super::people::current_user;

fn is_send_key(event: &ev::KeyboardEvent) -> bool {
    let is_command = event.meta_key() || event.ctrl_key();
    let is_enter = event.key() == "Enter";
    is_command && is_enter
}

/// Focuses the field inside `wrapper`, as React's `autoFocus` does on mount.
fn focus_field(wrapper: &HtmlElement) {
    let Ok(Some(field)) = wrapper.query_selector("textarea") else {
        return;
    };
    let Ok(field) = field.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = field.focus();
}

fn blur_target(event: &ev::KeyboardEvent) {
    let Some(target) = event.current_target() else {
        return;
    };
    let Ok(field) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = field.blur();
}

/// A comment field that grows with its text; Cmd or Ctrl and Enter sends,
/// Escape leaves.
#[component]
pub fn CommentField(
    placeholder: &'static str,
    #[prop(default = "Comment")] submit_label: &'static str,
    #[prop(into)] on_submit: Callback<String>,
    #[prop(optional, into)] on_cancel: Option<Callback<()>>,
    #[prop(optional)] auto_focus: bool,
    #[prop(optional)] class: &'static str,
) -> impl IntoView {
    let body = RwSignal::new(String::new());
    let me = current_user();
    let trimmed = Signal::derive(move || body.with(|text| text.trim().to_string()));
    let can_send = Signal::derive(move || trimmed.with(|text| !text.is_empty()));
    let cannot_send = Signal::derive(move || !can_send.get());
    let wrapper = NodeRef::<Div>::new();
    Effect::new(move |_| {
        if !auto_focus {
            return;
        }
        if let Some(element) = wrapper.get() {
            focus_field(&element);
        }
    });
    let submit = move || {
        if !can_send.get_untracked() {
            return;
        }
        on_submit.run(trimmed.get_untracked());
        body.set(String::new());
    };
    let handle_submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        submit();
    };
    let handle_key_down = move |event: ev::KeyboardEvent| {
        if is_send_key(&event) {
            event.prevent_default();
            submit();
            return;
        }
        if event.key() != "Escape" {
            return;
        }
        event.stop_propagation();
        if let Some(on_cancel) = on_cancel {
            on_cancel.run(());
            return;
        }
        blur_target(&event);
    };
    let classes = cn(&["flex items-start gap-3", class]);
    view! {
        <form on:submit=handle_submit class=classes>
            <PersonAvatar person=me class="mt-1" />
            <div class="relative min-w-0 flex-1" node_ref=wrapper>
                <Textarea
                    value=body
                    on_value_change=move |text: String| body.set(text)
                    on:keydown=handle_key_down
                    attr:rows=1
                    attr:aria-label=placeholder
                    attr:placeholder=placeholder
                    class="min-h-9 py-2 pe-24"
                />
                <Button
                    r#type="submit"
                    size=ButtonSize::Sm
                    disabled=cannot_send
                    class="absolute end-1 bottom-1"
                >
                    {submit_label}
                </Button>
            </div>
        </form>
    }
}
