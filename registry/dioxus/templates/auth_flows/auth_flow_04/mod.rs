pub mod audit_page;
pub mod choice_select;
pub mod console;
pub mod data;
pub mod domains_page;
pub mod keys_page;
pub mod members_page;
pub mod navigation;
pub mod panel;
pub mod parts;
pub mod password_field;
pub mod profile_page;
pub mod roles_page;
pub mod rules;
pub mod security_page;
pub mod sessions_page;
pub mod sso_page;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{LogOutIcon, MenuIcon};

use crate::components::ui::alert_dialog::{
    AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription,
    AlertDialogFooter, AlertDialogHeader, AlertDialogTitle,
};
use crate::components::ui::auth_card::{AuthCard, AuthHead, AuthMark, StepSwap};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::sheet::{Sheet, SheetContent, SheetSide, SheetTitle};

use self::audit_page::AuditPage;
use self::console::{Console, use_console};
use self::data::{ORGANISATION_NAME, Section};
use self::domains_page::DomainsPage;
use self::keys_page::KeysPage;
use self::members_page::MembersPage;
use self::navigation::Navigation;
use self::parts::StepTitle;
use self::profile_page::ProfilePage;
use self::roles_page::RolesPage;
use self::security_page::SecurityPage;
use self::sessions_page::SessionsPage;
use self::sso_page::SsoPage;

fn line_of(section: Section) -> &'static str {
    match section {
        Section::Profile => "How others see you in Mossbridge.",
        Section::Security => "How you prove it is you.",
        Section::Sessions => "Every device signed in to your account.",
        Section::Members => "Who belongs to the organisation, and what they are.",
        Section::Roles => "What each role can do.",
        Section::Domains => "Prove which web addresses are yours.",
        Section::SingleSignOn => "Let people sign in with your own provider.",
        Section::Keys => "Keys let your tools talk to Mossbridge.",
        Section::Audit => "Everything that changed, newest first.",
    }
}

#[component]
fn SignedOut(console: Console) -> Element {
    rsx! {
        main {
            "data-auth-page": "true",
            class: "bg-sidebar text-foreground flex min-h-dvh w-full items-center justify-center px-4 py-8",
            AuthCard {
                AuthHead {
                    title: "You are signed out",
                    mark: rsx! {
                        AuthMark { LogOutIcon {} }
                    },
                    "Your settings are saved."
                }
                Button {
                    size: ButtonSize::Lg,
                    class: "w-full",
                    onclick: move |_| console.sign_in(),
                    "Sign in again"
                }
            }
        }
    }
}

#[component]
fn ConfirmDialog(console: Console) -> Element {
    let mut is_asking = console.is_asking;
    let ask = console.ask.cloned();
    rsx! {
        AlertDialog {
            open: is_asking(),
            on_open_change: move |next: bool| is_asking.set(next),
            AlertDialogContent {
                AlertDialogHeader {
                    AlertDialogTitle { {ask.title()} }
                    AlertDialogDescription { {ask.line()} }
                }
                AlertDialogFooter {
                    AlertDialogCancel { "Cancel" }
                    AlertDialogAction {
                        variant: ButtonVariant::Destructive,
                        onclick: move |_| console.confirm(),
                        {ask.action()}
                    }
                }
            }
        }
    }
}

#[component]
pub fn AuthFlow04() -> Element {
    let console = use_console();
    let mut is_menu_open = console.is_menu_open;
    let section = console.section.cloned();
    let is_signed_in = console.is_signed_in.cloned();
    if !is_signed_in {
        return rsx! {
            SignedOut { console }
        };
    }
    let page = match section {
        Section::Profile => rsx! {
            ProfilePage { console }
        },
        Section::Security => rsx! {
            SecurityPage { console }
        },
        Section::Sessions => rsx! {
            SessionsPage { console }
        },
        Section::Members => rsx! {
            MembersPage { console }
        },
        Section::Roles => rsx! {
            RolesPage { console }
        },
        Section::Domains => rsx! {
            DomainsPage { console }
        },
        Section::SingleSignOn => rsx! {
            SsoPage { console }
        },
        Section::Keys => rsx! {
            KeysPage { console }
        },
        Section::Audit => rsx! {
            AuditPage { console }
        },
    };
    rsx! {
        div {
            "data-auth-page": "true",
            class: "bg-background text-foreground flex min-h-dvh w-full max-lg:flex-col",
            aside { class: "bg-sidebar sticky top-0 hidden h-dvh w-60 shrink-0 overflow-y-auto p-3 lg:block",
                Navigation { console }
            }
            header { class: "bg-sidebar flex items-center gap-2 px-3 py-2 lg:hidden",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: "Open the settings menu",
                    onclick: move |_| is_menu_open.set(true),
                    MenuIcon {}
                }
                p { class: "truncate text-sm font-semibold", "{ORGANISATION_NAME}" }
            }
            Sheet {
                open: is_menu_open(),
                on_open_change: move |next: bool| is_menu_open.set(next),
                SheetContent {
                    side: SheetSide::Left,
                    show_close_button: false,
                    class: "bg-sidebar w-72 gap-0 overflow-y-auto p-3",
                    SheetTitle { class: "sr-only", "Settings menu" }
                    Navigation { console }
                }
            }
            main { class: "min-w-0 flex-1 px-4 py-8 sm:px-8",
                div { class: "relative mx-auto w-full max-w-2xl",
                    StepSwap { step_key: section.key(),
                        StepTitle { title: section.label(), takes_focus: *console.has_moved.peek(),
                            {line_of(section)}
                        }
                        {page}
                    }
                }
            }
            ConfirmDialog { console }
        }
    }
}
