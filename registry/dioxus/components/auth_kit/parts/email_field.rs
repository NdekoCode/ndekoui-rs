use std::rc::Rc;

use dioxus::prelude::*;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

fn focus_node(node: Rc<MountedData>) {
    spawn(async move {
        let _ = node.set_focus(true).await;
    });
}

#[component]
pub fn EmailField(
    #[props(into)] label: String,
    value: String,
    error: Option<String>,
    #[props(default)] read_only: bool,
    #[props(default)] auto_focus: bool,
    on_value_change: EventHandler<String>,
) -> Element {
    let has_error = error.is_some();
    let mount_input = move |event: MountedEvent| {
        if auto_focus {
            focus_node(event.data());
        }
    };
    rsx! {
        Field { invalid: has_error, class: "gap-0",
            FieldLabel { class: "mb-1.5", "{label}" }
            Input {
                r#type: "email",
                inputmode: "email",
                autocomplete: "email",
                placeholder: "name@company.com",
                readonly: read_only,
                value,
                on_value_change: move |text: String| on_value_change.call(text),
                onmounted: mount_input,
            }
            ErrorPresence { error }
        }
    }
}
