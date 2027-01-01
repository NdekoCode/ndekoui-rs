use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::{LoaderCircleIcon, LockIcon, ShieldAlertIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::auth_kit::parts::account_kit::{AccountPanel, enter_look, panel_foot_look};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;

const CONNECT_MS: u64 = 1100;

fn card_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().border)
        .flex()
        .min_w_0()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
        .transition(Moves::COLORS, 200, Curve::Default)
        .sm(|look| look.min_h_32())
}

fn password_warning_look() -> Look {
    Look::new()
        .bg(theme().warning.opacity(0.1))
        .text_color(theme().warning_foreground)
        .mx_4()
        .mb_4()
        .flex()
        .items_start()
        .gap_2()
        .rounded(theme().radius_lg)
        .p_3()
        .text_xs()
        .line_height(rems(1.0))
        .sm(|look| look.mx_5())
}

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

fn surface_of(link: LinkState) -> Look {
    if link == LinkState::On {
        return Look::new().bg(theme().card);
    }
    Look::new().bg(theme().foreground.opacity(0.025))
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

struct ProviderCard {
    key: Key,
    provider: Provider,
    link: LinkState,
    is_last: bool,
    on_toggle: EventHandler<()>,
}

component!(ProviderCard);

impl ProviderCard {
    #[track_caller]
    pub fn new(provider: Provider, link: LinkState) -> Self {
        Self {
            key: Key::here(),
            provider,
            link,
            is_last: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_last(mut self, is_last: bool) -> Self {
        self.is_last = is_last;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(()) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for ProviderCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            provider,
            link,
            is_last,
            on_toggle,
            ..
        } = self;

        let is_connecting = link == LinkState::Connecting;
        let is_blocked = is_connecting || is_last;
        div()
            .look(cn([card_look(), surface_of(link)]))
            .child(
                div()
                    .look(Look::new().flex().items_start().justify_between().gap_2())
                    .child(BrandTile::new().brand(provider.brand))
                    .when(is_last, |parent| {
                        parent.child(
                            Badge::new()
                                .variant(BadgeVariant::Warning)
                                .child(LockIcon::new())
                                .child("Last way in"),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mt_auto()
                            .flex()
                            .items_end()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(provider.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(line_of(provider, link)),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().rounded(theme().radius_md))
                            .variant(variant_of(link))
                            .size(ButtonSize::Sm)
                            .disabled(is_blocked)
                            .aria_label(format!("{} {}", action_of(link), provider.name))
                            .on_click(move |_| on_toggle.call(()))
                            .when(is_connecting, |parent| {
                                parent.child(
                                    LoaderCircleIcon::new()
                                        .look(Look::new().size_3p5().animate(Animation::Spin)),
                                )
                            })
                            .child(action_of(link)),
                    ),
            )
    }
}

pub struct AuthKit36 {
    key: Key,
}

component!(AuthKit36);
ndekoui_gpui::default_new!(AuthKit36);

#[allow(dead_code)]
impl AuthKit36 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit36 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let links = use_signal(window, cx, || FIRST_LINKS);
        let has_password = use_signal(window, cx, || false);
        let timeouts = use_timeouts(window, cx);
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
            timeouts.schedule(
                {
                    let links = links.clone();
                    move || links.write()[index] = LinkState::On
                },
                CONNECT_MS,
            );
        };
        let set_password = {
            let has_password = has_password.clone();
            move |_: ClickEvent| {
                has_password.set(true);
                toast::success("Password set", ToastOptions::new());
            }
        };

        AccountPanel::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("Connected accounts")
            .line("Sign in to Halden with an account you already have")
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .gap_3()
                            .px_4()
                            .pb_4()
                            .sm(|look| look.grid_cols(2).px_5()),
                    )
                    .role(Role::List)
                    .children(
                        PROVIDERS
                            .into_iter()
                            .enumerate()
                            .map(|(index, provider)| {
                                ProviderCard::new(provider, current[index])
                                    .key(provider.name)
                                    .is_last(
                                        is_last_way(current[index], link_count, has_password()),
                                    )
                                    .on_toggle({
                                        let toggle = toggle;
                                        move |_: ()| toggle(index)
                                    })
                            }),
                    ),
            )
            .child(
                Fold::new()
                    .open(is_exposed)
                    .child(
                        div()
                            .look(password_warning_look())
                            .role(Role::Status)
                            .child(
                                ShieldAlertIcon::new()
                                    .look(Look::new().size_4().flex_shrink_0()),
                            )
                            .child(
                                "Only one account is left. Set a password or connect another one before you remove it.",
                            ),
                    ),
            )
            .child(
                div()
                    .look(panel_foot_look())
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(ways_line_of(link_count, has_password())),
                    )
                    .when(
                        !has_password(),
                        |parent| {
                            parent
                                .child(
                                    Button::new()
                                        .look(
                                            cn([Look::new().rounded(theme().radius_md), enter_look()]),
                                        )
                                        .variant(ButtonVariant::Secondary)
                                        .size(ButtonSize::Sm)
                                        .on_click(set_password)
                                        .child("Set a password"),
                                )
                        },
                    ),
            )
    }
}
