use gpui::Role;
use ndekoui_gpui::icons::{MinusIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::payment::parts::confirm::Confirm;
use crate::components::payment::parts::money::money_of_cents;
use crate::components::payment::parts::panel::{Outcome, Panel, morph_state_of, use_work};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::status_orb::StatusOrbTone;

const REFUND_MS: u64 = 1300;

const SHIPPING_CENTS: i64 = 650;

#[derive(Debug, PartialEq, Clone)]
struct Item {
    name: &'static str,
    cents: i64,
    bought: i64,
}

static ITEMS: [Item; 3] = [
    Item {
        name: "Linen notebook",
        cents: 1_800,
        bought: 3,
    },
    Item {
        name: "Brass ruler",
        cents: 2_450,
        bought: 1,
    },
    Item {
        name: "Pencil set",
        cents: 990,
        bought: 2,
    },
];

const REASONS: [(&str, &str); 4] = [
    ("damaged", "Arrived damaged"),
    ("wrong", "Wrong item sent"),
    ("late", "Arrived too late"),
    ("changed", "Changed their mind"),
];

type Counts = [i64; 3];

fn refund_of(counts: Counts, has_shipping: bool) -> i64 {
    let items: i64 = ITEMS
        .iter()
        .zip(counts)
        .map(|(item, count)| item.cents * count)
        .sum();
    if has_shipping {
        return items + SHIPPING_CENTS;
    }
    items
}

fn paid() -> i64 {
    let everything = ITEMS.each_ref().map(|item| item.bought);
    refund_of(everything, true)
}

fn with_count(counts: Counts, index: usize, step: i64) -> Counts {
    let mut next = counts;
    let changed = next[index] + step;
    next[index] = changed.clamp(0, ITEMS[index].bought);
    next
}

fn reason_items() -> Vec<ItemLabel> {
    REASONS
        .iter()
        .map(|(value, label)| ItemLabel::new(*value, *label))
        .collect()
}

fn action_of(amount: i64, reason: Option<String>) -> String {
    if amount == 0 {
        return "Choose what to refund".to_string();
    }
    if reason.is_none() {
        return "Choose a reason".to_string();
    }
    format!("Refund {}", money_of_cents(amount))
}

fn confirm_words_of(amount: i64) -> String {
    let amount = money_of_cents(amount);
    format!("{amount} goes back to the card ending in 4242. A refund cannot be cancelled.")
}

fn unit_words_of(item: &Item) -> String {
    let price = money_of_cents(item.cents);
    format!("{} bought, {price} each", item.bought)
}

struct ItemRow {
    key: Key,
    item: &'static Item,
    count: i64,
    disabled: bool,
    on_step: EventHandler<i64>,
}

component!(ItemRow);

impl ItemRow {
    #[track_caller]
    pub fn new(item: &'static Item) -> Self {
        Self {
            key: Key::here(),
            item,
            count: 0,
            disabled: false,
            on_step: Callback::new(|_| {}),
        }
    }

    pub fn count(mut self, count: i64) -> Self {
        self.count = count;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_step(mut self, on_step: impl Fn(i64) + 'static) -> Self {
        self.on_step = Callback::new(on_step);
        self
    }
}

impl RenderOnce for ItemRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            item,
            count,
            disabled,
            on_step,
            ..
        } = self;

        div()
            .look(Look::new().flex().items_center().gap_3())
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(item.name),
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
                            .child(unit_words_of(item)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        Button::new()
                            .look(Look::new().rounded(theme().radius_md))
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::IconSm)
                            .aria_label(format!("One {} less", item.name))
                            .disabled(disabled || count == 0)
                            .on_click({
                                let on_step = on_step.clone();
                                move |_| on_step.call(-1)
                            })
                            .child(MinusIcon::new().look(Look::new().size_3p5())),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .w_4()
                                    .text_center()
                                    .text_size(px(13.0))
                                    .tabular(),
                            )
                            .child(count.to_string()),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().rounded(theme().radius_md))
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::IconSm)
                            .aria_label(format!("One {} more", item.name))
                            .disabled(disabled || count == item.bought)
                            .on_click(move |_| on_step.call(1))
                            .child(PlusIcon::new().look(Look::new().size_3p5())),
                    ),
            )
    }
}

