#![allow(dead_code, reason = "a page uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, CircleIcon, EyeIcon, EyeOffIcon};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::parts::focus_node;
use super::rules::rules_of;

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

fn rule_class_of(is_met: bool) -> &'static str {
    if is_met {
        return "text-foreground flex items-center gap-2 transition-colors duration-150";
    }
    "text-muted-foreground flex items-center gap-2 transition-colors duration-150"
}

#[component]
pub fn PasswordField(
    #[props(default = "Password")] label: &'static str,
    mut value: Signal<String>,
    mut error: Signal<Option<String>>,
    #[props(default = "current-password")] autocomplete: &'static str,
    #[props(default)] read_only: bool,
    #[props(default)] takes_focus: bool,
    aside: Option<Element>,
) -> Element {
    let mut is_revealed = use_signal(|| false);
    let revealed = is_revealed();
    let has_error = error.read().is_some();
    let change = move |next: String| {
        value.set(next);
        error.set(None);
    };
    let mount_input = move |event: MountedEvent| {
        if takes_focus {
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
                    value: value(),
                    on_value_change: change,
                    onmounted: mount_input,
                    class: "pr-10",
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: reveal_label_of(revealed),
                    onclick: move |_| is_revealed.toggle(),
                    class: "text-muted-foreground absolute top-1/2 right-0.5 -translate-y-1/2",
                    Swap { swap_key: revealed.to_string(),
                        if revealed {
                            EyeOffIcon {}
                        } else {
                            EyeIcon {}
                        }
                    }
                }
            }
            ErrorPresence { error: error() }
        }
    }
}

#[component]
pub fn RuleList(password: Signal<String>) -> Element {
    let rules = rules_of(&password.read());
    let met_count = rules.iter().filter(|rule| rule.is_met).count();
    rsx! {
        ul { class: "grid gap-1.5 text-xs",
            for rule in rules {
                li { key: "{rule.label}", class: rule_class_of(rule.is_met),
                    Swap { swap_key: rule.is_met.to_string(), class: "size-4",
                        if rule.is_met {
                            CheckIcon { class: "text-success-foreground size-3.5" }
                        } else {
                            CircleIcon { class: "size-3.5 opacity-60" }
                        }
                    }
                    "{rule.label}"
                }
            }
        }
        span { aria_live: "polite", class: "sr-only", "{met_count} of {rules.len()} rules met" }
    }
}
