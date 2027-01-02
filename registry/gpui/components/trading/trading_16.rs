use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::slider::Slider;
use crate::components::ui::sparkline::{figure_of, money_of};

use super::parts::panel::{FigureRow, ILLUSTRATIVE, Panel};
use super::parts::ticket::price_from;

const HIGHEST_RISK: f64 = 3.0;

const CAUTION_RISK: f64 = 2.0;

fn rail_look() -> Look {
    Look::new()
        .relative()
        .h_2()
        .w_full()
        .overflow_hidden()
        .rounded_full()
}

fn rail_part_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .bottom_0()
        .transition(Moves::SIZE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn problem_look() -> Look {
    Look::new()
        .text_color(theme().destructive_ink)
        .text_size(px(13.0))
        .transition(Moves::OPACITY, 150, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

#[derive(Clone, Debug, PartialEq)]
struct Entries {
    account: String,
    entry: String,
    stop: String,
    target: String,
    risk: f64,
}

fn first_entries() -> Entries {
    Entries {
        account: "25000".to_string(),
        entry: "92.50".to_string(),
        stop: "88.00".to_string(),
        target: "104.00".to_string(),
        risk: 1.0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Sizing {
    shares: f64,
    cost: f64,
    loss: f64,
    gain: f64,
    ratio: f64,
    stop_part: f64,
    is_capped: bool,
}

fn sizing_of(entries: &Entries) -> Result<Sizing, &'static str> {
    let account = price_from(&entries.account).ok_or("Enter the size of the account")?;
    let entry = price_from(&entries.entry).ok_or("Enter an entry price above zero")?;
    let stop = price_from(&entries.stop).ok_or("Enter a stop price above zero")?;
    let target = price_from(&entries.target).ok_or("Enter a target price above zero")?;
    let distance = entry - stop;
    if distance == 0.0 {
        return Err("The stop has to differ from the entry");
    }
    let reach = target - entry;
    let is_same_way = distance.signum() == reach.signum();
    if !is_same_way || reach == 0.0 {
        return Err("The target sits on the other side of the entry from the stop");
    }
    let allowed_loss = account * entries.risk / 100.0;
    let wanted = (allowed_loss / distance.abs()).floor();
    let affordable = (account / entry).floor();
    let shares = wanted.min(affordable);
    if shares < 1.0 {
        return Err("One share already risks more than that");
    }
    let whole = distance.abs() + reach.abs();
    Ok(Sizing {
        shares,
        cost: shares * entry,
        loss: shares * distance.abs(),
        gain: shares * reach.abs(),
        ratio: reach.abs() / distance.abs(),
        stop_part: distance.abs() / whole * 100.0,
        is_capped: wanted > affordable,
    })
}

fn share_words_of(shares: f64) -> String {
    if shares == 1.0 {
        return "1 share".to_string();
    }
    let count = figure_of(shares, 0);
    format!("{count} shares")
}

fn risk_words_of(risk: f64) -> &'static str {
    if risk > CAUTION_RISK {
        return "Ten losses in a row would cost a fifth of the account or more.";
    }
    "Most plans keep this at 2% or less."
}

fn risk_ink_of(risk: f64) -> Look {
    if risk > CAUTION_RISK {
        return Look::new()
            .text_color(theme().warning_foreground)
            .text_xs()
            .line_height(rems(1.0));
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
}

fn ratio_words_of(ratio: f64) -> String {
    format!("{ratio:.1} to 1")
}

fn loss_style_of(sizing: &Sizing) -> Look {
    let width = sizing.stop_part;
    Look::new().left_0().w(relative(width as f32 / 100.0))
}

fn gain_style_of(sizing: &Sizing) -> Look {
    let left = sizing.stop_part;
    let width = 100.0 - left;
    Look::new()
        .left(relative(left as f32 / 100.0))
        .w(relative(width as f32 / 100.0))
}

const CAPPED: &str = "The account buys fewer shares than the risk would allow.";

struct FigureField {
    key: Key,
    label: &'static str,
    value: String,
    on_change: EventHandler<String>,
}

component!(FigureField);

impl FigureField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: String::new(),
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for FigureField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            on_change,
            ..
        } = self;

        let is_wrong = price_from(&value).is_none();
        Field::new()
            .look(Look::new().gap_0())
            .invalid(is_wrong)
            .child(FieldLabel::new().look(Look::new().mb_1p5()).child(label))
            .child(
                Input::new()
                    .look(Look::new().tabular())
                    .value(value)
                    .on_value_change(move |text: String| on_change.call(text)),
            )
    }
}

struct SizingFacts {
    key: Key,
    sizing: Sizing,
}

component!(SizingFacts);

impl SizingFacts {
    #[track_caller]
    pub fn new(sizing: Sizing) -> Self {
        Self {
            key: Key::here(),
            sizing,
        }
    }
}

impl RenderOnce for SizingFacts {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { sizing, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(
                div()
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Position size"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child(share_words_of(sizing.shares)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(rail_look())
                            .data("aria-hidden", true)
                            .child(div().look(cn([
                                cn([
                                    rail_part_look(),
                                    Look::new().bg(theme().destructive.opacity(0.7)),
                                ]),
                                loss_style_of(&sizing),
                            ])))
                            .child(
                                div().look(cn([
                                    cn([
                                        rail_part_look(),
                                        Look::new()
                                            .border_color(theme().card)
                                            .bg(theme().success.opacity(0.7))
                                            .border_l_2(),
                                    ]),
                                    gain_style_of(&sizing),
                                ])),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .justify_between()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().destructive_ink))
                                    .child(format!("Lose {}", money_of(sizing.loss))),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().success_foreground))
                                    .child(format!("Gain {}", money_of(sizing.gain))),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .child(
                        FigureRow::new()
                            .label("Reward for the risk")
                            .child(ratio_words_of(sizing.ratio)),
                    )
                    .child(
                        FigureRow::new()
                            .label("Cost of the position")
                            .child(money_of(sizing.cost)),
                    ),
            )
            .when(sizing.is_capped, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().warning_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(CAPPED),
                )
            })
    }
}