pub struct Payment07 {
    key: Key,
}

component!(Payment07);
ndekoui_gpui::default_new!(Payment07);

#[allow(dead_code)]
impl Payment07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Payment07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let counts = use_signal(window, cx, || [0_i64; 3]);
        let has_shipping = use_signal(window, cx, || false);
        let reason = use_signal(window, cx, || None::<String>);
        let is_asking = use_signal(window, cx, || false);
        let is_refunding = use_signal(window, cx, || false);
        let is_done = use_signal(window, cx, || false);
        let check_id = use_id(window, cx);
        let amount = refund_of(counts(), has_shipping());
        let is_blocked = amount == 0 || reason().is_none();

        use_work(window, cx, is_refunding, REFUND_MS, {
            let is_done = is_done.clone();
            move || is_done.set(true)
        });

        let restart = {
            let counts = counts.clone();
            let has_shipping = has_shipping.clone();
            let is_done = is_done.clone();
            let reason = reason.clone();
            move |_| {
                counts.set([0; 3]);
                has_shipping.set(false);
                reason.set(None);
                is_done.set(false);
            }
        };

        if is_done() {
            return Panel::new()
                .title("Refund order 3318")
                .child(
                    Outcome::new(StatusOrbTone::Success)
                        .title(format!("{} refunded", money_of_cents(amount)))
                        .text(
                            "It reaches the customer in 3 to 5 days. They got a message about it.",
                        )
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click(restart)
                                .child("Refund something else"),
                        ),
                )
                .into_any_element();
        }

        Panel::new()
            .title("Refund order 3318")
            .hint(format!("{} paid by Mara Oduya", money_of_cents(paid())))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .role(Role::List)
                    .children(ITEMS.iter().enumerate().map(|(index, item)| {
                        ItemRow::new(item)
                            .key(item.name)
                            .count(counts()[index])
                            .disabled(is_refunding())
                            .on_step({
                                let counts = counts.clone();
                                move |step: i64| {
                                    let next = with_count(counts(), index, step);
                                    counts.set(next);
                                }
                            })
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(
                        Checkbox::new()
                            .id(check_id.clone())
                            .checked(has_shipping())
                            .disabled(is_refunding())
                            .on_checked_change(move |next: bool| has_shipping.set(next)),
                    )
                    .child(
                        Label::new()
                            .look(Look::new().flex_1().font_weight(FontWeight::NORMAL))
                            .r#for(check_id)
                            .child("Refund the shipping too"),
                    )
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)).tabular())
                            .child(money_of_cents(SHIPPING_CENTS)),
                    ),
            )
            .child(
                Select::new()
                    .items(reason_items())
                    .value(reason())
                    .disabled(is_refunding())
                    .on_value_change({
                        let reason = reason.clone();
                        move |next: Option<String>| reason.set(next)
                    })
                    .child(
                        SelectTrigger::new()
                            .look(Look::new().w_full())
                            .aria_label("Reason")
                            .child(SelectValue::new().placeholder("Reason for the refund")),
                    )
                    .child(SelectContent::new().children(REASONS.into_iter().map(
                        |(value, label)| {
                            SelectItem::new()
                                .key(value)
                                .value(value)
                                .label(label)
                                .child(label)
                        },
                    ))),
            )
            .child(
                MorphButton::new()
                    .look(Look::new().w_full())
                    .state(morph_state_of(is_refunding()))
                    .labels(MorphLabels::new(
                        action_of(amount, reason()),
                        "Refunding",
                        "Refunded",
                    ))
                    .size(ButtonSize::Lg)
                    .disabled(is_blocked)
                    .on_click({
                        let is_asking = is_asking.clone();
                        move |_| is_asking.set(true)
                    }),
            )
            .child(
                Confirm::new()
                    .is_open(is_asking())
                    .title("Send this refund?")
                    .text(confirm_words_of(amount))
                    .action("Send the refund")
                    .on_close(move |_| is_asking.set(false))
                    .on_confirm(move |_| is_refunding.set(true)),
            )
            .into_any_element()
    }
}
