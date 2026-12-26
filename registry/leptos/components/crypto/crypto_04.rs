use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::HistoryIcon;

use crate::components::crypto::parts::contacts::{
    AddressReport, Contact, LOOKALIKE_ADDRESS, address_report_of, contacts,
};
use crate::components::crypto::parts::panel::{
    Callout, CalloutTone, DetailRow, Illustrative, LINK_ROW, Outcome, Panel, morph_state_of,
    use_work,
};
use crate::components::crypto::parts::wallet::{
    Network, Token, network_of, token_amount_of, token_of, usd_of, value_of,
};
use crate::components::ui::address_text::short_address_of;
use crate::components::ui::amount_input::{AmountInput, number_of};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::status_orb::StatusOrbTone;

const SEND_MS: u64 = 1500;

const FEE_USD: f64 = 1.24;

const PICKS: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    To,
    Amount,
    Review,
    Sent,
}

fn step_words_of(step: Step) -> &'static str {
    match step {
        Step::To => "Step 1 of 3, who receives it",
        Step::Amount => "Step 2 of 3, how much",
        Step::Review => "Step 3 of 3, last check",
        Step::Sent => "On its way",
    }
}

fn token() -> &'static Token {
    token_of("TRN")
}

fn network() -> &'static Network {
    network_of("tarnway")
}

fn picks() -> Vec<Contact> {
    let mut picks = contacts();
    picks.truncate(PICKS);
    picks
}

fn report_tone_of(report: &AddressReport) -> CalloutTone {
    match report {
        AddressReport::Known(_) => CalloutTone::Success,
        AddressReport::Lookalike(_) => CalloutTone::Danger,
        AddressReport::New => CalloutTone::Warning,
        AddressReport::Empty | AddressReport::Invalid(_) => CalloutTone::Info,
    }
}

fn report_words_of(report: &AddressReport) -> String {
    match report {
        AddressReport::Empty => "Paste an address or pick one below.".to_string(),
        AddressReport::Invalid(problem) => format!("{problem}."),
        AddressReport::Lookalike(name) => format!(
            "This looks like {name}, but the middle is different. Someone may have planted it in your history."
        ),
        AddressReport::Known(name) => format!("This is {name}, from your address book."),
        AddressReport::New => {
            "You have never sent to this address. Compare it with the source once more.".to_string()
        }
    }
}

fn receiver_of(report: &AddressReport) -> String {
    match report {
        AddressReport::Known(name) => name.clone(),
        _ => "New address".to_string(),
    }
}

fn amount_problem_of(amount: &str) -> Option<&'static str> {
    let count = number_of(amount);
    if count <= 0.0 {
        return None;
    }
    if count > token().balance {
        return Some("Not enough TRN");
    }
    let cost = count * token().price + FEE_USD;
    let is_too_much = cost > value_of(token());
    is_too_much.then_some("Keep a little TRN aside for the network fee")
}

fn can_review(amount: &str) -> bool {
    let has_amount = number_of(amount) > 0.0;
    let has_problem = amount_problem_of(amount).is_some();
    has_amount && !has_problem
}

fn most_to_send() -> f64 {
    let fee = FEE_USD / token().price;
    token().balance - fee
}

fn sent_words_of(amount: &str, receiver: &str) -> String {
    let sent = token_amount_of(number_of(amount), "TRN");
    format!("{sent} to {receiver}. It is final in about 2 minutes.")
}

fn pick_row(
    name: String,
    address: String,
    icon: AnyView,
    on_pick: Callback<String>,
) -> impl IntoView {
    let short = short_address_of(&address);
    view! {
        <button type="button" class=LINK_ROW on:click=move |_| on_pick.run(address.clone())>
            {icon}
            <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{name}</span>
            <span class="text-muted-foreground font-mono text-xs">{short}</span>
        </button>
    }
}

fn contact_row(contact: Contact, on_pick: Callback<String>) -> impl IntoView {
    let seed = contact.name.clone();
    let icon = view! { <Avatar seed=seed class="size-6" /> }.into_any();
    pick_row(contact.name, contact.address, icon, on_pick)
}

fn dust_row(on_pick: Callback<String>) -> impl IntoView {
    let icon = view! { <HistoryIcon class="text-muted-foreground mx-1 size-4 shrink-0" /> };
    let name = "Last received dust".to_string();
    let address = LOOKALIKE_ADDRESS.to_string();
    pick_row(name, address, icon.into_any(), on_pick)
}

