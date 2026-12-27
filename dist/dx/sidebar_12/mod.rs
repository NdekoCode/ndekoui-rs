use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ArrowLeftIcon, BellIcon, ChevronRightIcon, CreditCardIcon, Icon, KeyIcon, PaletteIcon,
    SearchIcon, SettingsIcon, UserIcon, UsersIcon, WebhookIcon,
};

use crate::components::sidebar_12::parts::demo::{
    BrandRow, DemoFrame, PageBar, PageButton, PageView, glyph,
};
use crate::components::sidebar_12::parts::pages::{page_of, pages_of};
use crate::components::input::Input;
use crate::components::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupLabel,
    SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButton, SidebarMenuButtonSize,
    SidebarMenuItem, SidebarProvider, sidebar_menu_button_variants,
};

const MAIN: [&str; 5] = ["inbox", "tasks", "orders", "customers", "reports"];

struct Setting {
    id: &'static str,
    label: &'static str,
    icon: Icon,
    hint: &'static str,
}

impl PartialEq for Setting {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

struct SettingGroup {
    label: &'static str,
    settings: &'static [Setting],
}

static SETTING_GROUPS: [SettingGroup; 3] = [
    SettingGroup {
        label: "Your account",
        settings: &[
            Setting {
                id: "profile",
                label: "Profile",
                icon: UserIcon,
                hint: "Your name, photo and time zone.",
            },
            Setting {
                id: "notifications",
                label: "Notifications",
                icon: BellIcon,
                hint: "What reaches you, and where.",
            },
            Setting {
                id: "appearance",
                label: "Appearance",
                icon: PaletteIcon,
                hint: "Theme, density and text size.",
            },
        ],
    },
    SettingGroup {
        label: "Workspace",
        settings: &[
            Setting {
                id: "members",
                label: "Members",
                icon: UsersIcon,
                hint: "Who can open this workspace.",
            },
            Setting {
                id: "billing",
                label: "Billing",
                icon: CreditCardIcon,
                hint: "Plan, card and invoices.",
            },
        ],
    },
    SettingGroup {
        label: "Developers",
        settings: &[
            Setting {
                id: "keys",
                label: "API keys",
                icon: KeyIcon,
                hint: "Keys that let your code sign in.",
            },
            Setting {
                id: "webhooks",
                label: "Webhooks",
                icon: WebhookIcon,
                hint: "Addresses we call when something changes.",
            },
        ],
    },
];

fn setting_of(id: &str) -> &'static Setting {
    let mut settings = SETTING_GROUPS.iter().flat_map(|group| group.settings);
    let found = settings.find(|setting| setting.id == id);
    found.unwrap_or(&SETTING_GROUPS[0].settings[0])
}

