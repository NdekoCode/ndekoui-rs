use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{
    OpenChangeReason, Popover, PopoverContent, PopoverTrigger, Side,
};

#[derive(Clone)]
struct Hint {
    title: &'static str,
    text: &'static str,
}

const HINTS: [Hint; 3] = [
    Hint {
        title: "Quantities take sums",
        text: "Write 12+6 and leave the field. It becomes 18.",
    },
    Hint {
        title: "Days without a van",
        text: "Greyed days have no delivery. The customer can still come to the shop.",
    },
    Hint {
        title: "Prices follow the plan",
        text: "Weekly customers pay five percent less. You can change it for one order.",
    },
];

const DAYS: [(&str, bool); 5] = [
    ("Mon", false),
    ("Tue", true),
    ("Wed", true),
    ("Thu", false),
    ("Fri", true),
];

const LOAF_CENTS: usize = 608;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w_96()
        .flex_col()
        .gap_5()
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn dot_look() -> Look {
    Look::new()
        .group("dot")
        .flex()
        .size_6()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .starting(|look| look.scale(0.5).opacity(0.0))
}

fn dot_face_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .ring(px(4.0), theme().primary.opacity(0.25))
        .block()
        .size_2()
        .rounded_full()
        .transition(Moves::SHADOW | Moves::MOVE, 200, Curve::Default)
        .group_hover("dot", |look| look.ring_color(theme().primary.opacity(0.4)))
        .group_data("dot", "popup-open", |look| look.scale(0.75))
        .motion_reduce(|look| look.no_transition())
}

fn day_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().border)
        .flex()
        .h_9()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .unless_data("aria-pressed", |look| {
            look.hover(|look| look.bg(theme().foreground.opacity(0.05)))
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
        .disabled(|look| look.pointer_events_none().opacity(0.4))
        .when_data("aria-pressed", |look| {
            look.bg(theme().primary)
                .text_color(theme().primary_foreground)
        })
}

fn sum_of(text: &str) -> Option<usize> {
    let numbers = text.split('+').map(|part| part.trim().parse::<usize>());
    let numbers: Result<Vec<usize>, _> = numbers.collect();
    let sum = numbers.ok()?.into_iter().sum::<usize>();
    (sum <= 9999).then_some(sum)
}

fn price_text_of(count: Option<usize>) -> String {
    let Some(count) = count else {
        return "Check the quantity".to_string();
    };
    let cents = count * LOAF_CENTS;
    let whole = cents / 100;
    let rest = cents % 100;
    format!("${whole}.{rest:02}")
}

fn left_text_of(seen: &[usize]) -> String {
    let left = HINTS.len() - seen.len();
    match left {
        0 => "Every hint has been read".to_string(),
        left => format!("{} on this page", count_of(left, "hint", None)),
    }
}

struct HintDot {
    key: Key,
    index: usize,
    seen: Signal<Vec<usize>>,
}

component!(HintDot);

impl HintDot {
    #[track_caller]
    pub fn new(seen: Signal<Vec<usize>>) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            seen,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for HintDot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { index, seen, .. } = self;

        let is_open = use_signal(window, cx, || false);
        let change_open = {
            let is_open = is_open.clone();
            move |change: (bool, OpenChangeReason)| is_open.set(change.0)
        };
        let understand = {
            let index = index.clone();
            let is_open = is_open.clone();
            move |_: ClickEvent| {
                is_open.set(false);
                seen.write().push(index);
            }
        };
        Popover::new()
            .open(*is_open.read())
            .on_open_change(change_open)
            .child(
                PopoverTrigger::new()
                    .look(dot_look())
                    .aria_label(format!("Hint: {}", HINTS[index].title))
                    .child(div().look(dot_face_look())),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().flex().w_64().flex_col().gap_3().p_3())
                    .side(Side::Top)
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(HINTS[index].title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(HINTS[index].text),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_fit())
                            .size(ButtonSize::Sm)
                            .on_click(understand)
                            .child("Understood"),
                    ),
            )
    }
}

pub struct Tour03 {
    key: Key,
}

component!(Tour03);
ndekoui_gpui::default_new!(Tour03);

#[allow(dead_code)]
impl Tour03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tour03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let field_id = use_signal(window, cx, || id);
        let seen = use_signal(window, cx, Vec::<usize>::new);
        let quantity = use_signal(window, cx, || "12".to_string());
        let day = use_signal(window, cx, || 1_usize);
        let settle_quantity = {
            let quantity = quantity.clone();
            move |_: ()| {
                let sum = sum_of(&quantity.peek());
                if let Some(sum) = sum {
                    quantity.set(sum.to_string());
                }
            }
        };
        let hide_all = {
            let seen = seen.clone();
            move |_: ClickEvent| seen.set((0..HINTS.len()).collect())
        };
        div()
            .look(Look::new().flex().w_full().max_w_96().flex_col().gap_3())
            .child(
                div()
                    .look(card_look())
                    .role(Role::Region)
                    .aria_label("New order")
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(Look::new().flex().h_6().items_center().gap_1())
                                    .child(
                                        html::label()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .r#for(field_id.peek().clone())
                                            .child("Rye loaves"),
                                    )
                                    .when(!seen.read().contains(&0), |parent| {
                                        parent.child(HintDot::new(seen).index(0))
                                    }),
                            )
                            .child(
                                html::tag().on_focus_out(settle_quantity).child(
                                    Input::new()
                                        .look(Look::new().tabular())
                                        .id(field_id.peek().clone())
                                        .aria_invalid(sum_of(&quantity.read()).is_none())
                                        .value(quantity.read().clone())
                                        .on_value_change({
                                            let quantity = quantity.clone();
                                            move |next: String| quantity.set(next)
                                        }),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(Look::new().flex().h_6().items_center().gap_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Day"),
                                    )
                                    .when(!seen.read().contains(&1), |parent| {
                                        parent.child(HintDot::new(seen).index(1))
                                    }),
                            )
                            .child(
                                div()
                                    .look(Look::new().grid().grid_cols(5).gap_1p5())
                                    .role(Role::Group)
                                    .aria_label("Day")
                                    .children((0..DAYS.len()).map(|index| {
                                        html::button()
                                            .key(index)
                                            .look(day_look())
                                            .aria_pressed(*day.read() == index)
                                            .disabled(!DAYS[index].1)
                                            .on_click({
                                                let day = day.clone();
                                                let index = index.clone();
                                                move |_| day.set(index)
                                            })
                                            .child(DAYS[index].0)
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .hairline_t()
                                    .border_color(theme().border)
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .pt_4(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().h_6().items_center().gap_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Total"),
                                    )
                                    .when(!seen.read().contains(&2), |parent| {
                                        parent.child(HintDot::new(seen).index(2))
                                    }),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_base()
                                            .line_height(rems(1.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .tabular(),
                                    )
                                    .child(price_text_of(sum_of(&quantity.read()))),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_7()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .role(Role::Status)
                            .child(left_text_of(&seen.read())),
                    )
                    .map(|parent| {
                        if seen.read().len() == HINTS.len() {
                            return parent.child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| seen.set(Vec::new()))
                                    .child("Show them again"),
                            );
                        }
                        parent.child(
                            Button::new()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(hide_all)
                                .child("Hide the hints"),
                        )
                    }),
            )
    }
}
