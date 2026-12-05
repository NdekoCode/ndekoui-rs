use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::GoogleBrandIcon;
use ndekoui_dioxus::use_id;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;

const BRAND_STYLE: &str = "--gem:var(--primary)";

const LINK: &str = concat!(
    "text-primary-ink rounded-sm font-medium underline-offset-4 hover:underline ",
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

/// Name, email and password, with Google as the other way in.
#[component]
pub fn Dialog13() -> Element {
    let id = use_id();
    let name_id = format!("{id}-name");
    let email_id = format!("{id}-email");
    let password_id = format!("{id}-password");
    let class = cn(&[&button_variants(
        ButtonVariant::Outline,
        ButtonSize::Default,
    )]);
    rsx! {
        Dialog {
            DialogTrigger { class, "Sign up" }
            DialogContent { class: "max-w-md",
                div { class: "flex flex-col items-center gap-4",
                    AcmeMark {
                    }
                    DialogHeader { class: "px-8 text-center",
                        DialogTitle { "Create your Acme account" }
                        DialogDescription { "We only need a few details to get you started." }
                    }
                }
                form { class: "flex flex-col gap-5",
                    div { class: "flex flex-col gap-4",
                        div { class: "grid gap-2",
                            Label { r#for: "{name_id}", "Full name" }
                            Input {
                                id: "{name_id}",
                                autocomplete: "name",
                                placeholder: "Amara Okafor",
                                required: true,
                            }
                        }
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
                                autocomplete: "new-password",
                                placeholder: "At least 8 characters",
                                required: true,
                            }
                        }
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Lg,
                        class: "w-full",
                        "Create account"
                    }
                }
                div { class: OR_DIVIDER, "or" }
                Button { variant: ButtonVariant::Outline, size: ButtonSize::Lg,
                    GoogleBrandIcon {
                    }
                    "Continue with Google"
                }
                p { class: "text-muted-foreground text-center text-xs",
                    "By signing up you agree to our"
                    {" "}
                    a { href: "#", class: LINK, "Terms" }
                    "."
                }
            }
        }
    }
}
