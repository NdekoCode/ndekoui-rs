use ndekoui_gpui::icons::{FileTextIcon, Icon, PencilIcon, SearchIcon, UsersIcon};
use ndekoui_gpui::motion::use_scroll_container;
use ndekoui_gpui::prelude::*;

use crate::components::core::stacking_cards::{StackingCard, StackingCards};

#[derive(Clone, Copy)]
struct Principle {
    title: &'static str,
    text: &'static str,
    icon: Icon,
}

const PRINCIPLES: [Principle; 4] = [
    Principle {
        title: "Read the brief again",
        text: "Before anyone comments on a screen, someone reads the problem out loud. Half of the feedback answers a question nobody asked.",
        icon: FileTextIcon,
    },
    Principle {
        title: "Fill it with real data",
        text: "Long names, empty lists, a price with six digits. A design that only works with the sample data is not finished.",
        icon: SearchIcon,
    },
    Principle {
        title: "Remove one thing",
        text: "Every review ends with one element taken out. If nobody misses it a week later, it stays out.",
        icon: PencilIcon,
    },
    Principle {
        title: "Show five people",
        text: "Five people who were not in the room try it while we watch, without a word from us.",
        icon: UsersIcon,
    },
];

fn principle_card((index, principle): (usize, Principle)) -> AnyElement {
    let number = index + 1;
    let total = PRINCIPLES.len();
    let position = format!("{number} of {total}");

    StackingCard::new()
        .key(principle.title)
        .look(
            Look::new()
                .bg(theme().card)
                .ring(theme().hairline, theme().border)
                .max_w(rems(28.0))
                .rounded(theme().radius_2xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ]),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .flex()
                        .h(px(220.0))
                        .flex_col()
                        .justify_between()
                        .p_6(),
                )
                .child(
                    div()
                        .look(Look::new().flex().items_center().justify_between())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .gem_plate(theme().primary)
                                        .size_9()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .rounded(theme().radius_lg),
                                )
                                .child(
                                    (principle.icon)
                                        .draw()
                                        .look(Look::new().size_4())
                                        .into_any_element(),
                                ),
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
                                .child(position),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().foreground)
                                        .text_base()
                                        .line_height(rems(1.5))
                                        .font_weight(FontWeight::SEMIBOLD),
                                )
                                .child(principle.title),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0)),
                                )
                                .child(principle.text),
                        ),
                ),
        )
        .into_any_element()
}

pub struct StackingCardsPrinciples {
    key: Key,
}

component!(StackingCardsPrinciples);
ndekoui_gpui::default_new!(StackingCardsPrinciples);

#[allow(dead_code)]
impl StackingCardsPrinciples {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for StackingCardsPrinciples {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let container_ref = use_scroll_container(window, cx);
        let principles = PRINCIPLES.into_iter().enumerate();

        div()
            .id("scroller")
            .track_scroll(&container_ref.handle())
            .look(
                Look::new()
                    .relative()
                    .h(px(400.0))
                    .w_full()
                    .overflow_y_scroll()
                    .rounded(theme().radius_xl)
                    .px_4()
                    .sm(|look| look.px_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h(px(120.0))
                            .flex_col()
                            .justify_end()
                            .gap_1()
                            .pb_2()
                            .text_center(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .text_base()
                                    .line_height(rems(1.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child("How we review a design"),
                    ),
            )
            .child(
                StackingCards::new()
                    .container_ref(container_ref)
                    .frame_look(Look::new().h(px(400.0)))
                    .peek(12.0)
                    .children(principles.map(principle_card)),
            )
            .child(div().look(Look::new().h(px(160.0))))
    }
}
