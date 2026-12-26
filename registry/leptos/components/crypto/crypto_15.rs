use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{LoaderCircleIcon, ShieldCheckIcon};
use ndekoui_leptos::toast;
use ndekoui_leptos::toast::ToastOptions;

use crate::components::crypto::parts::panel::{Callout, EmptyNote, Illustrative, Panel, use_work};
use crate::components::crypto::parts::wallet::{token_amount_of, token_of, usd_of};
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::token_mark::TokenMark;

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

fn permission_row(
    permission: &'static Permission,
    target: RwSignal<u32>,
    is_revoking: RwSignal<bool>,
) -> impl IntoView {
    let at_risk = usd_of(at_risk_of(permission));
    let limit = limit_words_of(permission);
    let badge = permission.limit.is_none().then(|| {
        view! {
            <Badge variant=BadgeVariant::Warning class="shrink-0">
                "No limit"
            </Badge>
        }
    });
    let is_this_one = move || is_revoking.get() && target.get() == permission.id;
    let revoke = move |_: ev::MouseEvent| {
        target.set(permission.id);
        is_revoking.set(true);
    };
    view! {
        <li class="flex items-center gap-3 py-2 transition-opacity duration-200 starting:opacity-0">
            <TokenMark seed=permission.app badge=permission.symbol />
            <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                <div class="flex min-w-0 items-center gap-2">
                    <span class="truncate text-[13px] font-medium">{permission.app}</span>
                    {badge}
                </div>
                <span class="text-muted-foreground text-xs text-pretty tabular-nums">
                    {limit} ", " {at_risk} " exposed"
                </span>
                <span class="text-muted-foreground truncate text-xs">{permission.last_used}</span>
            </div>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                class="rounded-md"
                attr:aria-label=format!("Revoke {}", permission.app)
                disabled=is_revoking
                on_click=revoke
            >
                <Show when=is_this_one>
                    <LoaderCircleIcon class="size-3.5 animate-spin" />
                </Show>
                "Revoke"
            </Button>
        </li>
    }
}

#[component]
pub fn Crypto15() -> impl IntoView {
    let revoked = RwSignal::new(Vec::<u32>::new());
    let target = RwSignal::new(0_u32);
    let is_revoking = RwSignal::new(false);
    let kept = Memo::new(move |_| kept_permissions(&revoked.get()));
    let is_empty = Memo::new(move |_| kept.get().is_empty());

    use_work(is_revoking, REVOKE_MS, move || {
        let next = with(&revoked.get_untracked(), target.get_untracked());
        revoked.set(next);
        toast::success("Permission revoked", ToastOptions::new());
    });

    let restore = Callback::new(move |_: ev::MouseEvent| revoked.set(Vec::new()));
    let body = move || {
        if is_empty.get() {
            return view! {
                <EmptyNote
                    icon=|| view! { <ShieldCheckIcon /> }
                    title="No app can spend your tokens"
                    hint="A new permission shows here the moment you approve it."
                >
                    <Button variant=ButtonVariant::Outline on_click=restore>
                        "Restore the example"
                    </Button>
                </EmptyNote>
            }
            .into_any();
        }
        view! {
            <Callout>{move || summary_of(&kept.get())}</Callout>
            <ul class="flex flex-col">
                <For each=move || kept.get() key=|permission| permission.id let:permission>
                    {permission_row(permission, target, is_revoking)}
                </For>
            </ul>
            <Illustrative text="Each revoke costs a small network fee. Illustrative prices." />
        }
        .into_any()
    };

    view! {
        <Panel title="Apps that can spend" hint="They keep this right until you take it back.">
            {body}
        </Panel>
    }
}
