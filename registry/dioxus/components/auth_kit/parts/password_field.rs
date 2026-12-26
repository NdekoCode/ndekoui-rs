use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{EyeIcon, EyeOffIcon};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

fn input_type_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return "text";
    }
    "password"
}

fn reveal_label_of(is_revealed: bool) -> &'static str {
    if is_revealed {
        return "Hide password";
    }
    "Show password"
}

fn reveal_glyph_of(is_revealed: bool) -> Element {
    if is_revealed {
        return rsx! {
            EyeOffIcon {}
        };
    }
    rsx! {
        EyeIcon {}
    }
}

fn focus_node(node: Rc<MountedData>) {
    spawn(async move {
        let _ = node.set_focus(true).await;
    });
}

#[component]
pub fn PasswordField(
    #[props(into)] label: String,
    value: String,
    error: Option<String>,
    autocomplete: &'static str,
    #[props(default)] read_only: bool,
    #[props(default)] auto_focus: bool,
    aside: Option<Element>,
    on_value_change: EventHandler<String>,
    children: Element,
) -> Element {
    let mut is_revealed = use_signal(|| false);
    let revealed = is_revealed();
    let has_error = error.is_some();
    let mount_input = move |event: MountedEvent| {
        if auto_focus {
            focus_node(event.data());
        }
    };
    rsx! {
        Field { invalid: has_error, class: "gap-0",
            div { class: "mb-1.5 flex items-center justify-between gap-3",
                FieldLabel { "{label}" }
                {aside}
            }
            div { class: "relative",
                Input {
                    r#type: input_type_of(revealed),
                    autocomplete,
                    autocapitalize: "none",
                    "spellcheck": "false",
                    readonly: read_only,
                    value,
                    on_value_change: move |text: String| on_value_change.call(text),
                    onmounted: mount_input,
                    class: "pr-10",
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: reveal_label_of(revealed),
                    aria_pressed: "{revealed}",
                    onclick: move |_| is_revealed.toggle(),
                    class: "text-muted-foreground absolute top-1/2 right-0.5 -translate-y-1/2",
                    Swap { swap_key: revealed.to_string(), {reveal_glyph_of(revealed)} }
                }
            }
            ErrorPresence { error }
            {children}
        }
    }
}
