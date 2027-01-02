use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::{ToastAction, ToastOptions};

use crate::components::ui::button::Button;
use crate::components::ui::number_field::NumberField;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(28.0))
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn side_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .min_w_0()
        .flex_1()
        .rounded(theme().radius_lg)
        .p_3()
}

fn fill_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .block()
        .h_full()
        .w_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

const FIRST_STOCK: Stock = Stock {
    depot: 140,
    shop: 22,
};

const SHOP_LIMIT: u32 = 80;

const PACK: u32 = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stock {
    depot: u32,
    shop: u32,
}

impl Stock {
    fn after(self, count: u32) -> Self {
        Self {
            depot: self.depot.saturating_sub(count),
            shop: self.shop + count,
        }
    }
}

fn problem_of(stock: Stock, count: u32) -> Option<String> {
    let room = SHOP_LIMIT.saturating_sub(stock.shop);
    if count > stock.depot {
        return Some(format!("The depot only has {} jars.", stock.depot));
    }
    if count > room {
        return Some(format!("The shop shelf has room for {room} more."));
    }
    None
}

fn packs_text_of(count: u32) -> String {
    let packs = count / PACK;
    match packs {
        0 => "Sent in packs of 6.".to_string(),
        1 => "1 pack of 6.".to_string(),
        _ => format!("{packs} packs of 6."),
    }
}

fn next_stock_of(stock: Stock, count: u32) -> Stock {
    let is_impossible = problem_of(stock, count).is_some();
    if is_impossible {
        return stock;
    }
    stock.after(count)
}

fn jars_text_of(count: u32) -> String {
    format!("{count} jars")
}

fn fill_style_of(count: u32, limit: u32) -> Look {
    let share = f64::from(count) / f64::from(limit);
    let share = share.min(1.0);
    Look::new().scale_x(share as f32)
}

struct StockSide {
    key: Key,
    name: &'static str,
    now: u32,
    next: u32,
    limit: u32,
}

component!(StockSide);

impl StockSide {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: "",
            now: 0,
            next: 0,
            limit: 0,
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub fn now(mut self, now: u32) -> Self {
        self.now = now;
        self
    }

    pub fn next(mut self, next: u32) -> Self {
        self.next = next;
        self
    }

    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = limit;
        self
    }
}

impl RenderOnce for StockSide {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            name,
            now,
            next,
            limit,
            ..
        } = self;

        div()
            .look(side_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .truncate()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(name),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_lg()
                            .line_height(rems(1.75))
                            .font_weight(FontWeight::SEMIBOLD)
                            .tabular(),
                    )
                    .child(next.to_string()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.08))
                            .my_1p5()
                            .h_1()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .child(div().look(cn([fill_look(), fill_style_of(next, limit)]))),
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
                    .child(format!("Now {now} of {limit}")),
            )
    }
}

pub struct NumberField04 {
    key: Key,
}

component!(NumberField04);
ndekoui_gpui::default_new!(NumberField04);

#[allow(dead_code)]
impl NumberField04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for NumberField04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let stock = use_signal(window, cx, || FIRST_STOCK);
        let wanted = use_signal(window, cx, || Some(24.0_f64));
        let count = wanted().unwrap_or_default() as u32;
        let problem = problem_of(stock(), count);
        let is_blocked = problem.is_some() || count == 0;
        let next = next_stock_of(stock(), count);
        let send = {
            let count = count.clone();
            let stock = stock.clone();
            let wanted = wanted.clone();
            move |_: ClickEvent| {
                let before = stock();
                stock.set(before.after(count));
                wanted.set(Some(0.0));
                let undo = ToastAction::new("Bring them back", {
                    let stock = stock.clone();
                    move |_| {
                        let stock = stock;
                        stock.set(before);
                    }
                });
                let options = ToastOptions::new().action(undo);
                toast::success(
                    format!("{} on the way to the shop", jars_text_of(count)),
                    options,
                );
            }
        };
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Move stock")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Move plum jam to the shop"),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        StockSide::new()
                            .name("Depot")
                            .now(stock().depot)
                            .next(next.depot)
                            .limit(FIRST_STOCK.depot),
                    )
                    .child(
                        ArrowRightIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                    .child(
                        StockSide::new()
                            .name("Shop on Quay 2")
                            .now(stock().shop)
                            .next(next.shop)
                            .limit(SHOP_LIMIT),
                    ),
            )
            .child(
                NumberField::new()
                    .label("Jars to move")
                    .description(packs_text_of(count))
                    .when_some(problem, |parent, error| parent.error(error))
                    .value(wanted().unwrap_or_default())
                    .min(0.0)
                    .step(f64::from(PACK))
                    .on_value_change(move |next: Option<f64>| wanted.set(next)),
            )
            .child(
                Button::new()
                    .disabled(is_blocked)
                    .on_click(send)
                    .child(format!("Move {}", jars_text_of(count))),
            )
    }
}
