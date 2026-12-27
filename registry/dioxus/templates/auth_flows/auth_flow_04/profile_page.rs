use dioxus::prelude::*;
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::ui::auth_card::SubmitButton;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::console::Console;
use super::data::{Profile, WORK_MS};
use super::panel::Panel;
use super::parts::{TextField, focus_problem, use_delay};
use super::rules::{email_problem_of, required_problem_of};

#[component]
pub fn ProfilePage(console: Console) -> Element {
    let mut name = use_signal(|| console.profile.peek().name.clone());
    let mut email = use_signal(|| console.profile.peek().email.clone());
    let mut title = use_signal(|| console.profile.peek().title.clone());
    let mut name_error = use_signal(|| None::<String>);
    let mut email_error = use_signal(|| None::<String>);
    let mut title_error = use_signal(|| None::<String>);
    let mut is_saving = use_signal(|| false);

    let draft = use_memo(move || Profile {
        name: name.read().trim().to_string(),
        email: email.read().trim().to_string(),
        title: title.read().trim().to_string(),
    });
    let is_changed = *draft.read() != *console.profile.read();

    use_delay(is_saving, WORK_MS, move || {
        is_saving.set(false);
        let profile = draft.peek().clone();
        console.save_profile(profile);
        toast::success("Profile saved", ToastOptions::new());
    });

    let save = move |event: FormEvent| {
        event.prevent_default();
        let is_busy = *is_saving.peek();
        if is_busy || !is_changed {
            return;
        }
        let name_problem = required_problem_of(&name.peek(), "Enter your name");
        let email_problem = email_problem_of(&email.peek());
        let has_problem = name_problem.is_some() || email_problem.is_some();
        name_error.set(name_problem);
        email_error.set(email_problem);
        if has_problem {
            focus_problem();
            return;
        }
        is_saving.set(true);
    };

    let discard = move |_| {
        let saved = console.profile.peek().clone();
        name.set(saved.name);
        email.set(saved.email);
        title.set(saved.title);
        name_error.set(None);
        email_error.set(None);
        title_error.set(None);
    };

    rsx! {
        Panel {
            form { novalidate: true, onsubmit: save, class: "flex flex-col gap-5",
                div { class: "flex items-center gap-4",
                    Avatar { seed: draft.read().name.clone(), class: "size-14" }
                    p { class: "text-muted-foreground text-[13px] text-pretty",
                        "Your picture is drawn from your name."
                    }
                }
                div { class: "grid gap-4 sm:grid-cols-2",
                    TextField {
                        label: "Name",
                        autocomplete: "name",
                        value: name,
                        error: name_error,
                        read_only: is_saving(),
                    }
                    TextField {
                        label: "Job title",
                        autocomplete: "organization-title",
                        value: title,
                        error: title_error,
                        read_only: is_saving(),
                    }
                }
                TextField {
                    label: "Email",
                    kind: "email",
                    autocomplete: "email",
                    hint: "You sign in with this address.",
                    value: email,
                    error: email_error,
                    read_only: is_saving(),
                }
                div { class: "flex flex-wrap justify-end gap-2",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Lg,
                        disabled: !is_changed || is_saving(),
                        focusable_when_disabled: true,
                        onclick: discard,
                        "Discard"
                    }
                    SubmitButton {
                        label: "Save changes",
                        working_label: "Saving",
                        is_working: is_saving(),
                        disabled: !is_changed,
                        class: "w-auto",
                    }
                }
            }
        }
    }
}
