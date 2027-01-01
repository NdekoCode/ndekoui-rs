use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{GlobeIcon, RefreshCwIcon};
use ndekoui_gpui::prelude::*;

use crate::components::auth_kit::parts::account_kit::{enter_look, icon_tile_look};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::auth_card::SwapLabel;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};
use crate::components::ui::switch::Switch;

const CHECK_MS: u64 = 1600;

const DOMAIN: &str = "fernhollow.example";

fn shell_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(36.0))
        .flex_col()
        .rounded(theme().radius_2xl)
        .p_1()
        .text_size(px(13.0))
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const RECORD: [(&str, &str); 3] = [
    ("Type", "TXT"),
    ("Name", "_halden"),
    ("Value", "halden-verify=q7m2x9fk4td1"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Check {
    Waiting,
    Checking,
    Missing,
    Verified,
}

fn tone_of(check: Check) -> StatusOrbTone {
    match check {
        Check::Waiting => StatusOrbTone::Neutral,
        Check::Checking => StatusOrbTone::Loading,
        Check::Missing => StatusOrbTone::Warning,
        Check::Verified => StatusOrbTone::Success,
    }
}

fn title_of(check: Check) -> &'static str {
    match check {
        Check::Waiting => "Waiting for the record",
        Check::Checking => "Looking for the record",
        Check::Missing => "No record found yet",
        Check::Verified => "Domain verified",
    }
}

fn line_of(check: Check) -> &'static str {
    match check {
        Check::Waiting => "Add it at your DNS provider, then check",
        Check::Checking => "Asking the name servers of your domain",
        Check::Missing => {
            "A new record can take up to an hour to appear. We also check on our own."
        }
        Check::Verified => "Keep the record in place. We check it again every week.",
    }
}

fn badge_of(check: Check) -> (BadgeVariant, &'static str) {
    if check == Check::Verified {
        return (BadgeVariant::Success, "Verified");
    }
    (BadgeVariant::Secondary, "Not verified")
}

fn action_of(check: Check) -> &'static str {
    if check == Check::Missing {
        return "Check again";
    }
    "Check the record"
}

fn result_of(attempts: u32) -> Check {
    if attempts > 1 {
        return Check::Verified;
    }
    Check::Missing
}

fn spin_of(check: Check) -> Look {
    if check == Check::Checking {
        return Look::new().size_4().animate(Animation::Spin);
    }
    Look::new().size_4()
}

struct RecordTable {
    key: Key,
}

component!(RecordTable);

impl RecordTable {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for RecordTable {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .mx_4()
                    .flex()
                    .flex_col()
                    .rounded(theme().radius_lg)
                    .py_1()
                    .sm(|look| look.mx_5()),
            )
            .children(RECORD.into_iter().map(|(label, value)| {
                div()
                    .id(label)
                    .look(
                        Look::new()
                            .flex()
                            .min_h_9()
                            .items_center()
                            .gap_3()
                            .pl_3()
                            .pr_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w_12()
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(label),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .items_center()
                                    .gap_3()
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                html::tag()
                                    .look(Look::new().min_w_0().flex_1().truncate())
                                    .title(value)
                                    .child(value),
                            )
                            .child(CopyButton::new().text(value).label(format!("Copy {label}"))),
                    )
            }))
    }
}

pub struct AuthKit37 {
    key: Key,
}

component!(AuthKit37);
ndekoui_gpui::default_new!(AuthKit37);

#[allow(dead_code)]
impl AuthKit37 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit37 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let check = use_signal(window, cx, || Check::Waiting);
        let attempts = use_signal(window, cx, || 0_u32);
        let joins = use_signal(window, cx, || true);
        let timeouts = use_timeouts(window, cx);
        let current = check();
        let is_checking = current == Check::Checking;
        let is_verified = current == Check::Verified;
        let (badge_variant, badge_label) = badge_of(current);
        let start = {
            let attempts = attempts.clone();
            let check = check.clone();
            move |_: ClickEvent| {
                *attempts.write() += 1;
                check.set(Check::Checking);
                let finish = {
                    let attempts = attempts.clone();
                    let check = check.clone();
                    move || {
                        let result = result_of(*attempts.peek());
                        check.set(result);
                    }
                };
                timeouts.schedule(finish, CHECK_MS);
            }
        };
        let remove = move |_: ClickEvent| {
            attempts.set(0);
            check.set(Check::Waiting);
        };

        div()
            .look(shell_look())
            .role(Role::Region)
            .aria_label("Domain verification")
            .child(
                div()
                    .look(card_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .px_4()
                                    .pt_4()
                                    .pb_3()
                                    .sm(|look| look.px_5()),
                            )
                            .child(div().look(icon_tile_look()).child(GlobeIcon::new()))
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(DOMAIN),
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
                                            .child("Added today by Ines Valcourt"),
                                    ),
                            )
                            .child(
                                Badge::new().variant(badge_variant).child(badge_label),
                            ),
                    )
                    .map(|parent| {
                        if is_verified {
                            return parent
                                .child(
                                    html::label()
                                        .look(
                                            cn([
                                                Look::new()
                                                    .mx_4()
                                                    .mb_4()
                                                    .flex()
                                                    .cursor_pointer()
                                                    .items_center()
                                                    .justify_between()
                                                    .gap_4()
                                                    .rounded(theme().radius_lg)
                                                    .bg(theme().foreground.opacity(0.03))
                                                    .p_3()
                                                    .sm(|look| look.mx_5()),
                                                enter_look(),
                                            ]),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                                                .child(
                                                    div()
                                                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                                                        .child("Let colleagues join on their own"),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().muted_foreground)
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(
                                                            format!("Anyone with an email at {DOMAIN} becomes a member"),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            Switch::new()
                                                .checked(joins())
                                                .on_checked_change(move |is_on: bool| joins.set(is_on)),
                                        ),
                                );
                        }
                        parent
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .px_4()
                                            .pb_3()
                                            .sm(|look| look.px_5()),
                                    )
                                    .child(
                                        "Add this record where you manage your domain. It proves the domain is yours and changes nothing else.",
                                    ),
                            )
                            .child(RecordTable::new())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .justify_end()
                                            .p_4()
                                            .sm(|look| look.px_5()),
                                    )
                                    .child(
                                        Button::new()
                                            .disabled(is_checking)
                                            .on_click(start)
                                            .child(RefreshCwIcon::new().look(spin_of(current)))
                                            .child(action_of(current)),
                                    ),
                            )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3().px_4().py_3())
                    .role(Role::Status)
                    .child(StatusOrb::new().tone(tone_of(current)))
                    .child(
                        div()
                            .look(
                                Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5(),
                            )
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(SwapLabel::new().text(title_of(current).to_string())),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(line_of(current)),
                            ),
                    )
                    .when(
                        is_verified,
                        |parent| {
                            parent
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .on_click(remove)
                                        .child("Remove"),
                                )
                        },
                    ),
            )
    }
}
