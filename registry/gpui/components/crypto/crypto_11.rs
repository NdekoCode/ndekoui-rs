use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{
    ArrowLeftRightIcon, CircleCheckIcon, CircleDashedIcon, LoaderCircleIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::crypto::parts::confirm::Confirm;
use crate::components::crypto::parts::panel::{DetailRow, Illustrative, Outcome, Panel};
use crate::components::crypto::parts::wallet::{
    NETWORKS, Token, minutes_of, network_of, token_amount_of, token_of, usd_of,
};
use crate::components::ui::amount_input::{AmountInput, number_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::status_orb::StatusOrbTone;
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

const LEG_MS: u64 = 1300;

const LEGS: [&str; 3] = [
    "Lock on the first network",
    "Checked by the bridge",
    "Release on the second",
];

const BRIDGE_SHARE: f64 = 0.0015;

fn leg_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_2p5()
        .text_size(px(13.0))
        .svg_look(|look| look.size_4().flex_shrink_0())
}

fn items() -> Vec<ItemLabel> {
    NETWORKS
        .iter()
        .map(|network| ItemLabel::new(network.id, network.name))
        .collect()
}

fn token() -> &'static Token {
    token_of("OXD")
}

fn fee_of(from: &str, to: &str, amount: f64) -> f64 {
    let network_fees = network_of(from).fee_usd + network_of(to).fee_usd;
    network_fees + amount * BRIDGE_SHARE
}

fn arriving_of(from: &str, to: &str, amount: f64) -> f64 {
    let left = amount - fee_of(from, to, amount);
    left.max(0.0)
}

fn wait_of(from: &str, to: &str) -> String {
    let minutes = network_of(from).minutes + network_of(to).minutes + 1;
    minutes_of(minutes)
}

fn problem_of(from: &str, to: &str, amount: f64) -> Option<&'static str> {
    if from == to {
        return Some("Pick two different networks");
    }
    if amount <= 0.0 {
        return Some("Enter an amount");
    }
    if amount > token().balance {
        return Some("Not enough OXD");
    }
    let is_eaten = arriving_of(from, to, amount) <= 0.0;
    is_eaten.then_some("The fees are higher than the amount")
}

fn action_of(problem: Option<&'static str>, to: &str) -> String {
    if let Some(problem) = problem {
        return problem.to_string();
    }
    format!("Bridge to {}", network_of(to).name)
}

fn confirm_words_of(from: &str, to: &str, amount: f64) -> String {
    let sent = token_amount_of(amount, "OXD");
    let source = network_of(from).name;
    let target = network_of(to).name;
    format!(
        "{sent} will be locked on {source} until it is released on {target}. You cannot stop it halfway."
    )
}

fn done_words_of(to: &str, amount: f64) -> String {
    let got = token_amount_of(amount, "OXD");
    format!("{got} is ready on {}.", network_of(to).name)
}

struct NetworkSelect {
    key: Key,
    label: String,
    value: String,
    disabled: bool,
    on_change: EventHandler<String>,
}

component!(NetworkSelect);

impl NetworkSelect {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            value: String::new(),
            disabled: false,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for NetworkSelect {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            disabled,
            on_change,
            ..
        } = self;

        let change = move |next: Option<String>| {
            let Some(next) = next else {
                return;
            };
            on_change.call(next);
        };
        div()
            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(label.clone()),
            )
            .child(
                Select::new()
                    .items(items())
                    .value(Some(value.clone()))
                    .disabled(disabled)
                    .on_value_change(change)
                    .child(
                        SelectTrigger::new()
                            .look(
                                Look::new()
                                    .w_full()
                                    .max_sm(|look| look.gap_1p5().px_2().text_size(px(13.0))),
                            )
                            .aria_label(label.clone())
                            .child(TokenMark::new().seed(value.clone()).size(TokenMarkSize::Xs))
                            .child(SelectValue::new()),
                    )
                    .child(
                        SelectContent::new().children(NETWORKS.iter().map(|network| {
                            SelectItem::new()
                                .key(network.id)
                                .value(network.id)
                                .label(network.name)
                                .child(TokenMark::new().seed(network.id).size(TokenMarkSize::Xs))
                                .child(network.name)
                        })),
                    ),
            )
    }
}

struct LegRow {
    key: Key,
    name: &'static str,
    index: usize,
    leg: usize,
}

component!(LegRow);

impl LegRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: "",
            index: 0,
            leg: 0,
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn leg(mut self, leg: usize) -> Self {
        self.leg = leg;
        self
    }
}

