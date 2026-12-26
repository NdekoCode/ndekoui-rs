pub mod data;
pub mod parts;
pub mod place_card;
pub mod rules;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::SendIcon;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::auth_card::{StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::wash::{Wash, WashShape};

use self::data::{JOIN_MS, PRODUCT_NAME};
use self::parts::{BrandLine, TextField, focus_problem, focus_title, use_delay};
use self::place_card::PlaceCard;
use self::rules::email_problem_of;

const FORM: &str = "form";

const JOINED: &str = "joined";

fn title_of(is_joined: bool) -> &'static str {
    if is_joined {
        return "You are on the list";
    }
    "Folded letters, sent the slow way"
}

fn line_of(is_joined: bool) -> &'static str {
    if is_joined {
        return "We write once, on the day your turn comes. Bring friends along to get there sooner.";
    }
    "Paperkite prints and posts the letters you type. We open to a few people at a time."
}

#[component]
pub fn Auth12() -> Element {
    let mut step = use_signal(|| FORM);
    let mut is_joining = use_signal(|| false);
    let mut email = use_signal(String::new);
    let mut email_error = use_signal(|| None::<String>);

    use_delay(is_joining, JOIN_MS, move || {
        is_joining.set(false);
        step.set(JOINED);
        focus_title();
    });

    let join = move |event: FormEvent| {
        event.prevent_default();
        if is_joining() {
            return;
        }
        let problem = email_problem_of(&email.peek());
        let has_problem = problem.is_some();
        email_error.set(problem);
        if has_problem {
            focus_problem();
            return;
        }
        is_joining.set(true);
    };

    let leave = move |_| {
        email.set(String::new());
        step.set(FORM);
        focus_title();
    };

    let is_joined = step() == JOINED;
    let own_email = email.read().trim().to_lowercase();

    rsx! {
        div {
            "data-auth-page": "true",
            class: "bg-background text-foreground relative isolate flex min-h-dvh w-full flex-col px-4 py-6 sm:px-8",
            Wash { shape: WashShape::Top }
            header { class: "flex justify-center",
                BrandLine { name: PRODUCT_NAME,
                    SendIcon { class: "size-4" }
                }
            }
            main { class: "mx-auto flex w-full max-w-md flex-1 flex-col justify-center gap-8 py-12",
                div { aria_live: "polite", class: "flex flex-col gap-3 text-center",
                    h1 { tabindex: "-1", class: "text-2xl font-semibold text-balance outline-none sm:text-3xl", {title_of(is_joined)} }
                    p { class: "text-muted-foreground text-sm text-pretty", {line_of(is_joined)} }
                }
                AnimatedSize { content_class: "relative",
                    StepSwap { step_key: step(),
                        if is_joined {
                            PlaceCard { email: own_email.clone() }
                            div { class: "text-muted-foreground flex flex-wrap items-center justify-center gap-x-1 text-xs",
                                span { class: "max-w-full truncate", "Joined as {own_email}." }
                                Button {
                                    variant: ButtonVariant::Link,
                                    class: "h-auto px-0 text-xs",
                                    onclick: leave,
                                    "Leave the list"
                                }
                            }
                        } else {
                            form { novalidate: true, onsubmit: join, class: "flex flex-col gap-4",
                                TextField {
                                    label: "Email",
                                    kind: "email",
                                    autocomplete: "email",
                                    placeholder: "name@company.com",
                                    value: email,
                                    error: email_error,
                                    read_only: is_joining(),
                                }
                                SubmitButton {
                                    label: "Join the waitlist",
                                    working_label: "Saving your place",
                                    is_working: is_joining(),
                                }
                                p { class: "text-muted-foreground text-center text-xs",
                                    "One email when it is your turn, nothing else."
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
