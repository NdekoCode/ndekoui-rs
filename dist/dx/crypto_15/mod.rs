use dioxus::prelude::*;
use ndekoui_dioxus::icons::{LoaderCircleIcon, ShieldCheckIcon};
use ndekoui_dioxus::toast;
use ndekoui_dioxus::toast::ToastOptions;

use crate::components::crypto_15::parts::panel::{Callout, EmptyNote, Illustrative, Panel, use_work};
use crate::components::crypto_15::parts::wallet::{token_amount_of, token_of, usd_of};
use crate::components::words::count_of;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::token_mark::TokenMark;

const REVOKE_MS: u64 = 900;

#[derive(Debug, PartialEq)]
struct Permission {
    id: u32,
    app: &'static str,
    symbol: &'static str,
    limit: Option<f64>,
    last_used: &'static str,
}

static PERMISSIONS: [Permission; 4] = [
    Permission {
        id: 1,
        app: "Pinecone market",
        symbol: "TRN",
        limit: None,
        last_used: "Not used for 7 months",
    },
    Permission {
        id: 2,
        app: "Driftwood swap",
        symbol: "OXD",
        limit: Some(500.0),
        last_used: "Used yesterday",
    },
    Permission {
        id: 3,
        app: "Lantern games",
        symbol: "QORI",
        limit: Some(120.0),
        last_used: "Used 3 weeks ago",
    },
    Permission {
        id: 4,
        app: "Harbor savings",
        symbol: "OXD",
        limit: None,
        last_used: "Used 2 days ago",
    },
];

fn at_risk_of(permission: &Permission) -> f64 {
    let token = token_of(permission.symbol);
    let reachable = permission.limit.unwrap_or(token.balance);
    reachable.min(token.balance) * token.price
}

fn limit_words_of(permission: &Permission) -> String {
    let Some(limit) = permission.limit else {
        return format!("All your {}", permission.symbol);
    };
    let limit = token_amount_of(limit, permission.symbol);
    format!("Up to {limit}")
}

fn kept_permissions(revoked: &[u32]) -> Vec<&'static Permission> {
    PERMISSIONS
        .iter()
        .filter(|permission| !revoked.contains(&permission.id))
        .collect()
}

fn summary_of(kept: &[&'static Permission]) -> String {
    let unlimited = kept
        .iter()
        .filter(|permission| permission.limit.is_none())
        .count();
    if unlimited == 0 {
        return "No app has an open limit.".to_string();
    }
    let apps = count_of(unlimited, "app", None);
    format!("{apps} can spend a whole balance.")
}

fn with(revoked: &[u32], id: u32) -> Vec<u32> {
    let mut next = revoked.to_vec();
    next.push(id);
    next
}

#[component]
fn PermissionRow(
    permission: &'static Permission,
    is_revoking: bool,
    disabled: bool,
    on_revoke: EventHandler<u32>,
) -> Element {
    let is_open_ended = permission.limit.is_none();
    let at_risk = usd_of(at_risk_of(permission));
    rsx! {
        li { class: "flex items-center gap-3 py-2 transition-opacity duration-200 starting:opacity-0",
            TokenMark { seed: permission.app, badge: permission.symbol }
            div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                div { class: "flex min-w-0 items-center gap-2",
                    span { class: "truncate text-[13px] font-medium", "{permission.app}" }
                    if is_open_ended {
                        Badge { variant: BadgeVariant::Warning, class: "shrink-0", "No limit" }
                    }
                }
                span { class: "text-muted-foreground text-xs text-pretty tabular-nums",
                    "{limit_words_of(permission)}, {at_risk} exposed"
                }
                span { class: "text-muted-foreground truncate text-xs", "{permission.last_used}" }
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                class: "rounded-md",
                aria_label: "Revoke {permission.app}",
                disabled,
                onclick: move |_| on_revoke.call(permission.id),
                if is_revoking {
                    LoaderCircleIcon { class: "size-3.5 animate-spin" }
                }
                "Revoke"
            }
        }
    }
}

#[component]
pub fn Crypto15() -> Element {
    let mut revoked = use_signal(Vec::<u32>::new);
    let mut target = use_signal(|| 0_u32);
    let mut is_revoking = use_signal(|| false);
    let kept = kept_permissions(&revoked());
    let is_empty = kept.is_empty();
    let summary = summary_of(&kept);

    use_work(is_revoking, REVOKE_MS, move || {
        let next = with(&revoked(), target());
        revoked.set(next);
        toast::success("Permission revoked", ToastOptions::new());
    });

    rsx! {
        Panel { title: "Apps that can spend", hint: "They keep this right until you take it back.",
            if is_empty {
                EmptyNote {
                    icon: rsx! {
                        ShieldCheckIcon {}
                    },
                    title: "No app can spend your tokens",
                    hint: "A new permission shows here the moment you approve it.",
                    Button {
                        variant: ButtonVariant::Outline,
                        onclick: move |_| revoked.set(Vec::new()),
                        "Restore the example"
                    }
                }
            } else {
                Callout { "{summary}" }
                ul { class: "flex flex-col",
                    for permission in kept {
                        PermissionRow {
                            key: "{permission.id}",
                            permission,
                            is_revoking: is_revoking() && target() == permission.id,
                            disabled: is_revoking(),
                            on_revoke: move |id: u32| {
                                target.set(id);
                                is_revoking.set(true);
                            },
                        }
                    }
                }
                Illustrative { text: "Each revoke costs a small network fee. Illustrative prices." }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
