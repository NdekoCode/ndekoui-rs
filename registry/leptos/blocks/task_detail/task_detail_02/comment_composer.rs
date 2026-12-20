use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::cn;

use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::textarea::Textarea;

use super::detail_model::current_user;
use super::task_glyphs::PersonAvatar;

fn is_send_key(event: &ev::KeyboardEvent) -> bool {
    let is_command = event.meta_key() || event.ctrl_key();
    let is_enter = event.key() == "Enter";
    is_command && is_enter
}

/// Lets go of the field the key was typed in.
fn blur_target(event: &ev::KeyboardEvent) {
    let Some(target) = event.current_target() else {
        return;
    };
    let Ok(field) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = field.blur();
}

/// The comment field pinned under the feed; Cmd or Ctrl and Enter sends,
/// Escape leaves the field without closing the drawer.
#[component]
pub fn CommentComposer(on_submit: Callback<String>, class: &'static str) -> impl IntoView {
    let form_class = cn(&["flex items-start gap-2.5", class]);
    let body = RwSignal::new(String::new());
    let me = current_user();
    let trimmed = Memo::new(move |_| body.with(|text| text.trim().to_string()));
    let cannot_send = Signal::derive(move || trimmed.with(|text| text.is_empty()));
    let submit = move || {
        let text = trimmed.get_untracked();
        if text.is_empty() {
            return;
        }
        on_submit.run(text);
        body.set(String::new());
    };
    let handle_submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        submit();
    };
    let handle_key_down = move |event: ev::KeyboardEvent| {
        if event.key() == "Escape" {
            event.stop_propagation();
            blur_target(&event);
            return;
        }
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        submit();
    };
    let label = format!("Comment as {}", me.name);
    view! {
        <form on:submit=handle_submit class=form_class>
            <PersonAvatar person=me class="mt-1 size-7 text-[10px]" />
            <div class="relative min-w-0 flex-1">
                <Textarea
                    value=body
                    on_value_change=move |text: String| body.set(text)
                    on:keydown=handle_key_down
                    attr:rows="1"
                    attr:aria-label=label
                    attr:placeholder="Leave a comment"
                    class="min-h-9 py-2 pe-24"
                />
                <Button
                    r#type="submit"
                    size=ButtonSize::Sm
                    disabled=cannot_send
                    class="absolute end-1 bottom-1"
                >
                    "Comment"
                </Button>
            </div>
        </form>
    }
}
