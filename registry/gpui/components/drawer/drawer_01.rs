use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::{CoffeeIcon, MinusIcon, PlusIcon, ShoppingBagIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::drawer::{
    Drawer, DrawerBody, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader,
    DrawerTitle, DrawerTrigger,
};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::segments::{Segment, Segments};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w_96()
        .items_center()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_3()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn tile_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .text_color(theme().muted_foreground)
        .flex()
        .size_10()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
}

fn line_look() -> Look {
    Look::new()
        .flex()
        .justify_between()
        .gap_3()
        .text_size(px(13.0))
        .tabular()
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Line {
    name: &'static str,
    detail: &'static str,
    cents: u32,
    count: u32,
}

const FIRST_LINES: [Line; 3] = [
    Line {
        name: "Flat white",
        detail: "Oat milk",
        cents: 420,
        count: 2,
    },
    Line {
        name: "Cardamom bun",
        detail: "Warm",
        cents: 380,
        count: 1,
    },
    Line {
        name: "Sparkling water",
        detail: "33 cl",
        cents: 250,
        count: 1,
    },
];

const TIPS: [(&str, &str); 4] = [("0", "No tip"), ("5", "5%"), ("10", "10%"), ("15", "15%")];

fn tip_segments() -> Vec<Segment> {
    let segments = TIPS
        .into_iter()
        .map(|(value, label)| Segment::new(value, label));
    segments.collect()
}

fn price_of(cents: u32) -> String {
    let whole = cents / 100;
    let rest = cents % 100;
    format!("${whole}.{rest:02}")
}

fn subtotal_of(lines: &[Line]) -> u32 {
    lines.iter().map(|line| line.cents * line.count).sum()
}

fn tip_of(subtotal: u32, tip: &str) -> u32 {
    let percent: u32 = tip.parse().unwrap_or_default();
    (subtotal * percent + 50) / 100
}

fn count_text_of(lines: &[Line]) -> String {
    let count: u32 = lines.iter().map(|line| line.count).sum();
    count_of(count as usize, "item", None)
}

fn with_one_more(lines: &mut [Line], index: usize) {
    lines[index].count += 1;
}

fn with_one_less(lines: &mut Vec<Line>, index: usize) {
    if lines[index].count > 1 {
        lines[index].count -= 1;
        return;
    }
    lines.remove(index);
}

pub struct Drawer01 {
    key: Key,
}

component!(Drawer01);
ndekoui_gpui::default_new!(Drawer01);

#[allow(dead_code)]
impl Drawer01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Drawer01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let lines = use_signal(window, cx, || FIRST_LINES.to_vec());
        let tip = use_signal(window, cx, || "10".to_string());
        let is_paid = use_signal(window, cx, || false);
        let subtotal = subtotal_of(&lines.read());
        let tip_amount = tip_of(subtotal, &tip.read());
        let total = subtotal + tip_amount;
        let count = count_text_of(&lines.read());
        let is_empty = lines.read().is_empty();
        let trigger = button_variants(ButtonVariant::Default, ButtonSize::Default);
        let restart = {
            let is_paid = is_paid.clone();
            let lines = lines.clone();
            move |_: ClickEvent| {
                lines.set(FIRST_LINES.to_vec());
                is_paid.set(false);
            }
        };
        div()
            .look(card_look())
            .child(
                div()
                    .look(tile_look())
                    .child(CoffeeIcon::new().look(Look::new().size_5())),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Order at table 7"),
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
                            .child(format!("{count}, {}", price_of(total))),
                    ),
            )
            .child(
                Drawer::new()
                    .child(DrawerTrigger::new().look(trigger).child("Review order"))
                    .child(
                        DrawerContent::new()
                            .look(Look::new().max_w(rems(28.0)))
                            .child(
                                AnimatedSize::new()
                                    .map(|parent| {
                                        if is_paid() {
                                            return parent
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .flex()
                                                                .flex_col()
                                                                .items_center()
                                                                .gap_3()
                                                                .px_5()
                                                                .pt_4()
                                                                .pb_6()
                                                                .text_center(),
                                                        )
                                                        .child(
                                                            DrawnCheck::new()
                                                                .look(Look::new().size_10())
                                                                .tone(DrawnCheckTone::Success),
                                                        )
                                                        .child(
                                                            DrawerTitle::new()
                                                                .child(format!("Paid {}", price_of(total))),
                                                        )
                                                        .child(
                                                            DrawerDescription::new()
                                                                .child(
                                                                    "The counter has your order. It comes to table 7 in about eight minutes.",
                                                                ),
                                                        )
                                                        .child(
                                                            Button::new()
                                                                .variant(ButtonVariant::Outline)
                                                                .on_click(restart)
                                                                .child("Order again"),
                                                        ),
                                                );
                                        }
                                        if is_empty {
                                            return parent
                                                .child(
                                                    div()
                                                        .look(Look::new().px_5().pb_6())
                                                        .child(
                                                            DrawerTitle::new()
                                                                .look(Look::new().sr_only())
                                                                .child("Your order"),
                                                        )
                                                        .child(
                                                            EmptyState::new()
                                                                .title("Nothing left to pay")
                                                                .description("Every item was taken out of this order.")
                                                                .icon(ShoppingBagIcon::new().into_any_element())
                                                                .child(
                                                                    Button::new()
                                                                        .variant(ButtonVariant::Outline)
                                                                        .on_click(restart)
                                                                        .child("Bring the items back"),
                                                                ),
                                                        ),
                                                );
                                        }
                                        parent
                                            .child(
                                                DrawerHeader::new()
                                                    .child(DrawerTitle::new().child("Your order"))
                                                    .child(
                                                        DrawerDescription::new()
                                                            .child("Change it here, then pay for the whole table."),
                                                    ),
                                            )
                                            .child(
                                                DrawerBody::new()
                                                    .look(Look::new().flex().flex_col().gap_4())
                                                    .child(
                                                        div()
                                                            .look(Look::new().flex().flex_col().gap_3())
                                                            .role(Role::List)
                                                            .children(
                                                                lines
                                                                    .cloned()
                                                                    .into_iter()
                                                                    .enumerate()
                                                                    .map(|(index, line)| {
                                                                        div()
                                                                            .id(line.name)
                                                                            .look(Look::new().flex().items_center().gap_3())
                                                                            .child(
                                                                                div()
                                                                                    .look(Look::new().min_w_0().flex_1())
                                                                                    .child(
                                                                                        div()
                                                                                            .look(
                                                                                                Look::new()
                                                                                                    .truncate()
                                                                                                    .text_size(px(13.0))
                                                                                                    .font_weight(FontWeight::MEDIUM),
                                                                                            )
                                                                                            .child(line.name),
                                                                                    )
                                                                                    .child(
                                                                                        div()
                                                                                            .look(
                                                                                                Look::new()
                                                                                                    .text_color(theme().muted_foreground)
                                                                                                    .truncate()
                                                                                                    .text_xs()
                                                                                                    .line_height(rems(1.0)),
                                                                                            )
                                                                                            .child(line.detail),
                                                                                    ),
                                                                            )
                                                                            .child(
                                                                                div()
                                                                                    .look(Look::new().flex().items_center().gap_1())
                                                                                    .child(
                                                                                        Button::new()
                                                                                            .variant(ButtonVariant::Outline)
                                                                                            .size(ButtonSize::IconSm)
                                                                                            .aria_label(format!("One less {}", line.name))
                                                                                            .on_click({
                                                                                                let index = index.clone();
                                                                                                let lines = lines.clone();
                                                                                                move |_| with_one_less(&mut lines.write(), index)
                                                                                            })
                                                                                            .child(MinusIcon::new()),
                                                                                    )
                                                                                    .child(
                                                                                        div()
                                                                                            .look(
                                                                                                Look::new()
                                                                                                    .w_6()
                                                                                                    .text_center()
                                                                                                    .text_size(px(13.0))
                                                                                                    .tabular(),
                                                                                            )
                                                                                            .child(line.count.to_string()),
                                                                                    )
                                                                                    .child(
                                                                                        Button::new()
                                                                                            .variant(ButtonVariant::Outline)
                                                                                            .size(ButtonSize::IconSm)
                                                                                            .aria_label(format!("One more {}", line.name))
                                                                                            .on_click({
                                                                                                let lines = lines.clone();
                                                                                                move |_| with_one_more(&mut lines.write(), index)
                                                                                            })
                                                                                            .child(PlusIcon::new()),
                                                                                    ),
                                                                            )
                                                                            .child(
                                                                                div()
                                                                                    .look(
                                                                                        Look::new()
                                                                                            .w(rems(3.5))
                                                                                            .text_right()
                                                                                            .text_size(px(13.0))
                                                                                            .tabular(),
                                                                                    )
                                                                                    .child(price_of(line.cents * line.count)),
                                                                            )
                                                                    }),
                                                            ),
                                                    )
                                                    .child(
                                                        Segments::new()
                                                            .label("Tip")
                                                            .value(tip())
                                                            .segments(tip_segments())
                                                            .on_value_change(move |next: String| tip.set(next)),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().flex().flex_col().gap_1p5())
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        cn([
                                                                            line_look(),
                                                                            Look::new().text_color(theme().muted_foreground),
                                                                        ]),
                                                                    )
                                                                    .child(div().child("Items"))
                                                                    .child(div().child(price_of(subtotal))),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        cn([
                                                                            line_look(),
                                                                            Look::new().text_color(theme().muted_foreground),
                                                                        ]),
                                                                    )
                                                                    .child(div().child("Tip"))
                                                                    .child(div().child(price_of(tip_amount))),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        cn([
                                                                            line_look(),
                                                                            Look::new().font_weight(FontWeight::MEDIUM),
                                                                        ]),
                                                                    )
                                                                    .child(div().child("Total"))
                                                                    .child(div().child(price_of(total))),
                                                            ),
                                                    ),
                                            )
                                            .child(
                                                DrawerFooter::new()
                                                    .child(
                                                        Button::new()
                                                            .look(Look::new().w_full())
                                                            .size(ButtonSize::Lg)
                                                            .on_click(move |_| is_paid.set(true))
                                                            .child(format!("Pay {}", price_of(total))),
                                                    )
                                                    .child(
                                                        DrawerClose::new()
                                                            .look(button_variants(ButtonVariant::Ghost, ButtonSize::Lg))
                                                            .child("Keep ordering"),
                                                    ),
                                            )
                                    }),
                            ),
                    ),
            )
    }
}
