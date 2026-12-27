use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    Building2Icon, GlobeIcon, HistoryIcon, Icon, KeyIcon, LaptopIcon, LockIcon, LogInIcon,
    LogOutIcon, UserIcon, UserShieldIcon, UsersIcon,
};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::console::Console;
use super::data::{NAV_GROUPS, ORGANISATION_NAME, Section};
use super::parts::{BrandLine, glyph};

const LINK: &str = "text-muted-foreground hover:bg-foreground/[0.04] hover:text-foreground focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const LINK_CURRENT: &str = "bg-foreground/[0.07] text-foreground focus-visible:ring-ring/25 flex w-full cursor-pointer items-center gap-2.5 rounded-lg px-2.5 py-2 text-left text-[13px] font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px]";

fn icon_of(section: Section) -> Icon {
    match section {
        Section::Profile => UserIcon,
        Section::Security => LockIcon,
        Section::Sessions => LaptopIcon,
        Section::Members => UsersIcon,
        Section::Roles => UserShieldIcon,
        Section::Domains => GlobeIcon,
        Section::SingleSignOn => LogInIcon,
        Section::Keys => KeyIcon,
        Section::Audit => HistoryIcon,
    }
}

fn link_class_of(is_current: bool) -> &'static str {
    if is_current {
        return LINK_CURRENT;
    }
    LINK
}

fn current_mark_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("page")
}

#[component]
pub fn Navigation(console: Console) -> Element {
    let current = console.section.cloned();
    let profile = console.profile.cloned();
    rsx! {
        div { class: "flex h-full flex-col gap-6",
            div { class: "px-2.5 pt-1",
                BrandLine { name: ORGANISATION_NAME,
                    Building2Icon { class: "size-4" }
                }
            }
            nav { aria_label: "Settings", class: "flex flex-1 flex-col gap-5",
                for group in NAV_GROUPS.iter() {
                    div { key: "{group.label}", class: "flex flex-col gap-1",
                        p { class: "text-muted-foreground px-2.5 pb-1 text-xs", "{group.label}" }
                        for section in group.sections.iter().copied() {
                            button {
                                key: "{section.key()}",
                                r#type: "button",
                                aria_current: current_mark_of(section == current),
                                class: link_class_of(section == current),
                                onclick: move |_| console.go_to(section),
                                {glyph(icon_of(section), "size-4 shrink-0")}
                                {section.label()}
                            }
                        }
                    }
                }
            }
            div { class: "flex items-center gap-2.5 px-2.5 pb-1",
                Avatar { seed: profile.name.clone() }
                div { class: "min-w-0 flex-1",
                    p { class: "truncate text-[13px] font-medium", "{profile.name}" }
                    p { class: "text-muted-foreground truncate text-xs", "{profile.email}" }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: "Sign out",
                    onclick: move |_| console.sign_out(),
                    LogOutIcon {}
                }
            }
        }
    }
}