pub struct Trading16 {
    key: Key,
}

component!(Trading16);
ndekoui_gpui::default_new!(Trading16);

#[allow(dead_code)]
impl Trading16 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading16 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let entries = use_signal(window, cx, first_entries);
        let shown = entries();
        let sizing = sizing_of(&shown);
        let is_first = shown == first_entries();
        Panel::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("Position size")
            .note(ILLUSTRATIVE)
            .actions(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .disabled(is_first)
                    .on_click({
                        let entries = entries.clone();
                        move |_| entries.set(first_entries())
                    })
                    .child("Reset")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .gap_6()
                            .px_4()
                            .pb_4()
                            .at_container(px(512.0), |look| look.grid_cols(2)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                FigureField::new()
                                    .label("Account size")
                                    .value(shown.account.clone())
                                    .on_change({
                                        let entries = entries.clone();
                                        move |text: String| entries.write().account = text
                                    }),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_2())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .justify_between()
                                                    .text_size(px(13.0)),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new().font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child("Risk on this trade"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .tabular(),
                                                    )
                                                    .child(format!("{:.2}%", shown.risk)),
                                            ),
                                    )
                                    .child(
                                        Slider::new()
                                            .value(vec![shown.risk])
                                            .min(0.25)
                                            .max(HIGHEST_RISK)
                                            .step(0.25)
                                            .thumb_labels(vec![
                                                "Risk on this trade, in percent of the account"
                                                    .to_string(),
                                            ])
                                            .on_value_change({
                                                let entries = entries.clone();
                                                move |values: Vec<f64>| {
                                                    entries.write().risk =
                                                        values.first().copied().unwrap_or(1.0);
                                                }
                                            }),
                                    )
                                    .child(
                                        div()
                                            .look(risk_ink_of(shown.risk))
                                            .child(risk_words_of(shown.risk)),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().grid().grid_cols(3).gap_2())
                                    .child(
                                        FigureField::new()
                                            .label("Entry")
                                            .value(shown.entry.clone())
                                            .on_change({
                                                let entries = entries.clone();
                                                move |text: String| entries.write().entry = text
                                            }),
                                    )
                                    .child(
                                        FigureField::new()
                                            .label("Stop")
                                            .value(shown.stop.clone())
                                            .on_change({
                                                let entries = entries.clone();
                                                move |text: String| entries.write().stop = text
                                            }),
                                    )
                                    .child(
                                        FigureField::new()
                                            .label("Target")
                                            .value(shown.target.clone())
                                            .on_change(move |text: String| {
                                                entries.write().target = text;
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .rounded(theme().radius_lg)
                                    .p_4(),
                            )
                            .child(AnimatedSize::new().child(match sizing {
                                Ok(sizing) => SizingFacts::new(sizing).into_any_element(),
                                Err(problem) => {
                                    div().look(problem_look()).child(problem).into_any_element()
                                }
                            })),
                    ),
            )
    }
}
