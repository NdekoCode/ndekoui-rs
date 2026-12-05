pub mod command_row;
pub mod data;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowRightIcon, CodeIcon};

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::command_row::CommandRow;
use self::data::{CARD, DEFAULT_MANAGER, INSTALL_COMMANDS, PackageManagerId};

fn is_package_manager_id(value: PackageManagerId) -> bool {
    INSTALL_COMMANDS.iter().any(|entry| entry.id == value)
}

fn command_of(id: PackageManagerId) -> &'static str {
    let found = INSTALL_COMMANDS.iter().find(|entry| entry.id == id);
    let fallback = &INSTALL_COMMANDS[0];
    let entry = found.unwrap_or(fallback);
    entry.command
}

fn package_manager_id_from_text(text: &str) -> Option<PackageManagerId> {
    match text {
        "npm" => Some(PackageManagerId::Npm),
        "pnpm" => Some(PackageManagerId::Pnpm),
        "yarn" => Some(PackageManagerId::Yarn),
        "bun" => Some(PackageManagerId::Bun),
        _ => None,
    }
}

fn package_manager_id_text(package_manager_id: PackageManagerId) -> &'static str {
    match package_manager_id {
        PackageManagerId::Npm => "npm",
        PackageManagerId::Pnpm => "pnpm",
        PackageManagerId::Yarn => "yarn",
        PackageManagerId::Bun => "bun",
    }
}

/// A card with a package manager switch, the matching install command and a
/// copy button whose icon swaps to a check.
#[component]
pub fn Ctas02() -> Element {
    let mut manager: Signal<PackageManagerId> = use_signal(|| DEFAULT_MANAGER);
    let command = command_of(manager());
    let value = package_manager_id_text(manager());
    let change_manager = move |value: String| {
        if let Some(value) = package_manager_id_from_text(&value)
            && is_package_manager_id(value)
        {
            manager.set(value);
        }
    };
    rsx! {
        section { class: "px-4 py-12 sm:px-6 sm:py-16 lg:px-8",
            div { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] mx-auto grid max-w-4xl gap-8 rounded-xl p-6 shadow-[0_1px_2px_rgb(0_0_0/0.04)] sm:p-8 md:grid-cols-[minmax(0,1fr)_minmax(0,1.1fr)] md:items-center md:gap-10",
                div { class: "flex flex-col items-start gap-4",
                    span { class: "keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg",
                        CodeIcon {
                        }
                    }
                    div { class: "flex flex-col gap-2",
                        p { class: "text-primary-ink text-xs font-medium", "{CARD.eyebrow}" }
                        h2 { class: "text-xl font-semibold text-balance", "{CARD.title}" }
                        p { class: "text-muted-foreground text-sm text-pretty", "{CARD.description}" }
                    }
                }
                div { class: "flex min-w-0 flex-col gap-3",
                    Tabs { value: "{value}", on_value_change: change_manager,
                        TabsList {
                            variant: TabsListVariant::Segmented,
                            aria_label: "Package manager",
                            for entry in INSTALL_COMMANDS.iter() {
                                TabsTab {
                                    key: "{package_manager_id_text(entry.id)}",
                                    value: package_manager_id_text(entry.id),
                                    "{entry.label}"
                                }
                            }
                        }
                    }
                    CommandRow { command }
                    div { class: "flex flex-wrap gap-x-5 gap-y-1",
                        for link in CARD.links.iter() {
                            Button {
                                key: "{link.label}",
                                variant: ButtonVariant::Link,
                                class: "h-auto px-0",
                                href: "{link.href}",
                                "{link.label}"
                                ArrowRightIcon { class: "size-3.5" }
                            }
                        }
                    }
                }
            }
        }
    }
}