#[component]
pub fn Crypto04() -> impl IntoView {
    let step = RwSignal::new(Step::To);
    let address = RwSignal::new(String::new());
    let amount = RwSignal::new(String::new());
    let is_sending = RwSignal::new(false);
    let report = Memo::new(move |_| address_report_of(&address.get(), network()));
    let cannot_continue = Signal::derive(move || !report.get().can_continue());
    let problem = move || amount_problem_of(&amount.get());
    let has_problem = Signal::derive(move || problem().is_some());
    let cannot_review = Signal::derive(move || !can_review(&amount.get()));
    let sent = move || token_amount_of(number_of(&amount.get()), "TRN");
    let worth = move || usd_of(number_of(&amount.get()) * token().price);
    let receiver = move || receiver_of(&report.get());
    let hint = Signal::derive(move || step_words_of(step.get()).to_string());
    let state = Signal::derive(move || morph_state_of(is_sending.get()));
    let labels =
        Signal::derive(move || MorphLabels::new(format!("Send {}", sent()), "Sending", "Sent"));

    use_work(is_sending, SEND_MS, move || step.set(Step::Sent));

    let pick = Callback::new(move |picked: String| address.set(picked));
    let go_to = move |next: Step| Callback::new(move |_: ev::MouseEvent| step.set(next));
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        if report.get_untracked().can_continue() {
            step.set(Step::Amount);
        }
    };
    let send = Callback::new(move |_: ev::MouseEvent| is_sending.set(true));
    let restart = Callback::new(move |_: ev::MouseEvent| {
        address.set(String::new());
        amount.set(String::new());
        step.set(Step::To);
    });

    let to_view = move || {
        let tone = Signal::derive(move || report_tone_of(&report.get()));
        let rows = picks()
            .into_iter()
            .map(move |contact| contact_row(contact, pick));
        view! {
            <form class="flex flex-col gap-4" on:submit=submit>
                <Field class="gap-1.5">
                    <FieldLabel>"To"</FieldLabel>
                    <Input
                        attr:placeholder="trn1…"
                        attr:autocomplete="off"
                        attr:spellcheck="false"
                        class="font-mono"
                        value=address
                        on_value_change=move |next: String| address.set(next)
                    />
                </Field>
                <div aria-live="polite">
                    <Callout tone=tone>{move || report_words_of(&report.get())}</Callout>
                </div>
                <div class="-mx-2.5 flex flex-col gap-0.5">
                    {rows.collect_view()} {dust_row(pick)}
                </div>
                <Button
                    r#type="submit"
                    size=ButtonSize::Lg
                    class="w-full"
                    disabled=cannot_continue
                >
                    "Choose the amount"
                </Button>
            </form>
        }
    };
    let amount_view = move || {
        view! {
            <AmountInput
                class="py-4"
                label="Amount to send"
                value=amount
                on_value_change=move |next: String| amount.set(next)
                symbol="TRN"
                price=token().price
                balance=most_to_send()
                invalid=has_problem
            />
            <p aria-live="polite" class="text-muted-foreground text-center text-xs">
                {move || problem().unwrap_or("Goes out on Tarnway")}
            </p>
            <div class="flex gap-2">
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Lg
                    on_click=go_to(Step::To)
                >
                    "Back"
                </Button>
                <Button
                    size=ButtonSize::Lg
                    class="flex-1"
                    disabled=cannot_review
                    on_click=go_to(Step::Review)
                >
                    "Review"
                </Button>
            </div>
            <Illustrative />
        }
    };
    let review_view = move || {
        view! {
            <div class="flex flex-col gap-2.5">
                <DetailRow label="Amount">{sent}</DetailRow>
                <DetailRow label="Worth">{worth}</DetailRow>
                <DetailRow label="To">{receiver}</DetailRow>
                <DetailRow label="Network fee">{usd_of(FEE_USD)}</DetailRow>
            </div>
            <p class="bg-foreground/[0.03] rounded-lg p-3 font-mono text-[13px] break-all">
                {move || address.get()}
            </p>
            <Callout tone=CalloutTone::Warning>
                "Nobody can bring this back once it is sent. Read the address in full first."
            </Callout>
            <div class="flex gap-2">
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Lg
                    disabled=is_sending
                    on_click=go_to(Step::Amount)
                >
                    "Back"
                </Button>
                <MorphButton
                    state=state
                    labels=labels
                    size=ButtonSize::Lg
                    class="flex-1"
                    on_click=send
                />
            </div>
        }
    };
    let sent_view = move || {
        let words = sent_words_of(&amount.get_untracked(), &receiver());
        view! {
            <Outcome tone=StatusOrbTone::Success title="Transfer sent" text=words>
                <Button variant=ButtonVariant::Outline on_click=restart>
                    "Send another transfer"
                </Button>
            </Outcome>
        }
    };
    let body = move || match step.get() {
        Step::To => to_view().into_any(),
        Step::Amount => amount_view().into_any(),
        Step::Review => review_view().into_any(),
        Step::Sent => untrack(sent_view).into_any(),
    };

    view! {
        <Panel title="Send TRN" hint=hint>
            {body}
        </Panel>
    }
}
