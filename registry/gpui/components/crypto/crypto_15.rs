use gpui::Role;
use ndekoui_gpui::icons::{LoaderCircleIcon, ShieldCheckIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::crypto::parts::panel::{Callout, EmptyNote, Illustrative, Panel, use_work};
use crate::components::crypto::parts::wallet::{token_amount_of, token_of, usd_of};
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::token_mark::TokenMark;

const REVOKE_MS: u64 = 900;

#[derive(Debug, PartialEq, Clone)]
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

struct PermissionRow {
    key: Key,
    permission: &'static Permission,
    is_revoking: bool,
    disabled: bool,
    on_revoke: EventHandler<u32>,
}

component!(PermissionRow);

impl PermissionRow {
    #[track_caller]
    pub fn new(permission: &'static Permission) -> Self {
        Self {
            key: Key::here(),
            permission,
            is_revoking: false,
            disabled: false,
            on_revoke: Callback::new(|_| {}),
        }
    }

    pub fn is_revoking(mut self, is_revoking: bool) -> Self {
        self.is_revoking = is_revoking;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_revoke(mut self, on_revoke: impl Fn(u32) + 'static) -> Self {
        self.on_revoke = Callback::new(on_revoke);
        self
    }
}

impl RenderOnce for PermissionRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            permission,
            is_revoking,
            disabled,
            on_revoke,
            ..
        } = self;

        let is_open_ended = permission.limit.is_none();
        let at_risk = usd_of(at_risk_of(permission));
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .gap_3()
                    .py_2()
                    .transition(Moves::OPACITY, 200, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .child(
                TokenMark::new()
                    .seed(permission.app)
                    .badge(permission.symbol),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(permission.app),
                            )
                            .when(is_open_ended, |parent| {
                                parent.child(
                                    Badge::new()
                                        .look(Look::new().flex_shrink_0())
                                        .variant(BadgeVariant::Warning)
                                        .child("No limit"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("{}, {at_risk} exposed", limit_words_of(permission))),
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
                            .child(permission.last_used),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().rounded(theme().radius_md))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .aria_label(format!("Revoke {}", permission.app))
                    .disabled(disabled)
                    .on_click(move |_| on_revoke.call(permission.id))
                    .when(is_revoking, |parent| {
                        parent.child(
                            LoaderCircleIcon::new()
                                .look(Look::new().size_3p5().animate(Animation::Spin)),
                        )
                    })
                    .child("Revoke"),
            )
    }
}

pub struct Crypto15 {
    key: Key,
}

component!(Crypto15);
ndekoui_gpui::default_new!(Crypto15);

#[allow(dead_code)]
impl Crypto15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let revoked = use_signal(window, cx, Vec::<u32>::new);
        let target = use_signal(window, cx, || 0_u32);
        let is_revoking = use_signal(window, cx, || false);
        let kept = kept_permissions(&revoked());
        let is_empty = kept.is_empty();
        let summary = summary_of(&kept);

        use_work(window, cx, is_revoking, REVOKE_MS, {
            let revoked = revoked.clone();
            let target = target.clone();
            move || {
                let next = with(&revoked(), target());
                revoked.set(next);
                toast::success("Permission revoked", ToastOptions::new());
            }
        });

        Panel::new()
            .title("Apps that can spend")
            .hint("They keep this right until you take it back.")
            .map(|parent| {
                if is_empty {
                    return parent.child(
                        EmptyNote::new()
                            .icon(ShieldCheckIcon::new().into_any_element())
                            .title("No app can spend your tokens")
                            .hint("A new permission shows here the moment you approve it.")
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_| revoked.set(Vec::new()))
                                    .child("Restore the example"),
                            ),
                    );
                }
                parent
                    .child(Callout::new().child(summary))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .children(kept.into_iter().map(|permission| {
                                PermissionRow::new(permission)
                                    .key(permission.id.to_string())
                                    .is_revoking(is_revoking() && target() == permission.id)
                                    .disabled(is_revoking())
                                    .on_revoke({
                                        let is_revoking = is_revoking.clone();
                                        let target = target.clone();
                                        move |id: u32| {
                                            target.set(id);
                                            is_revoking.set(true);
                                        }
                                    })
                            })),
                    )
                    .child(
                        Illustrative::new()
                            .text("Each revoke costs a small network fee. Illustrative prices."),
                    )
            })
    }
}