impl RenderOnce for LegRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            name, index, leg, ..
        } = self;

        let is_done = index < leg;
        let is_current = index == leg;
        div()
            .look(leg_look())
            .map(|parent| {
                if is_done {
                    return parent.child(
                        CircleCheckIcon::new()
                            .look(Look::new().text_color(theme().success_foreground)),
                    );
                }
                if is_current {
                    return parent.child(
                        LoaderCircleIcon::new().look(
                            Look::new()
                                .text_color(theme().primary_ink)
                                .animate(Animation::Spin),
                        ),
                    );
                }
                parent.child(
                    CircleDashedIcon::new().look(Look::new().text_color(theme().muted_foreground)),
                )
            })
            .child(
                div()
                    .look(if is_current {
                        Look::new().font_weight(FontWeight::MEDIUM)
                    } else {
                        Look::new()
                    })
                    .child(name),
            )
    }
}

pub struct Crypto11 {
    key: Key,
}

component!(Crypto11);
ndekoui_gpui::default_new!(Crypto11);

#[allow(dead_code)]
impl Crypto11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let from = use_signal(window, cx, || "tarnway".to_string());
        let to = use_signal(window, cx, || "veldra".to_string());
        let amount = use_signal(window, cx, || "250".to_string());
        let leg = use_signal(window, cx, || None::<usize>);
        let is_asking = use_signal(window, cx, || false);
        let count = number_of(&amount());
        let problem = problem_of(&from(), &to(), count);
        let arriving = arriving_of(&from(), &to(), count);
        let is_moving = leg().is_some();
        let is_done = leg() == Some(LEGS.len());

        use_cleanup_effect(window, cx, {
            let leg = leg.clone();
            move || {
                let Some(current) = leg() else {
                    return;
                };
                if current >= LEGS.len() {
                    return;
                }
                let timer = start_timeout(
                    {
                        let leg = leg.clone();
                        move || leg.set(Some(current + 1))
                    },
                    LEG_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });

        let flip = {
            let from = from.clone();
            let to = to.clone();
            move |_| {
                let source = from();
                from.set(to());
                to.set(source);
            }
        };

        Panel::new()
            .title("Bridge OXD")
            .hint("Move the same token to another network.")
            .map(|parent| {
                if is_done {
                    return parent.child(
                        Outcome::new(StatusOrbTone::Success)
                            .title("The bridge is complete")
                            .text(done_words_of(&to(), arriving))
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_| leg.set(None))
                                    .child("Bridge again"),
                            ),
                    );
                }
                parent
                    .child(
                        div()
                            .look(Look::new().flex().items_end().gap_2())
                            .child(
                                NetworkSelect::new()
                                    .label("From")
                                    .value(from())
                                    .disabled(is_moving)
                                    .on_change({
                                        let from = from.clone();
                                        move |next: String| from.set(next)
                                    }),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Icon)
                                    .aria_label("Reverse the direction")
                                    .disabled(is_moving)
                                    .on_click(flip)
                                    .child(ArrowLeftRightIcon::new().look(Look::new().size_4())),
                            )
                            .child(
                                NetworkSelect::new()
                                    .label("To")
                                    .value(to())
                                    .disabled(is_moving)
                                    .on_change({
                                        let to = to.clone();
                                        move |next: String| to.set(next)
                                    }),
                            ),
                    )
                    .map(|parent| {
                        if let Some(leg) = leg() {
                            return parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.03))
                                            .flex()
                                            .flex_col()
                                            .gap_3()
                                            .rounded(theme().radius_lg)
                                            .p_3(),
                                    )
                                    .role(Role::List)
                                    .children(LEGS.into_iter().enumerate().map(|(index, name)| {
                                        LegRow::new().key(name).name(name).index(index).leg(leg)
                                    })),
                            );
                        }
                        parent.child(
                            AmountInput::new()
                                .look(Look::new().py_3())
                                .label("Amount to bridge")
                                .value(amount())
                                .on_value_change(move |next: String| amount.set(next))
                                .symbol("OXD")
                                .price(token().price)
                                .balance(token().balance)
                                .decimals(2),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(DetailRow::new().label("Fees").child(usd_of(fee_of(
                                &from(),
                                &to(),
                                count,
                            ))))
                            .child(
                                DetailRow::new()
                                    .label("Expected time")
                                    .child(wait_of(&from(), &to())),
                            )
                            .child(
                                DetailRow::new()
                                    .label("Arrives")
                                    .child(token_amount_of(arriving, "OXD")),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .size(ButtonSize::Lg)
                            .disabled(problem.is_some() || is_moving)
                            .on_click({
                                let is_asking = is_asking.clone();
                                move |_| is_asking.set(true)
                            })
                            .map(|parent| {
                                if is_moving {
                                    return parent.child("Bridge in progress");
                                }
                                parent.child(action_of(problem, &to()))
                            }),
                    )
                    .child(Illustrative::new().text("Illustrative fees and times"))
            })
            .child(
                Confirm::new()
                    .is_open(is_asking())
                    .title("Start the bridge?")
                    .text(confirm_words_of(&from(), &to(), count))
                    .action("Lock and bridge")
                    .on_close(move |_| is_asking.set(false))
                    .on_confirm(move |_| leg.set(Some(0))),
            )
    }
}
