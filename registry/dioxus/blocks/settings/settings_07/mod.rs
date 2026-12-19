pub mod data;
pub mod invoices;
pub mod payment_method;
pub mod plan_card;
pub mod session;
pub mod settings_frame;
pub mod usage_meters;

use dioxus::prelude::*;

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

/// The address of a saved file lives long enough for the browser to start the download.
const RELEASE_FILE_AFTER_MS: u64 = 1000;

const CHANGE_PLAN: &str = "[data-change-plan]";

const KEEP_PLAN: &str = "[data-keep-plan]";

const PLAN_END: &str = "[data-plan-end]";

const UPDATE_CARD: &str = "[data-update-card]";

const SAMPLE_NOTE: &str = "A sample invoice from a component preview. Illustrative figures.";

/// Writes the file from what Rust sends and hands it to the browser, as React's `saveFile`
/// does, then releases its address.
const SAVE_SCRIPT: &str = r#"
const [fileName, text, releaseAfter] = await dioxus.recv();
const file = new Blob([text], { type: "text/plain" });
const address = URL.createObjectURL(file);
const link = document.createElement("a");
link.href = address;
link.download = fileName;
link.click();
window.setTimeout(() => URL.revokeObjectURL(address), releaseAfter);
"#;

/// Where the script below takes the block's autoplay mark.
const MARK_SLOT: &str = "__MARK__";

/// Where the script below takes the selector of what it focuses.
const SELECTOR_SLOT: &str = "__SELECTOR__";

/// Focuses what the selector finds in the block once the page has drawn it. A script moves the
/// focus, since Dioxus desktop and mobile run Rust outside the page.
const FOCUS_LATER: &str = r#"
requestAnimationFrame(() => {
  const target = document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"] ${__SELECTOR__}`);
  target?.focus();
});
"#;

fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let mark = format!("{mark:?}");
    let selector = format!("{selector:?}");
    let source = FOCUS_LATER.replace(MARK_SLOT, &mark);
    let source = source.replace(SELECTOR_SLOT, &selector);
    let _ = document::eval(&source);
}

fn plan_selector_of(plan_id: PlanId) -> String {
    format!("[data-plan=\"{}\"]", plan_id.value())
}

fn card_field_selector_of(field: CardField) -> String {
    format!("[data-card-field=\"{}\"]", field.value())
}

/// The file a person saves: the invoice in words, marked as a sample.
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

/// Nothing calls a network: the invoice is written in the page and handed to the browser.
fn save_file(invoice: &Invoice) {
    let text = invoice_text_of(invoice);
    let file_name = format!("{}.txt", invoice.id);
    let file = (file_name, text, RELEASE_FILE_AFTER_MS);
    let script = document::eval(SAVE_SCRIPT);
    let _ = script.send(file);
}

/// Billing for a workspace: the plan changes or cancels in place, the meters follow the plan,
/// invoices download as files and a new card is checked before it is saved.
#[component]
pub fn Settings07() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let timeouts = use_timeouts();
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

    let toggle_chooser = move |_: ()| {
        let current = session.state();
        session.act(BillingAction::ChooserToggled);
        if current.is_choosing_plan {
            focus_later(session.mark(), CHANGE_PLAN);
            return;
        }
        let selector = plan_selector_of(current.plan_id);
        focus_later(session.mark(), &selector);
    };

    let pick_plan = move |plan_id: PlanId| session.act(BillingAction::PlanPicked { plan_id });

    let finish_switch = move || {
        session.act(BillingAction::PlanSwitched);
        focus_later(session.mark(), CHANGE_PLAN);
    };

    let switch_plan = move |_: ()| {
        let current = session.state();
        let after = reducer(&current, &BillingAction::SwitchPressed);
        session.act(BillingAction::SwitchPressed);
        if after.is_switching_plan {
            timeouts.schedule(finish_switch, SWITCH_MS);
        }
    };

    let ask_cancel = move |_: ()| {
        session.act(BillingAction::CancelAsked);
        focus_later(session.mark(), KEEP_PLAN);
    };

    let keep_plan = move |_: ()| {
        session.act(BillingAction::CancelKept);
        focus_later(session.mark(), PLAN_END);
    };

    let confirm_cancel = move |_: ()| {
        session.act(BillingAction::CancelConfirmed);
        focus_later(session.mark(), PLAN_END);
    };

    let resume = move |_: ()| session.act(BillingAction::Resumed);

    let toggle_card = move |_: ()| {
        let was_open = session.state().is_editing_card;
        session.act(BillingAction::CardEditToggled);
        if was_open {
            focus_later(session.mark(), UPDATE_CARD);
            return;
        }
        let selector = card_field_selector_of(CardField::Number);
        focus_later(session.mark(), &selector);
    };

    let finish_card_save = move || {
        session.act(BillingAction::CardSaved);
        focus_later(session.mark(), UPDATE_CARD);
    };

    let save_card = move |_: ()| {
        let current = session.state();
        let after = reducer(&current, &BillingAction::CardSavePressed);
        session.act(BillingAction::CardSavePressed);
        if after.is_saving_card {
            timeouts.schedule(finish_card_save, SAVE_CARD_MS);
            return;
        }
        if let Some(field) = first_card_error_of(&after.card_errors) {
            let selector = card_field_selector_of(field);
            focus_later(session.mark(), &selector);
        }
    };

    let download = move |invoice: Invoice| {
        let id = invoice.id;
        let ready_again_after = DOWNLOAD_MS + DOWNLOADED_MS;
        session.act(BillingAction::DownloadStarted { id });
        timeouts.schedule(
            move || {
                session.act(BillingAction::DownloadDone { id });
                save_file(&invoice);
            },
            DOWNLOAD_MS,
        );
        timeouts.schedule(
            move || session.act(BillingAction::DownloadFaded { id }),
            ready_again_after,
        );
    };

    // A change on its way belongs to the round it was asked for in.
    let replay = move |_: ()| {
        timeouts.clear_all();
        session.restart();
    };

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            SettingsFrame {
                mark: session.mark(),
                on_mounted: move |event| session.on_mounted(event),
                title: "Billing",
                line: frame_line,
                aside: rsx! {
                    ReplayButton { is_shown: can_replay, on_replay: replay, label: "Replay" }
                },
                SettingsSection { title: "Plan",
                    PlanCard {
                        state: state.clone(),
                        pressed,
                        on_toggle_chooser: toggle_chooser,
                        on_pick: pick_plan,
                        on_switch: switch_plan,
                        on_ask_cancel: ask_cancel,
                        on_keep: keep_plan,
                        on_confirm_cancel: confirm_cancel,
                        on_resume: resume,
                    }
                }
                SettingsSection {
                    title: "Usage this month",
                    line: rsx! {
                        span { class: "flex flex-wrap items-center gap-x-1.5 gap-y-1",
                            "{resets_line}"
                            Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                        }
                    },
                    UsageMeters { plan_id: state.plan_id, used: state.used }
                }
                SettingsSection {
                    title: "Invoices",
                    line: rsx! { "Sent to billing@tidewell.example" },
                    Invoices {
                        downloads: state.downloads.clone(),
                        pressed,
                        on_download: download,
                    }
                }
                SettingsSection { title: "Payment method",
                    PaymentMethod {
                        state: state.clone(),
                        on_action: move |action: BillingAction| session.act(action),
                        on_toggle: toggle_card,
                        on_save: save_card,
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
