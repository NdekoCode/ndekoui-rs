pub mod data;
pub mod invoices;
pub mod payment_method;
pub mod plan_card;
pub mod session;
pub mod settings_frame;
pub mod usage_meters;

use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{Invoice, PlanId, USAGE_RESETS_ON, WORKSPACE_NAME};
use self::invoices::{Invoices, dollars_of};
use self::payment_method::PaymentMethod;
use self::plan_card::PlanCard;
use self::session::{
    BillingAction, CardField, DOWNLOAD_MS, DOWNLOADED_MS, LOOP_AFTER_MS, SAVE_CARD_MS, SWITCH_MS,
    first_card_error_of, initial, reducer, resting, script,
};
use self::settings_frame::{SettingsFrame, SettingsSection};
use self::usage_meters::UsageMeters;

const CHANGE_PLAN: &str = "[data-change-plan]";

const KEEP_PLAN: &str = "[data-keep-plan]";

const PLAN_END: &str = "[data-plan-end]";

const UPDATE_CARD: &str = "[data-update-card]";

const SAMPLE_NOTE: &str = "A sample invoice from a component preview. Illustrative figures.";

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

fn plan_selector_of(plan_id: PlanId) -> String {
    format!("[data-plan=\"{}\"]", plan_id.value())
}

fn card_field_selector_of(field: CardField) -> String {
    format!("[data-card-field=\"{}\"]", field.value())
}

fn invoice_text_of(invoice: &Invoice) -> String {
    let total = dollars_of(invoice.amount);
    let mut lines = vec![
        WORKSPACE_NAME.to_string(),
        format!("Invoice {}, {}", invoice.id, invoice.date),
        String::new(),
    ];
    let items = invoice.lines.iter().map(|line| line.to_string());
    lines.extend(items);
    lines.push(String::new());
    lines.push(format!("Total: {total}"));
    lines.push(format!("Status: {}", invoice.status.value()));
    lines.push(String::new());
    lines.push(SAMPLE_NOTE.to_string());
    lines.join("\n")
}

fn save_file(invoice: &Invoice) {
    let text = invoice_text_of(invoice);
    let file_name = format!("{}.txt", invoice.id);
    page::download(file_name, text);
}

pub struct Settings07 {
    key: Key,
}

component!(Settings07);
ndekoui_gpui::default_new!(Settings07);

