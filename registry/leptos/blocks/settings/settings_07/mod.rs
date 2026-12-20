pub mod data;
pub mod invoices;
pub mod payment_method;
pub mod plan_card;
pub mod session;
pub mod settings_frame;
pub mod usage_meters;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::Array;
use leptos::web_sys::{Blob, BlobPropertyBag, HtmlElement, Url};

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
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

const TEXT_TYPE: &str = "text/plain";

const CHANGE_PLAN: &str = "[data-change-plan]";

const KEEP_PLAN: &str = "[data-keep-plan]";

const PLAN_END: &str = "[data-plan-end]";

const UPDATE_CARD: &str = "[data-update-card]";

const SAMPLE_NOTE: &str = "A sample invoice from a component preview. Illustrative figures.";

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

/// `URL.createObjectURL(new Blob([text], { type }))`.
fn text_url_of(text: &str) -> Option<String> {
    let part = JsValue::from_str(text);
    let parts = Array::of1(&part);
    let options = BlobPropertyBag::new();
    options.set_type(TEXT_TYPE);
    let file = Blob::new_with_str_sequence_and_options(&parts, &options).ok()?;
    Url::create_object_url_with_blob(&file).ok()
}

/// Nothing calls a network: the invoice is written in the page and handed to the browser.
fn save_file(invoice: &Invoice, timeouts: Timeouts) {
    let text = invoice_text_of(invoice);
    let Some(address) = text_url_of(&text) else {
        return;
    };
    let file_name = format!("{}.txt", invoice.id);
    let link = document().create_element("a");
    let Ok(link) = link else {
        return;
    };
    let _ = link.set_attribute("href", &address);
    let _ = link.set_attribute("download", &file_name);
    let link = link.dyn_into::<HtmlElement>();
    let Ok(link) = link else {
        return;
    };
    link.click();
    timeouts.schedule(
        move || {
            let _ = Url::revoke_object_url(&address);
        },
        RELEASE_FILE_AFTER_MS,
    );
}

fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let Ok(Some(target)) = root.query_selector(selector) else {
        return;
    };
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

/// Focuses what `selector` finds in the block once the page has drawn it.
fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || focus_in(root, &selector));
}

