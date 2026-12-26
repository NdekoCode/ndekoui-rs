pub mod code_field;
pub mod code_sheet;
pub mod data;
pub mod parts;
pub mod setup_dialog;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FireIcon, KeyIcon, LockIcon, MailIcon, ShieldCheckIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::switch::Switch;

use self::data::{PERSON, PERSON_EMAIL, PRODUCT_NAME, RECOVERY_CODES, Stage};
use self::parts::BrandLine;
use self::setup_dialog::SetupDialog;

fn state_badge_of(is_on: bool) -> BadgeVariant {
    if is_on {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn state_label_of(is_on: bool) -> &'static str {
    if is_on {
        return "On";
    }
    "Off"
}

fn state_line_of(is_on: bool) -> &'static str {
    if is_on {
        return "We ask for a code from your app each time you sign in somewhere new.";
    }
    "Only your password protects this account. Add a code from your phone."
}

#[component]
fn SecurityRow(
    icon: Element,
    title: &'static str,
    line: String,
    badge: Option<Element>,
    children: Element,
) -> Element {
    rsx! {
        div { class: "flex flex-wrap items-center gap-x-4 gap-y-3 py-4",
            span { "aria-hidden": "true", class: "keycap-3d text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-lg",
                {icon}
            }
            div { class: "min-w-0 flex-1 basis-56",
                div { class: "flex items-center gap-2",
                    p { class: "text-[13px] font-medium", "{title}" }
                    {badge}
                }
                p { class: "text-muted-foreground text-xs text-pretty", "{line}" }
            }
            {children}
        }
    }
}

#[component]
pub fn Auth14() -> Element {
    let mut is_on = use_signal(|| false);
    let mut is_dialog_open = use_signal(|| false);
    let mut stage = use_signal(|| Stage::Scan);
    let mut is_turning_off = use_signal(|| false);
    let mut has_alerts = use_signal(|| true);

    let mut open_at = move |next: Stage| {
        stage.set(next);
        is_dialog_open.set(true);
    };

    let turn_off = move |_| {
        is_on.set(false);
        is_turning_off.set(false);
        toast::message("Two-step sign-in is off", ToastOptions::new());
    };

    let on = is_on();
    let code_count = RECOVERY_CODES.len();

    rsx! {
        div { class: "bg-sidebar text-foreground flex min-h-dvh w-full flex-col gap-8 px-4 py-6 sm:px-8",
            header { class: "mx-auto flex w-full max-w-2xl items-center justify-between gap-4",
                BrandLine { name: PRODUCT_NAME,
                    FireIcon { class: "size-4" }
                }
                div { class: "flex min-w-0 items-center gap-2.5",
                    div { class: "min-w-0 text-right max-sm:hidden",
                        p { class: "truncate text-[13px] font-medium", "{PERSON}" }
                        p { class: "text-muted-foreground truncate text-xs", "{PERSON_EMAIL}" }
                    }
                    Avatar { seed: PERSON }
                }
            }
            main { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
                div { class: "flex flex-col gap-1.5",
                    h1 { class: "text-2xl font-semibold sm:text-3xl", "Sign-in and security" }
                    p { class: "text-muted-foreground text-[13px]", "How you prove it is you." }
                }
                section { class: "bg-card hairline-ring ring-border hairline-divide-y divide-border rounded-xl px-5",
                    SecurityRow {
                        icon: rsx! {
                            LockIcon { class: "size-4" }
                        },
                        title: "Password",
                        line: "Last changed on 4 March",
                    }
                    div {
                        SecurityRow {
                            icon: rsx! {
                            ShieldCheckIcon { class: "size-4" }
                        },
                            title: "Two-step sign-in",
                            line: state_line_of(on),
                            badge: rsx! {
                                Swap { swap_key: on.to_string(),
                                    Badge { variant: state_badge_of(on), {state_label_of(on)} }
                                }
                            },
                            if on {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    onclick: move |_| is_turning_off.set(true),
                                    "Turn off"
                                }
                            } else {
                                Button { onclick: move |_| open_at(Stage::Scan), "Set up" }
                            }
                        }
                        Fold { open: on,
                            div { class: "bg-foreground/[0.035] mb-4 flex flex-wrap items-center gap-3 rounded-lg p-3",
                                KeyIcon { class: "text-muted-foreground size-4" }
                                p { class: "flex-1 text-[13px]", "{code_count} recovery codes left" }
                                Button {
                                    variant: ButtonVariant::Outline,
                                    onclick: move |_| open_at(Stage::Codes),
                                    "Show codes"
                                }
                            }
                        }
                    }
                    SecurityRow {
                        icon: rsx! {
                            MailIcon { class: "size-4" }
                        },
                        title: "Sign-in emails",
                        line: "We write to you when a new device signs in.",
                        Switch {
                            aria_label: "Sign-in emails",
                            checked: has_alerts(),
                            on_checked_change: move |next: bool| has_alerts.set(next),
                        }
                    }
                }
            }
            SetupDialog {
                is_open: is_dialog_open,
                stage,
                on_confirmed: move |_| is_on.set(true),
            }
            AlertDialog {
                open: is_turning_off(),
                on_open_change: move |next: bool| is_turning_off.set(next),
                AlertDialogContent {
                    AlertDialogHeader {
                        AlertDialogTitle { "Turn off two-step sign-in?" }
                        AlertDialogDescription {
                            "Your password alone will open this account, and your recovery codes stop working."
                        }
                    }
                    AlertDialogFooter {
                        AlertDialogCancel { "Keep it on" }
                        AlertDialogAction {
                            variant: ButtonVariant::Destructive,
                            onclick: turn_off,
                            "Turn off"
                        }
                    }
                }
            }
        }
    }
}
