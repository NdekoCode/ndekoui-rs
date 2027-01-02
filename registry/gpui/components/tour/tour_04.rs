use gpui::{ClickEvent, Role};
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CalculatorIcon, CheckIcon, GiftIcon, MapPinIcon, TruckIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dialog::{Dialog, DialogContent, DialogDescription, DialogTitle};

#[derive(Clone)]
struct News {
    title: &'static str,
    text: &'static str,
    date: &'static str,
    action: &'static str,
}

const NEWS: [News; 4] = [
    News {
        title: "The van on a map",
        text: "Customers follow their delivery from the shop to the door, and stop calling at eight.",
        date: "12 Mar",
        action: "Turn on the map",
    },
    News {
        title: "Weekly plans",
        text: "An order that repeats by itself, with a pause for holidays.",
        date: "28 Feb",
        action: "Create a plan",
    },
    News {
        title: "Night list on paper",
        text: "Print the list for the bakers in large letters, sorted by oven.",
        date: "9 Feb",
        action: "Print tonight's list",
    },
    News {
        title: "Two tills",
        text: "Open a second till on a busy Saturday. Both write in the same book.",
        date: "20 Jan",
        action: "Add a till",
    },
];

fn item_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-current=true", |look| {
            look.bg(theme().foreground.opacity(0.06))
        })
        .max_sm(|look| look.w_auto().flex_shrink_0())
}

fn picture_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .h(rems(11.0))
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded(theme().radius_lg)
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

#[derive(Clone, Debug, PartialEq)]
struct Board {
    current: usize,
    seen: Vec<usize>,
    tried: Vec<usize>,
}

impl Board {
    fn new() -> Self {
        Self {
            current: 0,
            seen: vec![3],
            tried: Vec::new(),
        }
    }

    fn show(&mut self, index: usize) {
        self.current = index;
        if !self.seen.contains(&index) {
            self.seen.push(index);
        }
    }

    fn unread(&self) -> usize {
        NEWS.len() - self.seen.len()
    }

    fn read_all(&mut self) {
        self.seen = (0..NEWS.len()).collect();
    }

    fn trigger_label(&self) -> String {
        match self.unread() {
            0 => "What is new".to_string(),
            count => format!("What is new, {count} unread"),
        }
    }
}

fn current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("true")
}

fn map_picture() -> Roots {
    Roots::new()
        .child(
            div().look(
                Look::new()
                    .border_color(theme().foreground.opacity(0.2))
                    .absolute()
                    .top_1_2()
                    .right_10()
                    .left_10()
                    // GPUI cuts a border at the middle of its box.
                    .h(px(4.0))
                    .border_t_2()
                    .border_dashed(),
            ),
        )
        .child(
            div().look(
                Look::new()
                    .bg(theme().foreground.opacity(0.2))
                    .absolute()
                    .top_1_2()
                    .left_9()
                    .size_3()
                    .translate_y(relative(-0.5))
                    .rounded_full(),
            ),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .bg(theme().primary.opacity(0.15))
                        .text_color(theme().primary_ink)
                        .absolute()
                        .top_1_2()
                        .left_1_2()
                        .flex()
                        .size_12()
                        .translate(relative(-0.5), relative(-0.5))
                        .items_center()
                        .justify_center()
                        .rounded_full(),
                )
                .child(TruckIcon::new().look(Look::new().size_6())),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().foreground.opacity(0.6))
                        .absolute()
                        .top_1_2()
                        .right_7()
                        .translate_y(relative(-0.5)),
                )
                .child(MapPinIcon::new().look(Look::new().bg(theme().card).size_6())),
        )
}

fn plan_picture() -> AnyElement {
    div()
        .look(Look::new().grid().grid_cols(7).gap_1p5())
        .data("aria-hidden", true)
        .children((0..21_usize).map(|day| {
            div().id(day).look(cn([
                Look::new().size_5().rounded(theme().radius_md),
                day_look_of(day),
            ]))
        }))
        .into_any_element()
}