/// Billing for a workspace: the plan changes or cancels in place, the meters follow the plan,
/// invoices download as files and a new card is checked before it is saved.
#[component]
pub fn Settings07() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let root = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let timeouts = use_timeouts();
    let message = Signal::derive(move || {
        let spoken = state.with(|state| state.spoken.clone());
        let is_demonstrating = is_autoplaying.get();
        spoken_unless(is_demonstrating, &spoken).to_string()
    });
    let can_replay = Signal::derive(move || {
        let finished = is_finished.get();
        let autoplaying = is_autoplaying.get();
        finished && !autoplaying
    });
    let plan_id = Signal::derive(move || state.with(|state| state.plan_id));
    let used = Signal::derive(move || state.with(|state| state.used));
    let downloads = Signal::derive(move || state.with(|state| state.downloads.clone()));
    let frame_line = format!(
        "The plan of {WORKSPACE_NAME}, what it used this month, its invoices and the card that pays them."
    );
    let after_of =
        move |action: BillingAction| state.with_untracked(|state| reducer(state, &action));

    let toggle_chooser = Callback::new(move |()| {
        let was_open = state.with_untracked(|state| state.is_choosing_plan);
        let current = state.with_untracked(|state| state.plan_id);
        act.run(BillingAction::ChooserToggled);
        if was_open {
            focus_later(root, CHANGE_PLAN.to_string());
            return;
        }
        focus_later(root, plan_selector_of(current));
    });

    let pick_plan = Callback::new(move |plan_id: PlanId| {
        act.run(BillingAction::PlanPicked { plan_id });
    });

    let finish_switch = move || {
        act.run(BillingAction::PlanSwitched);
        focus_later(root, CHANGE_PLAN.to_string());
    };

    let switch_plan = Callback::new(move |()| {
        let after = after_of(BillingAction::SwitchPressed);
        act.run(BillingAction::SwitchPressed);
        if after.is_switching_plan {
            timeouts.schedule(finish_switch, SWITCH_MS);
        }
    });

    let ask_cancel = Callback::new(move |()| {
        act.run(BillingAction::CancelAsked);
        focus_later(root, KEEP_PLAN.to_string());
    });

    let keep_plan = Callback::new(move |()| {
        act.run(BillingAction::CancelKept);
        focus_later(root, PLAN_END.to_string());
    });

    let confirm_cancel = Callback::new(move |()| {
        act.run(BillingAction::CancelConfirmed);
        focus_later(root, PLAN_END.to_string());
    });

    let resume = Callback::new(move |()| act.run(BillingAction::Resumed));

    let toggle_card = Callback::new(move |()| {
        let was_open = state.with_untracked(|state| state.is_editing_card);
        act.run(BillingAction::CardEditToggled);
        if was_open {
            focus_later(root, UPDATE_CARD.to_string());
            return;
        }
        focus_later(root, card_field_selector_of(CardField::Number));
    });

    let finish_card_save = move || {
        act.run(BillingAction::CardSaved);
        focus_later(root, UPDATE_CARD.to_string());
    };

    let save_card = Callback::new(move |()| {
        let after = after_of(BillingAction::CardSavePressed);
        act.run(BillingAction::CardSavePressed);
        if after.is_saving_card {
            timeouts.schedule(finish_card_save, SAVE_CARD_MS);
            return;
        }
        if let Some(field) = first_card_error_of(&after.card_errors) {
            focus_later(root, card_field_selector_of(field));
        }
    });

    let download = Callback::new(move |invoice: Invoice| {
        let id = invoice.id;
        let ready_again_after = DOWNLOAD_MS + DOWNLOADED_MS;
        act.run(BillingAction::DownloadStarted { id });
        timeouts.schedule(
            move || {
                act.run(BillingAction::DownloadDone { id });
                save_file(&invoice, timeouts);
            },
            DOWNLOAD_MS,
        );
        timeouts.schedule(
            move || act.run(BillingAction::DownloadFaded { id }),
            ready_again_after,
        );
    });

    // A change on its way belongs to the round it was asked for in.
    let replay = Callback::new(move |()| {
        timeouts.clear_all();
        restart.run(());
    });

    let usage_line = move || {
        view! {
            <span class="flex flex-wrap items-center gap-x-1.5 gap-y-1">
                {format!("Resets on {USAGE_RESETS_ON}")}
                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
            </span>
        }
    };

    view! {
        <ClockGate is_active=session.is_in_view>
            <SettingsFrame
                node_ref=root
                title="Billing"
                line=frame_line
                aside=move || view! { <ReplayButton is_shown=can_replay on_replay=replay label="Replay" /> }
            >
                <SettingsSection title="Plan">
                    <PlanCard
                        state=state
                        pressed=pressed
                        on_toggle_chooser=toggle_chooser
                        on_pick=pick_plan
                        on_switch=switch_plan
                        on_ask_cancel=ask_cancel
                        on_keep=keep_plan
                        on_confirm_cancel=confirm_cancel
                        on_resume=resume
                    />
                </SettingsSection>
                <SettingsSection title="Usage this month" line=usage_line>
                    <UsageMeters plan_id=plan_id used=used />
                </SettingsSection>
                <SettingsSection title="Invoices" line=|| "Sent to billing@tidewell.example">
                    <Invoices downloads=downloads pressed=pressed on_download=download />
                </SettingsSection>
                <SettingsSection title="Payment method">
                    <PaymentMethod
                        state=state
                        on_action=act
                        on_toggle=toggle_card
                        on_save=save_card
                    />
                </SettingsSection>
                <LiveRegion message=message />
            </SettingsFrame>
        </ClockGate>
    }
}
