use dioxus::prelude::*;
use ndekoui_dioxus::icons::{KeyIcon, LogOutIcon, PlusIcon, Trash2Icon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;

use super::data::{Step, passkey_line_of};
use super::parts::StepTitle;
use super::session::Session;

const ROW: &str = "flex items-center gap-3 py-2.5 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-1.5 starting:opacity-0 motion-reduce:starting:translate-y-0";

#[component]
pub fn HomeStep(session: Session) -> Element {
    let name = session.name.cloned();
    let passkeys = session.passkeys.cloned();
    let count = passkeys.len();
    let problem = session.prompt_error.cloned();
    rsx! {
        span { class: "mx-auto",
            Avatar { seed: name.clone(), class: "size-14" }
        }
        StepTitle { title: name, takes_focus: true, class: "items-center text-center",
            span { aria_live: "polite", {passkey_line_of(count)} }
        }
        if let Some(problem) = problem {
            p { role: "alert", class: "bg-destructive/10 text-destructive-ink rounded-lg px-3 py-2 text-[13px]", "{problem}" }
        }
        if passkeys.is_empty() {
            EmptyState {
                title: "No passkeys yet",
                description: "Add one to sign in without typing.",
            }
        } else {
            ul { aria_label: "Passkeys", class: "hairline-divide-y divide-border",
                for passkey in passkeys {
                    li { key: "{passkey.id}", class: ROW,
                        span { "aria-hidden": "true", class: "keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg",
                            KeyIcon { class: "size-4" }
                        }
                        div { class: "min-w-0 flex-1",
                            p { class: "truncate text-[13px] font-medium", "{passkey.device}" }
                            p { class: "text-muted-foreground text-xs", "{passkey.added}" }
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            aria_label: "Remove {passkey.device}",
                            onclick: move |_| session.remove_passkey(passkey.id),
                            Trash2Icon {}
                        }
                    }
                }
            }
        }
        div { class: "flex flex-col gap-2",
            Button {
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| session.open_prompt(),
                PlusIcon {}
                "Add a passkey"
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Lg,
                class: "w-full",
                onclick: move |_| session.go_to(Step::Start),
                LogOutIcon {}
                "Sign out"
            }
        }
    }
}
