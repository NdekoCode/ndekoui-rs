use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{InboxIcon, PencilIcon, UndoIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sparkline::figure_of;

use super::parts::panel::{Panel, SIMULATED};
use super::parts::ticket::{OrderKind, Side, price_from, quantity_from};

fn row_look() -> Look {
    Look::new()
        .rounded(theme().radius_lg)
        .px_3()
        .py_3()
        .transition(Moves::COLORS | Moves::OPACITY, 200, Curve::Default)
        .when_data("editing", |look| look.bg(theme().foreground.opacity(0.03)))
}

fn fill_track_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.07))
        .relative()
        .block()
        .h_1()
        .w_full()
        .overflow_hidden()
        .rounded_full()
}

fn fill_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .absolute()
        .inset_0()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn problem_look() -> Look {
    Look::new()
        .text_color(theme().destructive_ink)
        .mt_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::OPACITY, 150, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn empty_look() -> Look {
    Look::new()
        .flex()
        .h_56()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .px_6()
        .text_center()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct OpenOrder {
    id: u32,
    symbol: &'static str,
    side: Side,
    kind: OrderKind,
    quantity: u32,
    filled: u32,
    price: f64,
    is_cancelled: bool,
}

const ORDERS: [OpenOrder; 4] = [
    OpenOrder {
        id: 1,
        symbol: "HLDN",
        side: Side::Buy,
        kind: OrderKind::Limit,
        quantity: 60,
        filled: 24,
        price: 182.5,
        is_cancelled: false,
    },
    OpenOrder {
        id: 2,
        symbol: "KAIO",
        side: Side::Sell,
        kind: OrderKind::Stop,
        quantity: 120,
        filled: 0,
        price: 84.0,
        is_cancelled: false,
    },
    OpenOrder {
        id: 3,
        symbol: "SLTA",
        side: Side::Sell,
        kind: OrderKind::Limit,
        quantity: 28,
        filled: 7,
        price: 134.2,
        is_cancelled: false,
    },
    OpenOrder {
        id: 4,
        symbol: "NVRA",
        side: Side::Buy,
        kind: OrderKind::Limit,
        quantity: 150,
        filled: 0,
        price: 55.8,
        is_cancelled: false,
    },
];

#[derive(Clone, Debug, PartialEq)]
struct Draft {
    id: u32,
    quantity: String,
    price: String,
}

fn first_orders() -> Vec<OpenOrder> {
    ORDERS.to_vec()
}

fn draft_of(order: &OpenOrder) -> Draft {
    Draft {
        id: order.id,
        quantity: order.quantity.to_string(),
        price: format!("{:.2}", order.price),
    }
}

fn problem_of(draft: &Draft, order: &OpenOrder) -> Option<String> {
    let Some(quantity) = quantity_from(&draft.quantity) else {
        return Some("Enter a whole number of shares".to_string());
    };
    if quantity <= order.filled {
        let filled = order.filled;
        return Some(format!(
            "{filled} shares are already filled, enter more than that"
        ));
    }
    if price_from(&draft.price).is_none() {
        return Some("Enter a price above zero".to_string());
    }
    None
}

fn changed_by(order: OpenOrder, draft: &Draft) -> OpenOrder {
    let quantity = quantity_from(&draft.quantity).unwrap_or(order.quantity);
    let price = price_from(&draft.price).unwrap_or(order.price);
    OpenOrder {
        quantity,
        price,
        ..order
    }
}

fn working_count_of(orders: &[OpenOrder]) -> usize {
    orders.iter().filter(|order| !order.is_cancelled).count()
}

fn count_words_of(count: usize) -> String {
    if count == 1 {
        return "1 order working".to_string();
    }
    format!("{count} orders working")
}

fn order_title_of(order: &OpenOrder) -> String {
    let side = order.side.word();
    let quantity = order.quantity;
    let symbol = order.symbol;
    format!("{side} {quantity} {symbol}")
}

fn order_terms_of(order: &OpenOrder) -> String {
    let kind = order.kind.word();
    let price = figure_of(order.price, 2);
    format!("{kind} at {price}")
}

fn filled_words_of(order: &OpenOrder) -> String {
    if order.is_cancelled {
        return "Cancelled".to_string();
    }
    if order.filled == 0 {
        return "Waiting".to_string();
    }
    let filled = order.filled;
    let quantity = order.quantity;
    format!("{filled} of {quantity} filled")
}

fn fill_style_of(order: &OpenOrder) -> Look {
    let share = f64::from(order.filled) / f64::from(order.quantity.max(1));
    Look::new().scale_x(share as f32)
}

fn title_look_of(order: &OpenOrder) -> Look {
    let base = Look::new()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default);
    if order.is_cancelled {
        return cn([
            base,
            Look::new()
                .text_color(theme().muted_foreground)
                .line_through(),
        ]);
    }
    cn([base, order.side.ink()])
}

fn focus_by_id(id: &str) {
    page::focus_id(id);
}

struct OrderRow {
    key: Key,
    order: OpenOrder,
    draft: Signal<Option<Draft>>,
    on_change: EventHandler<OpenOrder>,
}

component!(OrderRow);

impl OrderRow {
    #[track_caller]
    pub fn new(order: OpenOrder, draft: Signal<Option<Draft>>) -> Self {
        Self {
            key: Key::here(),
            order,
            draft,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn on_change(mut self, on_change: impl Fn(OpenOrder) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for OrderRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            order,
            draft,
            on_change,
            ..
        } = self;

        let draft = draft;
        let error = use_signal(window, cx, || None::<String>);
        let title = order_title_of(&order);
        let shown_draft = draft().filter(|draft| draft.id == order.id);
        let is_editing = shown_draft.is_some();
        let has_error = error.read().is_some();
        let edit_id = use_id(window, cx);
        let saved_id = edit_id.clone();
        let closed_id = edit_id.clone();
        let save = {
            let draft = draft.clone();
            let error = error.clone();
            let on_change = on_change.clone();
            let order = order.clone();
            move |_: FormEvent| {
                prevent_default();
                let Some(current) = draft() else {
                    return;
                };
                let problem = problem_of(&current, &order);
                let is_ready = problem.is_none();
                error.set(problem);
                if is_ready {
                    on_change.call(changed_by(order, &current));
                    draft.set(None);
                    focus_by_id(&saved_id);
                }
            }
        };
        let stop_on_escape = {
            let draft = draft.clone();
            let error = error.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) == WebKey::Escape {
                    error.set(None);
                    draft.set(None);
                    focus_by_id(&closed_id);
                }
            }
        };
        div()
            .look(row_look())
            .data("editing", is_editing)
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_baseline()
                                            .justify_between()
                                            .gap_2(),
                                    )
                                    .child(div().look(title_look_of(&order)).child(title.clone()))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(order_terms_of(&order)),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_3())
                                    .child(
                                        div()
                                            .look(fill_track_look())
                                            .data("aria-hidden", true)
                                            .child(
                                                div()
                                                    .look(cn([fill_look(), fill_style_of(&order)])),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex_shrink_0()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(filled_words_of(&order)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_shrink_0().items_center().gap_0p5())
                            .map(|parent| {
                                if order.is_cancelled {
                                    return parent.child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .on_click(move |_| {
                                                on_change.call(OpenOrder {
                                                    is_cancelled: false,
                                                    ..order
                                                })
                                            })
                                            .child(UndoIcon::new().look(Look::new().size_3p5()))
                                            .child("Undo"),
                                    );
                                }
                                parent
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::IconSm)
                                            .id(edit_id)
                                            .aria_label(format!("Edit: {title}"))
                                            .aria_expanded(is_editing)
                                            .on_click({
                                                let draft = draft.clone();
                                                let error = error.clone();
                                                let order = order.clone();
                                                move |_| {
                                                    error.set(None);
                                                    if is_editing {
                                                        draft.set(None);
                                                    } else {
                                                        draft.set(Some(draft_of(&order)));
                                                    }
                                                }
                                            })
                                            .child(PencilIcon::new().look(Look::new().size_3p5())),
                                    )
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::IconSm)
                                            .aria_label(format!("Cancel: {title}"))
                                            .on_click({
                                                let draft = draft.clone();
                                                move |_| {
                                                    draft.set(None);
                                                    on_change.call(OpenOrder {
                                                        is_cancelled: true,
                                                        ..order
                                                    });
                                                }
                                            })
                                            .child(XIcon::new().look(Look::new().size_3p5())),
                                    )
                            }),
                    ),
            )
            .child(AnimatedSize::new().when_some(shown_draft, |parent, shown| {
                parent.child(control::form(
                    save,
                    html::tag()
                        .look(Look::new().p_0p5().pt_3())
                        .on_key_down(stop_on_escape)
                        .child(
                            div()
                                .child(
                                    div()
                                        .look(Look::new().flex().items_end().gap_2())
                                        .child(
                                            Field::new()
                                                .look(Look::new().min_w_0().flex_1().gap_0())
                                                .invalid(has_error)
                                                .child(
                                                    FieldLabel::new()
                                                        .look(Look::new().mb_1p5())
                                                        .child("Shares"),
                                                )
                                                .child(
                                                    Input::new()
                                                        .look(Look::new().tabular())
                                                        .value(shown.quantity.clone())
                                                        .on_value_change({
                                                            let draft = draft.clone();
                                                            move |quantity: String| {
                                                                let current = draft();
                                                                draft.set(current.map(|draft| {
                                                                    Draft { quantity, ..draft }
                                                                }));
                                                            }
                                                        }),
                                                ),
                                        )
                                        .child(
                                            Field::new()
                                                .look(Look::new().min_w_0().flex_1().gap_0())
                                                .invalid(has_error)
                                                .child(
                                                    FieldLabel::new()
                                                        .look(Look::new().mb_1p5())
                                                        .child("Price"),
                                                )
                                                .child(
                                                    Input::new()
                                                        .look(Look::new().tabular())
                                                        .value(shown.price.clone())
                                                        .on_value_change(move |price: String| {
                                                            let current = draft();
                                                            draft.set(current.map(|draft| Draft {
                                                                price,
                                                                ..draft
                                                            }));
                                                        }),
                                                ),
                                        )
                                        .child(Button::new().r#type("submit").child("Save order")),
                                )
                                .when_some(error(), |parent, problem| {
                                    parent.child(
                                        div().look(problem_look()).role(Role::Alert).child(problem),
                                    )
                                }),
                        ),
                ))
            }))
    }
}