fn settings_matching(group: &'static SettingGroup, query: &str) -> Vec<&'static Setting> {
    let wanted = query.trim().to_lowercase();
    let found = group.settings.iter().filter(|setting| {
        let label = setting.label.to_lowercase();
        label.contains(&wanted)
    });
    found.collect()
}

fn has_match(query: &str) -> bool {
    let mut groups = SETTING_GROUPS.iter();
    groups.any(|group| !settings_matching(group, query).is_empty())
}

const FROM_RIGHT: &str = "flex min-h-0 flex-1 flex-col transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-x-4 starting:opacity-0 motion-reduce:transition-none";

const FROM_LEFT: &str = "flex min-h-0 flex-1 flex-col transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:-translate-x-4 starting:opacity-0 motion-reduce:transition-none";

const FILTER: &str =
    "text-muted-foreground pointer-events-none absolute top-1/2 left-2 size-3.5 -translate-y-1/2";

const NO_SETTING: &str = "text-muted-foreground px-4 py-6 text-center text-[13px]";

const PANE: &str = "flex flex-1 flex-col items-center justify-center gap-2 px-6 pb-12 text-center";

async fn focus_on(event: MountedEvent) {
    let _ = event.set_focus(true).await;
}

#[component]
fn AppNav(active: Signal<String>, is_back: bool, on_settings: EventHandler<()>) -> Element {
    let row = sidebar_menu_button_variants(SidebarMenuButtonSize::Default);
    rsx! {
        div { class: FROM_LEFT,
            SidebarHeader {
                BrandRow { name: "Halden" }
            }
            SidebarContent {
                SidebarGroup {
                    SidebarMenu {
                        for page in pages_of(&MAIN) {
                            PageButton { key: "{page.id}", page, active }
                        }
                    }
                }
            }
            SidebarFooter {
                button {
                    r#type: "button",
                    class: row,
                    onclick: move |_| on_settings.call(()),
                    onmounted: move |event: MountedEvent| {
                        if is_back {
                            spawn(focus_on(event));
                        }
                    },
                    SettingsIcon {}
                    span { class: "min-w-0 flex-1 truncate", "Settings" }
                    ChevronRightIcon { class: "size-3.5" }
                }
            }
        }
    }
}

#[component]
fn SettingsNav(chosen: Signal<&'static str>, on_back: EventHandler<()>) -> Element {
    let mut chosen = chosen;
    let mut query = use_signal(String::new);
    let row = sidebar_menu_button_variants(SidebarMenuButtonSize::Default);
    let is_missing = !has_match(&query.read());
    rsx! {
        div { class: FROM_RIGHT,
            SidebarHeader {
                button {
                    r#type: "button",
                    class: row,
                    onclick: move |_| on_back.call(()),
                    onmounted: move |event: MountedEvent| {
                        spawn(focus_on(event));
                    },
                    ArrowLeftIcon {}
                    "Back to Halden"
                }
                div { class: "relative",
                    SearchIcon { class: FILTER }
                    Input {
                        class: "pl-7",
                        aria_label: "Find a setting",
                        placeholder: "Find a setting",
                        value: query(),
                        on_value_change: move |text: String| query.set(text),
                    }
                }
            }
            SidebarContent {
                if is_missing {
                    p { class: NO_SETTING, "No setting has that name" }
                }
                for group in SETTING_GROUPS.iter() {
                    if !settings_matching(group, &query.read()).is_empty() {
                        SidebarGroup { key: "{group.label}", class: "py-1",
                            SidebarGroupLabel { "{group.label}" }
                            SidebarMenu {
                                for setting in settings_matching(group, &query.read()) {
                                    SidebarMenuItem { key: "{setting.id}",
                                        SidebarMenuButton {
                                            is_active: chosen() == setting.id,
                                            onclick: move |_| chosen.set(setting.id),
                                            {glyph(setting.icon)}
                                            span { class: "min-w-0 flex-1 truncate", "{setting.label}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SettingPane(setting: &'static Setting) -> Element {
    rsx! {
        PageBar { title: setting.label }
        div { class: PANE,
            span { class: "text-muted-foreground", {glyph(setting.icon)} }
            p { class: "text-[13px] font-medium", "{setting.hint}" }
        }
    }
}

#[component]
pub fn Sidebar12() -> Element {
    let active = use_signal(|| "tasks".to_string());
    let chosen = use_signal(|| "profile");
    let mut is_in_settings = use_signal(|| false);
    let mut has_been = use_signal(|| false);
    let open_settings = move |()| {
        is_in_settings.set(true);
        has_been.set(true);
    };
    let leave_settings = move |()| is_in_settings.set(false);
    rsx! {
        DemoFrame {
            SidebarProvider { contained: true, breakpoint: SidebarBreakpoint::Compact, class: "h-full",
                Sidebar { label: "Halden navigation",
                    if is_in_settings() {
                        SettingsNav { chosen, on_back: leave_settings }
                    } else {
                        AppNav { active, is_back: has_been(), on_settings: open_settings }
                    }
                }
                SidebarInset {
                    if is_in_settings() {
                        SettingPane { setting: setting_of(chosen()) }
                    } else {
                        PageView { page: page_of(&active()) }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