#[allow(dead_code)]
impl Settings07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Settings07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let timeouts = use_timeouts(window, cx);
        let state = session.state();
        let pressed = session.pressed();
        let is_autoplaying = session.is_autoplaying();
        let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
        let is_finished = session.is_finished();
        let can_replay = is_finished && !is_autoplaying;
        let frame_line = format!(
            "The plan of {WORKSPACE_NAME}, what it used this month, its invoices and the card that pays them."
        );
        let resets_line = format!("Resets on {USAGE_RESETS_ON}");

        let toggle_chooser = {
            let session = session.clone();
            move |_: ()| {
                let current = session.state();
                session.act(BillingAction::ChooserToggled);
                if current.is_choosing_plan {
                    focus_later(CHANGE_PLAN);
                    return;
                }
                let selector = plan_selector_of(current.plan_id);
                focus_later(&selector);
            }
        };

        let pick_plan = {
            let session = session.clone();
            move |plan_id: PlanId| session.act(BillingAction::PlanPicked { plan_id })
        };

        let finish_switch = {
            let session = session.clone();
            move || {
                session.act(BillingAction::PlanSwitched);
                focus_later(CHANGE_PLAN);
            }
        };

        let switch_plan = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |_: ()| {
                let current = session.state();
                let after = reducer(&current, &BillingAction::SwitchPressed);
                session.act(BillingAction::SwitchPressed);
                if after.is_switching_plan {
                    timeouts.schedule(finish_switch, SWITCH_MS);
                }
            }
        };

        let ask_cancel = {
            let session = session.clone();
            move |_: ()| {
                session.act(BillingAction::CancelAsked);
                focus_later(KEEP_PLAN);
            }
        };

        let keep_plan = {
            let session = session.clone();
            move |_: ()| {
                session.act(BillingAction::CancelKept);
                focus_later(PLAN_END);
            }
        };

        let confirm_cancel = {
            let session = session.clone();
            move |_: ()| {
                session.act(BillingAction::CancelConfirmed);
                focus_later(PLAN_END);
            }
        };

        let resume = {
            let session = session.clone();
            move |_: ()| session.act(BillingAction::Resumed)
        };

        let toggle_card = {
            let session = session.clone();
            move |_: ()| {
                let was_open = session.state().is_editing_card;
                session.act(BillingAction::CardEditToggled);
                if was_open {
                    focus_later(UPDATE_CARD);
                    return;
                }
                let selector = card_field_selector_of(CardField::Number);
                focus_later(&selector);
            }
        };

        let finish_card_save = {
            let session = session.clone();
            move || {
                session.act(BillingAction::CardSaved);
                focus_later(UPDATE_CARD);
            }
        };

        let save_card = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |_: ()| {
                let current = session.state();
                let after = reducer(&current, &BillingAction::CardSavePressed);
                session.act(BillingAction::CardSavePressed);
                if after.is_saving_card {
                    timeouts.schedule(finish_card_save, SAVE_CARD_MS);
                    return;
                }
                if let Some(field) = first_card_error_of(&after.card_errors) {
                    let selector = card_field_selector_of(field);
                    focus_later(&selector);
                }
            }
        };

        let download = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |invoice: Invoice| {
                let id = invoice.id;
                let ready_again_after = DOWNLOAD_MS + DOWNLOADED_MS;
                session.act(BillingAction::DownloadStarted { id });
                timeouts.schedule(
                    {
                        let id = id;
                        let session = session.clone();
                        move || {
                            session.act(BillingAction::DownloadDone { id });
                            save_file(&invoice);
                        }
                    },
                    DOWNLOAD_MS,
                );
                timeouts.schedule(
                    {
                        let session = session.clone();
                        move || session.act(BillingAction::DownloadFaded { id })
                    },
                    ready_again_after,
                );
            }
        };

        let replay = {
            let session = session.clone();
            move |_: ()| {
                timeouts.clear_all();
                session.restart();
            }
        };

        ClockGate::new().is_active(session.is_in_view()).child(
            SettingsFrame::new()
                .probe(session.probe())
                .title("Billing")
                .line(frame_line)
                .aside(
                    ReplayButton::new()
                        .is_shown(can_replay)
                        .on_replay(replay)
                        .label("Replay")
                        .into_any_element(),
                )
                .child(
                    SettingsSection::new().title("Plan").child(
                        PlanCard::new(state.clone())
                            .pressed(pressed)
                            .on_toggle_chooser(toggle_chooser)
                            .on_pick(pick_plan)
                            .on_switch(switch_plan)
                            .on_ask_cancel(ask_cancel)
                            .on_keep(keep_plan)
                            .on_confirm_cancel(confirm_cancel)
                            .on_resume(resume),
                    ),
                )
                .child(
                    SettingsSection::new()
                        .title("Usage this month")
                        .line(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap_x_1p5()
                                        .gap_y_1(),
                                )
                                .child(resets_line)
                                .child(
                                    Badge::new()
                                        .variant(BadgeVariant::Secondary)
                                        .child("Illustrative"),
                                )
                                .into_any_element(),
                        )
                        .child(UsageMeters::new(state.plan_id, state.used)),
                )
                .child(
                    SettingsSection::new()
                        .title("Invoices")
                        .line("Sent to billing@tidewell.example".into_any_element())
                        .child(
                            Invoices::new()
                                .downloads(state.downloads.clone())
                                .pressed(pressed)
                                .on_download(download),
                        ),
                )
                .child(
                    SettingsSection::new().title("Payment method").child(
                        PaymentMethod::new(state.clone())
                            .on_action(move |action: BillingAction| session.act(action))
                            .on_toggle(toggle_card)
                            .on_save(save_card),
                    ),
                )
                .child(LiveRegion::new().message(message)),
        )
    }
}
