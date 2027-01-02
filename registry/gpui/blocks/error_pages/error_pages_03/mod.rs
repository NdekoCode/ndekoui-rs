pub mod data;
pub mod maintenance_clock;
pub mod notify_form;
pub mod session;

use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::ArrowUpRightIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{Session, SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::focus_ring;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::wash::Wash;

use self::data::{SERVICES, SITE, ServiceStatus};
use self::maintenance_clock::MaintenanceClock;
use self::notify_form::NotifyForm;
use self::session::{
    LOOP_AFTER_MS, NotifyAction, NotifyState, NotifyStatus, SAVE_MS, error_of, initial, reducer,
    resting, script,
};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn home_link_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .text_sm()
        .line_height(rems(1.25))
        .font_weight(FontWeight::SEMIBOLD)
}

fn status_link_look() -> Look {
    Look::new()
        .text_color(theme().primary_ink)
        .flex()
        .items_center()
        .gap_1()
        .rounded(theme().radius_sm)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.underline())
}

fn pulse_look() -> Look {
    Look::new()
        .bg(theme().info)
        .size_2()
        .animate(Animation::Pulse)
        .rounded_full()
}

const FIELD: &str = "[data-notify-field]";

const DONE: &str = "[data-notify-done]";

type NotifySession = Session<NotifyState, NotifyAction>;

const fn status_label_of(status: ServiceStatus) -> &'static str {
    match status {
        ServiceStatus::Paused => "Paused",
        ServiceStatus::ReadOnly => "Read only",
        ServiceStatus::Working => "Working",
    }
}

const fn status_variant_of(status: ServiceStatus) -> BadgeVariant {
    match status {
        ServiceStatus::Paused => BadgeVariant::Warning,
        ServiceStatus::ReadOnly => BadgeVariant::Info,
        ServiceStatus::Working => BadgeVariant::Success,
    }
}

