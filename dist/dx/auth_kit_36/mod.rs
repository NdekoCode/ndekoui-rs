use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{LoaderCircleIcon, LockIcon, ShieldAlertIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::auth_kit_36::parts::account_kit::{AccountPanel, ENTER, PANEL_FOOT};
use crate::components::use_timeouts::use_timeouts;
use crate::components::brand_logos::BrandSlug;
use crate::components::words::count_of;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::brand_tile::BrandTile;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Fold;

const CONNECT_MS: u64 = 1100;

const CARD: &str = "hairline-ring ring-border flex sm:min-h-32 min-w-0 flex-col gap-3 rounded-lg p-3 transition-colors duration-200";

const PASSWORD_WARNING: &str = "bg-warning/10 text-warning-foreground mx-4 mb-4 flex items-start gap-2 rounded-lg p-3 text-xs text-pretty sm:mx-5";

#[derive(Clone, Copy, PartialEq)]
struct Provider {
    brand: BrandSlug,
    name: &'static str,
    handle: &'static str,
}

const PROVIDERS: [Provider; 4] = [
    Provider {
        brand: BrandSlug::Google,
        name: "Google",
        handle: "ines@fernhollow.example",
    },
    Provider {
        brand: BrandSlug::GitHub,
        name: "GitHub",
        handle: "ines-valcourt",
    },
    Provider {
        brand: BrandSlug::GitLab,
        name: "GitLab",
        handle: "ines.valcourt",
    },
    Provider {
        brand: BrandSlug::Figma,
        name: "Figma",
        handle: "Ines Valcourt",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum LinkState {
    Off,
    Connecting,
    On,
}

type Links = [LinkState; PROVIDERS.len()];

const FIRST_LINKS: Links = [LinkState::On, LinkState::On, LinkState::Off, LinkState::Off];

fn link_count_of(links: &Links) -> usize {
    links.iter().filter(|link| **link == LinkState::On).count()
}

fn is_last_way(link: LinkState, link_count: usize, has_password: bool) -> bool {
    let is_connected = link == LinkState::On;
    let is_alone = link_count == 1;
    let has_nothing_else = is_alone && !has_password;
    is_connected && has_nothing_else
}

fn line_of(provider: Provider, link: LinkState) -> &'static str {
    match link {
        LinkState::Off => "Not connected",
        LinkState::Connecting => "Finish in the new window",
        LinkState::On => provider.handle,
    }
}

fn surface_of(link: LinkState) -> &'static str {
    if link == LinkState::On {
        return "bg-card";
    }
    "bg-foreground/[0.025]"
}

fn action_of(link: LinkState) -> &'static str {
    match link {
        LinkState::Off => "Connect",
        LinkState::Connecting => "Connecting",
        LinkState::On => "Disconnect",
    }
}

fn variant_of(link: LinkState) -> ButtonVariant {
    if link == LinkState::On {
        return ButtonVariant::Ghost;
    }
    ButtonVariant::Outline
}

fn ways_line_of(link_count: usize, has_password: bool) -> String {
    if link_count == 0 {
        return "You can sign in with your password".to_string();
    }
    let accounts = count_of(link_count, "connected account", None);
    if has_password {
        return format!("You can sign in with your password and {accounts}");
    }
    format!("You can sign in with {accounts}, no password is set")
}

#[component]
fn ProviderCard(
    provider: Provider,
    link: LinkState,
    is_last: bool,
    on_toggle: EventHandler<()>,
) -> Element {
    let is_connecting = link == LinkState::Connecting;
    let is_blocked = is_connecting || is_last;
    rsx! {
        li { class: cn(&[CARD, surface_of(link)]),
            div { class: "flex items-start justify-between gap-2",
                BrandTile { brand: provider.brand }
                if is_last {
                    Badge { variant: BadgeVariant::Warning,
                        LockIcon {}
                        "Last way in"
                    }
                }
            }
            div { class: "mt-auto flex items-end justify-between gap-2",
                div { class: "flex min-w-0 flex-col gap-0.5",
                    span { class: "font-medium", "{provider.name}" }
                    span { "aria-live": "polite", class: "text-muted-foreground truncate text-xs",
                        {line_of(provider, link)}
                    }
                }
                Button {
                    variant: variant_of(link),
                    size: ButtonSize::Sm,
                    class: "rounded-md",
                    disabled: is_blocked,
                    aria_label: "{action_of(link)} {provider.name}",
                    onclick: move |_| on_toggle.call(()),
                    if is_connecting {
                        LoaderCircleIcon { class: "size-3.5 animate-spin" }
                    }
                    {action_of(link)}
                }
            }
        }
    }
}

#[component]
pub fn AuthKit36() -> Element {
    let mut links = use_signal(|| FIRST_LINKS);
    let mut has_password = use_signal(|| false);
    let timeouts = use_timeouts();
    let current = links();
    let link_count = link_count_of(&current);
    let is_exposed = link_count == 1 && !has_password();
    let toggle = move |index: usize| {
        let link = links.peek()[index];
        if link == LinkState::On {
            links.write()[index] = LinkState::Off;
            return;
        }
        links.write()[index] = LinkState::Connecting;
        timeouts.schedule(move || links.write()[index] = LinkState::On, CONNECT_MS);
    };
    let set_password = move |_: MouseEvent| {
        has_password.set(true);
        toast::success("Password set", ToastOptions::new());
    };

    rsx! {
        AccountPanel {
            class: "max-w-2xl",
            title: "Connected accounts",
            line: "Sign in to Halden with an account you already have",
            ul { class: "grid gap-3 px-4 pb-4 sm:grid-cols-2 sm:px-5",
                for (index, provider) in PROVIDERS.into_iter().enumerate() {
                    ProviderCard {
                        key: "{provider.name}",
                        provider,
                        link: current[index],
                        is_last: is_last_way(current[index], link_count, has_password()),
                        on_toggle: {
                            let mut toggle = toggle;
                            move |_: ()| toggle(index)
                        },
                    }
                }
            }
            Fold { open: is_exposed,
                p { role: "status", class: PASSWORD_WARNING,
                    ShieldAlertIcon { class: "size-4 shrink-0" }
                    "Only one account is left. Set a password or connect another one before you remove it."
                }
            }
            div { class: PANEL_FOOT,
                span { class: "min-w-0 flex-1 text-pretty", {ways_line_of(link_count, has_password())} }
                if !has_password() {
                    Button {
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        class: cn(&["rounded-md", ENTER]),
                        onclick: set_password,
                        "Set a password"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