pub struct Trading07 {
    key: Key,
}

component!(Trading07);
ndekoui_gpui::default_new!(Trading07);

#[allow(dead_code)]
impl Trading07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let orders = use_signal(window, cx, first_orders);
        let draft = use_signal(window, cx, || None::<Draft>);
        let spoken = use_signal(window, cx, String::new);
        let working = working_count_of(&orders.read());
        let has_cancelled = working < orders.read().len();
        let change = {
            let orders = orders.clone();
            let spoken = spoken.clone();
            move |next: OpenOrder| {
                let mut rows = orders.write();
                for order in rows.iter_mut() {
                    if order.id == next.id {
                        *order = next;
                    }
                }
                let title = order_title_of(&next);
                let words = filled_words_of(&next);
                spoken.set(format!("{title}: {words}"));
            }
        };
        Panel::new()
            .look(Look::new().max_w(rems(28.0)))
            .title("Open orders")
            .note(SIMULATED)
            .actions(
                Badge::new()
                    .look(Look::new().tabular())
                    .variant(BadgeVariant::Outline)
                    .child(count_words_of(working))
                    .into_any_element(),
            )
            .map(|parent| {
                if orders.read().is_empty() {
                    return parent.child(
                        div()
                            .look(empty_look())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .keycap_3d()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .size_9()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_lg),
                                    )
                                    .child(InboxIcon::new().look(Look::new().size_4())),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("No orders are waiting"),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| orders.set(first_orders()))
                                    .child("Bring the orders back"),
                            ),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().px_1().pb_2())
                        .role(Role::List)
                        .children(orders().into_iter().map(|order| {
                            OrderRow::new(order, draft)
                                .key(order.id.to_string())
                                .on_change(change)
                        })),
                )
            })
            .child(AnimatedSize::new().when(has_cancelled, |parent| {
                parent.child(
                    div().look(Look::new().px_4().pb_4()).child(
                        Button::new()
                            .look(Look::new().w_full())
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| {
                                draft.set(None);
                                orders.write().retain(|order| !order.is_cancelled);
                            })
                            .child("Clear cancelled orders"),
                    ),
                )
            }))
            .child(LiveRegion::new().message(spoken()))
    }
}
