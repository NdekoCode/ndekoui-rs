use gpui::Empty;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::HistoryIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::crypto::parts::contacts::{
    AddressReport, Contact, LOOKALIKE_ADDRESS, address_report_of, contacts,
};
use crate::components::crypto::parts::panel::{
    Callout, CalloutTone, DetailRow, Illustrative, Outcome, Panel, link_row_look, morph_state_of,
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
        AddressReport::Lookalike(name) => {
            format!(
                "This looks like {name}, but the middle is different. Someone may have planted it in your history."
            )
        }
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

struct PickRow {
    key: Key,
    name: String,
    address: String,
    icon: AnyElement,
    on_pick: EventHandler<String>,
}

component!(PickRow);

impl PickRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
            address: String::new(),
            icon: Empty.into_any_element(),
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn address(mut self, address: impl Into<String>) -> Self {
        self.address = address.into();
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = icon.into_any_element();
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(String) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for PickRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            name,
            address,
            icon,
            on_pick,
            ..
        } = self;

        let short = short_address_of(&address);
        html::button()
            .look(link_row_look())
            .on_click(move |_| on_pick.call(address.clone()))
            .child(icon)
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(name),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .font_family(MONO)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(short),
            )
    }
}

pub struct Crypto04 {
    key: Key,
}

component!(Crypto04);
ndekoui_gpui::default_new!(Crypto04);

#[allow(dead_code)]
impl Crypto04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::To);
        let address = use_signal(window, cx, String::new);
        let amount = use_signal(window, cx, String::new);
        let is_sending = use_signal(window, cx, || false);
        let report = address_report_of(&address(), network());
        let can_continue = report.can_continue();
        let receiver = receiver_of(&report);
        let problem = amount_problem_of(&amount());
        let problem_words = problem.unwrap_or("Goes out on Tarnway");
        let sent = token_amount_of(number_of(&amount()), "TRN");
        let worth = usd_of(number_of(&amount()) * token().price);

        use_work(window, cx, is_sending, SEND_MS, {
            let step = step.clone();
            move || step.set(Step::Sent)
        });

        let restart = {
            let address = address.clone();
            let amount = amount.clone();
            let step = step.clone();
            move |_| {
                address.set(String::new());
                amount.set(String::new());
                step.set(Step::To);
            }
        };

        Panel::new()
            .title("Send TRN")
            .hint(step_words_of(step()))
            .child(match step() {
            Step::To => control::form(
                {
                    let can_continue = can_continue.clone();
                    move |_: FormEvent| {
                        prevent_default();
                        if can_continue {
                            step.set(Step::Amount);
                        }
                    }
                },
                div()
                    .look(Look::new().flex().flex_col().gap_4())
                    .child(
                        Field::new()
                            .look(Look::new().gap_1p5())
                            .child(FieldLabel::new().child("To"))
                            .child(
                                Input::new()
                                    .look(Look::new().font_family(MONO))
                                    .placeholder("trn1…")
                                    .value(address())
                                    .on_value_change({
                                        let address = address.clone();
                                        move |next: String| address.set(next)
                                    }),
                            ),
                    )
                    .child(
                        div().child(
                            Callout::new()
                                .tone(report_tone_of(&report))
                                .child(report_words_of(&report)),
                        ),
                    )
                    .child(
                        div()
                            .look(Look::new().mx_neg_2p5().flex().flex_col().gap_0p5())
                            .children(picks().into_iter().map(|contact| {
                                PickRow::new()
                                    .key(contact.address.clone())
                                    .name(contact.name.clone())
                                    .address(contact.address.clone())
                                    .icon(
                                        Avatar::new()
                                            .look(Look::new().size_6())
                                            .seed(contact.name.clone())
                                            .into_any_element(),
                                    )
                                    .on_pick({
                                        let address = address.clone();
                                        move |picked: String| address.set(picked)
                                    })
                            }))
                            .child(
                                PickRow::new()
                                    .name("Last received dust")
                                    .address(LOOKALIKE_ADDRESS)
                                    .icon(
                                        HistoryIcon::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .mx_1()
                                                    .size_4()
                                                    .flex_shrink_0(),
                                            )
                                            .into_any_element(),
                                    )
                                    .on_pick(move |picked: String| address.set(picked)),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .r#type("submit")
                            .size(ButtonSize::Lg)
                            .disabled(!can_continue)
                            .child("Choose the amount"),
                    ),
            )
            .into_any_element(),
            Step::Amount => Roots::new()
                .child(
                    AmountInput::new()
                        .look(Look::new().py_4())
                        .label("Amount to send")
                        .value(amount())
                        .on_value_change({
                            let amount = amount.clone();
                            move |next: String| amount.set(next)
                        })
                        .symbol("TRN")
                        .price(token().price)
                        .balance(most_to_send())
                        .invalid(problem.is_some()),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_center()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(problem_words),
                )
                .child(
                    div()
                        .look(Look::new().flex().gap_2())
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Lg)
                                .on_click({
                                    let step = step.clone();
                                    move |_| step.set(Step::To)
                                })
                                .child("Back"),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().flex_1())
                                .size(ButtonSize::Lg)
                                .disabled(!can_review(&amount()))
                                .on_click(move |_| step.set(Step::Review))
                                .child("Review"),
                        ),
                )
                .child(Illustrative::new())
                .into_any_element(),
            Step::Review => Roots::new()
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_2p5())
                        .child(DetailRow::new().label("Amount").child(sent.clone()))
                        .child(DetailRow::new().label("Worth").child(worth))
                        .child(DetailRow::new().label("To").child(receiver))
                        .child(DetailRow::new().label("Network fee").child(usd_of(FEE_USD))),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.03))
                                .rounded(theme().radius_lg)
                                .p_3()
                                .font_family(MONO)
                                .text_size(px(13.0)),
                        )
                        .child(address.to_string()),
                )
                .child(Callout::new().tone(CalloutTone::Warning).child(
                    "Nobody can bring this back once it is sent. Read the address in full first.",
                ))
                .child(
                    div()
                        .look(Look::new().flex().gap_2())
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Lg)
                                .disabled(is_sending())
                                .on_click(move |_| step.set(Step::Amount))
                                .child("Back"),
                        )
                        .child(
                            MorphButton::new()
                                .look(Look::new().flex_1())
                                .state(morph_state_of(is_sending()))
                                .labels(MorphLabels::new(format!("Send {sent}"), "Sending", "Sent"))
                                .size(ButtonSize::Lg)
                                .on_click(move |_| is_sending.set(true)),
                        ),
                )
                .into_any_element(),
            Step::Sent => Outcome::new(StatusOrbTone::Success)
                .title("Transfer sent")
                .text(sent_words_of(&amount(), &receiver))
                .child(
                    Button::new()
                        .variant(ButtonVariant::Outline)
                        .on_click(restart)
                        .child("Send another transfer"),
                )
                .into_any_element(),
        })
    }
}