fn day_look_of(day: usize) -> Look {
    match day % 7 {
        1 | 4 => Look::new().bg(theme().primary.opacity(0.7)),
        _ => Look::new().bg(theme().foreground.opacity(0.07)),
    }
}

fn list_picture() -> AnyElement {
    div()
        .look(
            Look::new()
                .surface_raised()
                .mt_10()
                .flex()
                .w(rems(11.0))
                .flex_col()
                .gap_3()
                .rounded_t(theme().radius_lg)
                .p_4()
                .pb_10(),
        )
        .data("aria-hidden", true)
        .child(
            div().look(
                Look::new()
                    .bg(theme().foreground.opacity(0.6))
                    .h_2p5()
                    .w_20()
                    .rounded_full(),
            ),
        )
        .child(
            div().look(
                Look::new()
                    .bg(theme().foreground.opacity(0.15))
                    .h_2()
                    .w_full()
                    .rounded_full(),
            ),
        )
        .child(
            div().look(
                Look::new()
                    .bg(theme().foreground.opacity(0.15))
                    .h_2()
                    .w(rems(7.0))
                    .rounded_full(),
            ),
        )
        .child(
            div().look(
                Look::new()
                    .bg(theme().foreground.opacity(0.6))
                    .mt_1()
                    .h_2p5()
                    .w_24()
                    .rounded_full(),
            ),
        )
        .child(
            div().look(
                Look::new()
                    .bg(theme().foreground.opacity(0.15))
                    .h_2()
                    .w_full()
                    .rounded_full(),
            ),
        )
        .into_any_element()
}

fn till_picture() -> AnyElement {
    div()
        .look(Look::new().flex().items_end().gap_4())
        .data("aria-hidden", true)
        .child(
            div()
                .look(
                    Look::new()
                        .surface_raised()
                        .text_color(theme().primary_ink)
                        .flex()
                        .h_24()
                        .w_20()
                        .items_center()
                        .justify_center()
                        .rounded(theme().radius_lg),
                )
                .child(CalculatorIcon::new().look(Look::new().size_8())),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .surface_raised()
                        .text_color(theme().muted_foreground)
                        .flex()
                        .h_20()
                        .w_16()
                        .items_center()
                        .justify_center()
                        .rounded(theme().radius_lg),
                )
                .child(CalculatorIcon::new().look(Look::new().size_6())),
        )
        .into_any_element()
}

fn picture_of(index: usize) -> Roots {
    match index {
        0 => map_picture(),
        1 => Roots::new().child(plan_picture()),
        2 => Roots::new().child(list_picture()),
        _ => Roots::new().child(till_picture()),
    }
}

struct NewsPage {
    key: Key,
    index: usize,
    board: Signal<Board>,
}

component!(NewsPage);

impl NewsPage {
    #[track_caller]
    pub fn new(board: Signal<Board>) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            board,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for NewsPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { index, board, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .min_w_0()
                    .flex_1()
                    .flex_col()
                    .gap_4()
                    .p_4(),
            )
            .child(div().look(picture_look()).children(picture_of(index)))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(NEWS[index].date),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_lg()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child(NEWS[index].title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_h_10()
                                    .text_size(px(13.0)),
                            )
                            .child(NEWS[index].text),
                    ),
            )
            .child(
                div()
                    .look(Look::new().mt_auto().flex().h_9().items_center())
                    .map(|parent| {
                        if board.read().tried.contains(&index) {
                            return parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().success_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_size(px(13.0)),
                                    )
                                    .role(Role::Status)
                                    .child(CheckIcon::new().look(Look::new().size_4()))
                                    .child("It is waiting in the menu"),
                            );
                        }
                        parent.child(
                            Button::new()
                                .on_click({
                                    let index = index.clone();
                                    move |_| board.write().tried.push(index)
                                })
                                .child(NEWS[index].action),
                        )
                    }),
            )
    }
}

pub struct Tour04 {
    key: Key,
}

component!(Tour04);
ndekoui_gpui::default_new!(Tour04);

