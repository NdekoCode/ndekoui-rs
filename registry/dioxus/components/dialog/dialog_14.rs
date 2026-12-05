use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::GoogleBrandIcon;
use ndekoui_dioxus::use_id;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

const BRAND_STYLE: &str = "--gem:var(--primary)";

const LINK: &str = concat!(
    "text-primary-ink rounded-sm text-[13px] font-medium underline-offset-4 hover:underline ",
    "focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25",
);

const OR_DIVIDER: &str = "text-muted-foreground flex items-center gap-3 text-xs before:h-(--hairline) before:flex-1 before:bg-border after:h-(--hairline) after:flex-1 after:bg-border";

#[component]
fn AcmeMark() -> Element {
    rsx! {
        span {
            aria_hidden: "true",
            style: BRAND_STYLE,
            class: "gem-plate flex size-10 shrink-0 items-center justify-center rounded-xl",
            svg {
                "viewBox": "0 0 24 24",
                "fill": "none",
                "stroke": "currentColor",
                "stroke-width": "2.25",
                "stroke-linecap": "round",
                "stroke-linejoin": "round",
                class: "size-5",
                path { "d": "M12 4.5 20 19H4l8-14.5Z" }
                path { "d": "M8.75 14h6.5" }
            }
        }
    }
}

/// Email and password with remember me and a reset link.
#[component]
pub fn Dialog14() -> Element {
    let id = use_id();
    let email_id = format!("{id}-email");
    let password_id = format!("{id}-password");
    let remember_id = format!("{id}-remember");
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    rsx! {
        Dialog {
            DialogTrigger { class, "Sign in" }
            DialogContent { class: "max-w-md",
                div { class: "flex flex-col items-center gap-4",
                    AcmeMark {
                    }
                    DialogHeader { class: "px-8 text-center",
                        DialogTitle { "Welcome back" }
                        DialogDescription { "Sign in with the email and password of your Acme account." }
                    }
                }
                form { class: "flex flex-col gap-5",
                    div { class: "flex flex-col gap-4",
                        div { class: "grid gap-2",
                            Label { r#for: "{email_id}", "Email" }
                            Input {
                                id: "{email_id}",
                                r#type: "email",
                                autocomplete: "email",
                                placeholder: "amara@example.com",
                                required: true,
                            }
                        }
                        div { class: "grid gap-2",
                            Label { r#for: "{password_id}", "Password" }
                            Input {
                                id: "{password_id}",
                                r#type: "password",
                                autocomplete: "current-password",
                                placeholder: "Your password",
                                required: true,
                            }
                        }
                    }
                    div { class: "flex items-center justify-between gap-2",
                        div { class: "flex items-center gap-2",
                            Checkbox { id: "{remember_id}" }
                            Label {
                                r#for: "{remember_id}",
                                class: "text-muted-foreground font-normal",
                                "Remember me"
                            }
                        }
                        a { href: "#", class: LINK, "Forgot password?" }
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Lg,
                        class: "w-full",
                        "Sign in"
                    }
                }
                div { class: OR_DIVIDER, "or" }
                Button { variant: ButtonVariant::Outline, size: ButtonSize::Lg,
                    GoogleBrandIcon {
                    }
                    "Sign in with Google"
                }
            }
        }
    }
}