fn paused_unless(is_in_view: bool) -> Look {
    if is_in_view {
        return Look::new();
    }
    Look::new().animation_paused()
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

async fn has_focus_in_form() -> bool {
    let script = form_has_focus_script();
    let answer = script.recv::<bool>().await;
    answer.unwrap_or_default()
}

async fn save(session: NotifySession) {
    let had_focus = has_focus_in_form().await;
    session.act(NotifyAction::Saved);
    if !had_focus {
        return;
    }
    focus_later(DONE);
}

pub struct ErrorPages03 {
    key: Key,
}

component!(ErrorPages03);
ndekoui_gpui::default_new!(ErrorPages03);

#[allow(dead_code)]
impl ErrorPages03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ErrorPages03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let kept = use_kept_height(window, cx);
        let affected_id = use_id(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let is_in_view = session.is_in_view();
        let is_saving = use_memo(window, cx, {
            let session = session.clone();
            move || session.state().status == NotifyStatus::Saving
        });
        let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let is_notify_pressed = session.pressed() == Some("notify");
        use_cleanup_effect(window, cx, {
            let session = session.clone();
            move || {
                if !is_saving() {
                    return;
                }
                let saving = {
                    let session = session.clone();
                    move || {
                        spawn(save(session));
                    }
                };
                let timer = start_timeout(saving, SAVE_MS);
                on_cleanup(move || timer.clear());
            }
        });
        let submit = {
            let session = session.clone();
            move |()| {
                let email = session.state().email;
                let is_refused = error_of(&email).is_some();
                session.act(NotifyAction::Submitted);
                if is_refused {
                    focus_later(FIELD);
                }
            }
        };
        let edit = {
            let session = session.clone();
            move |()| {
                session.act(NotifyAction::Edited);
                focus_later(FIELD);
            }
        };
        let paused = paused_unless(is_in_view);
        let own_pulse_look = cn([pulse_look(), paused]);
        let home_look = cn([home_link_look(), focus_ring()]);
        let status_look = cn([status_link_look(), focus_ring()]);
        let time_look = cn([card_look(), Look::new().relative().p_5()]);
        let list_look = cn([card_look(), Look::new().flex().flex_col().p_1()]);
        let notify_look = cn([card_look(), Look::new().p_5()]);
        ClockGate::new()
            .is_active(is_in_view)
            .child(
                div()
                    .look(
                        cn([
                            Look::new().min_h(kept.min_height()),
                            Look::new()
                                .bg(theme().background)
                                .text_color(theme().foreground)
                                .container()
                                .flex()
                                .min_h(vh(100.0))
                                .w_full()
                                .flex_col(),
                        ]),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h_16()
                                    .items_center()
                                    .gap_3()
                                    .px_4()
                                    .at_container(px(672.0), |look| look.px_8()),
                            )
                            .child(
                                html::anchor()
                                    .look(home_look)
                                    .href(SITE.home_href)
                                    .child(
                                        CompanyMark::new().seed(SITE.name).size(CompanyMarkSize::Lg),
                                    )
                                    .child(SITE.name),
                            )
                            .child(div().look(Look::new().flex_1()))
                            .child(
                                ReplayButton::new()
                                    .is_shown(can_replay)
                                    .on_replay({
                                        let session = session.clone();
                                        move |_| session.restart()
                                    })
                                    .label("Replay"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_1()
                                    .flex_col()
                                    .items_center()
                                    .px_4()
                                    .pt_4()
                                    .pb_16()
                                    .at_container(px(672.0), |look| look.pt_10()),
                            )
                            .role(Role::Main)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .w_full()
                                            .max_w(rems(36.0))
                                            .flex_col()
                                            .gap_6(),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_3())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().info_foreground)
                                                            .flex()
                                                            .items_center()
                                                            .gap_2()
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(div().look(own_pulse_look).data("aria-hidden", true))
                                                    .child("Maintenance in progress"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_2xl()
                                                            .line_height(rems(2.0))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .balance()
                                                            .at_container(
                                                                px(384.0),
                                                                |look| look.text_3xl().line_height(rems(2.25)),
                                                            ),
                                                    )
                                                    .child("We are moving Quayside to a faster database"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_sm()
                                                            .line_height(rems(1.25)),
                                                    )
                                                    .child(
                                                        "Booking is paused while every clinic calendar is copied and checked. Nothing is lost, and reminders still go out on time.",
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(time_look)
                                            .role(Role::Region)
                                            .aria_label("Time left")
                                            .child(Wash::new().color(theme().info))
                                            .child(MaintenanceClock::new()),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_2())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .items_baseline()
                                                            .justify_between()
                                                            .gap_3()
                                                            .px_1(),
                                                    )
                                                    .child(
                                                        html::tag()
                                                            .look(
                                                                Look::new()
                                                                    .text_size(px(13.0))
                                                                    .font_weight(FontWeight::MEDIUM),
                                                            )
                                                            .id(affected_id)
                                                            .child("What is affected"),
                                                    )
                                                    .child(
                                                        html::anchor()
                                                            .look(status_look)
                                                            .href(SITE.status_href)
                                                            .data("target", true)
                                                            .child("Status page")
                                                            .child(ArrowUpRightIcon::new().look(Look::new().size_3p5())),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(list_look)
                                                    .role(Role::List)
                                                    .children(
                                                        SERVICES
                                                            .iter()
                                                            .map(|service| {
                                                                div()
                                                                    .id(service.name)
                                                                    .look(
                                                                        Look::new()
                                                                            .flex()
                                                                            .items_center()
                                                                            .gap_3()
                                                                            .rounded(theme().radius_lg)
                                                                            .px_3()
                                                                            .py_2p5(),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                                                            .child(
                                                                                div()
                                                                                    .look(
                                                                                        Look::new()
                                                                                            .text_size(px(13.0))
                                                                                            .font_weight(FontWeight::MEDIUM),
                                                                                    )
                                                                                    .child(service.name),
                                                                            )
                                                                            .child(
                                                                                div()
                                                                                    .look(
                                                                                        Look::new()
                                                                                            .text_color(theme().muted_foreground)
                                                                                            .text_xs()
                                                                                            .line_height(rems(1.0)),
                                                                                    )
                                                                                    .child(service.note),
                                                                            ),
                                                                    )
                                                                    .child(
                                                                        Badge::new()
                                                                            .variant(status_variant_of(service.status))
                                                                            .child(status_label_of(service.status)),
                                                                    )
                                                            }),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(notify_look)
                                            .role(Role::Region)
                                            .aria_label("Notify me")
                                            .child(
                                                NotifyForm::new(state)
                                                    .is_pressed(is_notify_pressed)
                                                    .on_type({
                                                        let session = session.clone();
                                                        move |value: String| {
                                                            session.act(NotifyAction::Typed { value })
                                                        }
                                                    })
                                                    .on_submit(submit)
                                                    .on_edit(edit),
                                            ),
                                    ),
                            ),
                    )
                    .child(LiveRegion::new().message(message))
                    .child(session.probe())
                    .child(kept.probe()),
            )
    }
}

pub(super) fn form_has_focus_script() -> Script {
    Script::run(|item| async move {
        let has_focus = page::has_focus_inside("[data-notify-field]");
        let _ = item.send(has_focus);
    })
}