#[allow(dead_code)]
impl Tour04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tour04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let board = use_signal(window, cx, Board::new);
        let is_open = use_signal(window, cx, || false);
        let open_first = {
            let board = board.clone();
            let is_open = is_open.clone();
            move |_: ClickEvent| {
                let current = board.peek().current;
                board.write().show(current);
                is_open.set(true);
            }
        };
        div()
            .look(Look::new().flex().flex_col().items_center().gap_2())
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .aria_label(board.read().trigger_label())
                    .aria_haspopup("dialog")
                    .on_click(open_first)
                    .child(GiftIcon::new())
                    .child("What is new")
                    .when(
                        board.read().unread() > 0,
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .bg(theme().primary)
                                                .text_color(theme().primary_foreground)
                                                .flex()
                                                .h_5()
                                                .min_w_5()
                                                .items_center()
                                                .justify_center()
                                                .rounded_full()
                                                .px_1()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .tabular(),
                                        )
                                        .child(board.read().unread().to_string()),
                                )
                        },
                    ),
            )
            .child(
                Dialog::new()
                    .open(*is_open.read())
                    .on_open_change(move |next: bool| is_open.set(next))
                    .child(
                        DialogContent::new()
                            .look(Look::new().max_w(rems(42.0)).p_0())
                            .content_look(Look::new().gap_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .hairline_b()
                                            .border_color(theme().border)
                                            .flex()
                                            .h_12()
                                            .items_center()
                                            .gap_2()
                                            .pr_12()
                                            .pl_4(),
                                    )
                                    .child(
                                        DialogTitle::new()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child("What is new"),
                                    )
                                    .child(
                                        DialogDescription::new()
                                            .look(Look::new().sr_only())
                                            .child("Four changes since January"),
                                    )
                                    .child(
                                        Button::new()
                                            .look(Look::new().ml_auto())
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .disabled(board.read().unread() == 0)
                                            .on_click({
                                                let board = board.clone();
                                                move |_| board.write().read_all()
                                            })
                                            .child("Mark all as read"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .sm(|look| look.min_h_96().flex_row()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .hairline_b()
                                                    .border_color(theme().border)
                                                    .flex()
                                                    .gap_1()
                                                    .overflow_x_scroll()
                                                    .p_2()
                                                    .sm(|look| {
                                                        look
                                                            .hairline_r()
                                                            .w(rems(13.0))
                                                            .flex_shrink_0()
                                                            .flex_col()
                                                            .border_b_0()
                                                    }),
                                            )
                                            .role(Role::Navigation)
                                            .aria_label("Changes")
                                            .children(
                                                (0..NEWS.len())
                                                    .map(|index| {
                                                        html::button()
                                                            .key(index)
                                                            .look(item_look())
                                                            .when_some(
                                                                current_of(board.read().current == index),
                                                                |parent, text| parent.aria_current(text),
                                                            )
                                                            .on_click({
                                                                let board = board.clone();
                                                                let index = index.clone();
                                                                move |_| board.write().show(index)
                                                            })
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
                                                                            .child(NEWS[index].title),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_color(theme().muted_foreground)
                                                                                    .text_xs()
                                                                                    .line_height(rems(1.0)),
                                                                            )
                                                                            .child(NEWS[index].date),
                                                                    ),
                                                            )
                                                            .when(
                                                                !board.read().seen.contains(&index),
                                                                |parent| {
                                                                    parent
                                                                        .child(
                                                                            div()
                                                                                .look(
                                                                                    Look::new()
                                                                                        .bg(theme().primary)
                                                                                        .size_2()
                                                                                        .flex_shrink_0()
                                                                                        .rounded_full(),
                                                                                )
                                                                                .child(div().look(Look::new().sr_only()).child("Unread")),
                                                                        )
                                                                },
                                                            )
                                                    }),
                                            ),
                                    )
                                    .children(
                                        [board.read().current]
                                            .into_iter()
                                            .map(|index| NewsPage::new(board).key(index).index(index)),
                                    ),
                            ),
                    ),
            )
    }
}
