use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{LoaderCircleIcon, LockIcon, ShieldAlertIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::auth_kit::parts::account_kit::{AccountPanel, ENTER, PANEL_FOOT};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;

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
    #[prop(into)] link: Signal<LinkState>,
    #[prop(into)] is_last: Signal<bool>,
    #[prop(into)] on_toggle: Callback<()>,
) -> impl IntoView {
    let is_connecting = move || link.get() == LinkState::Connecting;
    let is_blocked = Signal::derive(move || is_connecting() || is_last.get());
    let variant = Signal::derive(move || variant_of(link.get()));
    let action = move || action_of(link.get());
    let label = move || format!("{} {}", action(), provider.name);
    view! {
        <li class=move || cn(&[CARD, surface_of(link.get())])>
            <div class="flex items-start justify-between gap-2">
                <BrandTile brand=provider.brand />
                <Show when=move || is_last.get()>
                    <Badge variant=BadgeVariant::Warning>
                        <LockIcon />
                        "Last way in"
                    </Badge>
                </Show>
            </div>
            <div class="mt-auto flex items-end justify-between gap-2">
                <div class="flex min-w-0 flex-col gap-0.5">
                    <span class="font-medium">{provider.name}</span>
                    <span aria-live="polite" class="text-muted-foreground truncate text-xs">
                        {move || line_of(provider, link.get())}
                    </span>
                </div>
                <Button
                    variant=variant
                    size=ButtonSize::Sm
                    class="rounded-md"
                    disabled=is_blocked
                    attr:aria-label=label
                    on_click=move |_| on_toggle.run(())
                >
                    <Show when=is_connecting>
                        <LoaderCircleIcon class="size-3.5 animate-spin" />
                    </Show>
                    {action}
                </Button>
            </div>
        </li>
    }
}

#[component]
pub fn AuthKit36() -> impl IntoView {
    let links = RwSignal::new(FIRST_LINKS);
    let has_password = RwSignal::new(false);
    let timeouts = use_timeouts();
    let link_count = Memo::new(move |_| links.with(link_count_of));
    let is_exposed = Signal::derive(move || link_count.get() == 1 && !has_password.get());
    let set_link = move |index: usize, link: LinkState| links.update(|links| links[index] = link);
    let toggle = move |index: usize| {
        let link = links.with_untracked(|links| links[index]);
        if link == LinkState::On {
            set_link(index, LinkState::Off);
            return;
        }
        set_link(index, LinkState::Connecting);
        timeouts.schedule(move || set_link(index, LinkState::On), CONNECT_MS);
    };
    let set_password = move |_: ev::MouseEvent| {
        has_password.set(true);
        toast::success("Password set", ToastOptions::new());
    };
    let cards = PROVIDERS
        .into_iter()
        .enumerate()
        .map(move |(index, provider)| {
            let link = Signal::derive(move || links.with(|links| links[index]));
            let is_last = Signal::derive(move || {
                is_last_way(link.get(), link_count.get(), has_password.get())
            });
            view! {
                <ProviderCard
                    provider=provider
                    link=link
                    is_last=is_last
                    on_toggle=move |()| toggle(index)
                />
            }
        });

    view! {
        <AccountPanel
            class="max-w-2xl"
            title="Connected accounts"
            line="Sign in to Halden with an account you already have"
        >
            <ul class="grid gap-3 px-4 pb-4 sm:grid-cols-2 sm:px-5">{cards.collect_view()}</ul>
            <Fold open=is_exposed>
                <p role="status" class=PASSWORD_WARNING>
                    <ShieldAlertIcon class="size-4 shrink-0" />
                    "Only one account is left. Set a password or connect another one before you remove it."
                </p>
            </Fold>
            <div class=PANEL_FOOT>
                <span class="min-w-0 flex-1 text-pretty">
                    {move || ways_line_of(link_count.get(), has_password.get())}
                </span>
                <Show when=move || !has_password.get()>
                    <Button
                        variant=ButtonVariant::Secondary
                        size=ButtonSize::Sm
                        class=cn(&["rounded-md", ENTER])
                        on_click=set_password
                    >
                        "Set a password"
                    </Button>
                </Show>
            </div>
        </AccountPanel>
    }
}
