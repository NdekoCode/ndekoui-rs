use gpui::Role;
use ndekoui_gpui::effect::use_cleanup_effect;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::input::Input;
use crate::components::ui::page_moves::{
    named_place, reveal_in, scroll_to_start, use_named_scroll,
};
use crate::components::ui::select_native::{SelectNative, SelectOption};

use super::parts::reading::{Reading, TOP_GAP, follow, section_id_of, section_mark};

#[derive(Clone)]
struct Topic {
    group: usize,
    name: &'static str,
    text: &'static str,
    example: &'static str,
}

const GROUPS: [&str; 3] = ["Start", "Orders", "Deliveries"];

const TOPICS: [Topic; 9] = [
    Topic {
        group: 0,
        name: "Get a key",
        text: "Each shop has one key. Create it from the settings, store it on your server, and never send it to a browser.",
        example: "Authorization: Bearer shop_key",
    },
    Topic {
        group: 0,
        name: "Limits",
        text: "A key can make sixty calls a minute. Past that, the answer tells you how many seconds to wait.",
        example: "Retry-After: 12",
    },
    Topic {
        group: 0,
        name: "Errors",
        text: "Every error has a short code for your program and a sentence for a person.",
        example: "{ \"code\": \"sold_out\" }",
    },
    Topic {
        group: 1,
        name: "Create an order",
        text: "Send the lines and the day. The order stays a draft until you confirm it.",
        example: "POST /orders",
    },
    Topic {
        group: 1,
        name: "Change an order",
        text: "Lines can change until the order is in the oven. After that the answer is an error with the code too_late.",
        example: "PATCH /orders/1042",
    },
    Topic {
        group: 1,
        name: "Cancel an order",
        text: "Cancelling is free until six the evening before.",
        example: "DELETE /orders/1042",
    },
    Topic {
        group: 2,
        name: "Track the van",
        text: "The position updates every thirty seconds while the van is on the road.",
        example: "GET /deliveries/88/position",
    },
    Topic {
        group: 2,
        name: "Proof of delivery",
        text: "A signature or a photo, kept for ninety days.",
        example: "GET /deliveries/88/proof",
    },
    Topic {
        group: 2,
        name: "Missed deliveries",
        text: "The van comes back once, on the same day. You receive a message with the new hour.",
        example: "delivery.missed",
    },
];

fn frame_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .grid()
        .h(rems(32.0))
        .w_full()
        .min_w_0()
        .max_w(rems(64.0))
        .grid_lines(&[Track::Auto, Track::Fr(1.0)])
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .md(|look| {
            look.grid_columns(&[Track::Rem(14.0), Track::Fr(1.0)])
                .grid_rows(1)
        })
}

fn link_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-current=location", |look| {
            look.bg(theme().foreground.opacity(0.06))
                .text_color(theme().foreground)
        })
}

fn topics_in(group: usize) -> Vec<usize> {
    let indexes = 0..TOPICS.len();
    indexes
        .filter(|index| TOPICS[*index].group == group)
        .collect()
}

fn topics_matching(group: usize, query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    let mut topics = topics_in(group);
    topics.retain(|index| TOPICS[*index].name.to_lowercase().contains(&query));
    topics
}

fn groups_matching(query: &str) -> Vec<usize> {
    let groups = 0..GROUPS.len();
    groups
        .filter(|group| !topics_matching(*group, query).is_empty())
        .collect()
}

fn current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("location")
}

fn topic_number(value: &str) -> usize {
    value.parse().unwrap_or_default()
}

fn topic_select_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .h_9()
        .min_w_0()
        .flex_1()
        .rounded(theme().radius_md)
        .px_2()
        .text_base()
        .line_height(rems(1.5))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
}

fn topic_option(index: usize) -> SelectOption {
    SelectOption::new()
        .value(index.to_string())
        .child(TOPICS[index].name)
}

pub struct Scrollspy04 {
    key: Key,
}

component!(Scrollspy04);
ndekoui_gpui::default_new!(Scrollspy04);

#[allow(dead_code)]
impl Scrollspy04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Scrollspy04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reading = use_signal(window, cx, Reading::default);
        let query = use_signal(window, cx, String::new);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let go_to = {
            let base = base.clone();
            move |index: usize| {
                let base = base.peek();
                scroll_to_start(&base, &section_id_of(&base, index), TOP_GAP);
            }
        };
        let link_id = {
            let base = base.clone();
            move |index: usize| {
                let base = base.peek();
                format!("{}-link-{index}", *base)
            }
        };
        let list_id = format!("{}-links", base.peek());
        let links = use_named_scroll(window, cx, &list_id);
        let pages = use_named_scroll(window, cx, &base.peek());
        use_cleanup_effect(window, cx, {
            let link_id = link_id.clone();
            let reading = reading.clone();
            move || {
                let index = reading.read().index;
                reveal_in(&list_id, &link_id(index), 24.0);
            }
        });
        div()
            .look(frame_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .p_3()
                            .md(|look| look.hidden()),
                    )
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Section")
                            .child(
                                div().look(Look::new().min_w_0().flex_1()).child(
                                    SelectNative::new()
                                        .look(topic_select_look())
                                        .aria_label("Section")
                                        .value(reading.read().index.to_string())
                                        .on_change({
                                            let go_to = go_to.clone();
                                            move |event| go_to(topic_number(&event.value()))
                                        })
                                        .children((0..TOPICS.len()).map(topic_option)),
                                ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_r()
                            .border_color(theme().border)
                            .hidden()
                            .min_h_0()
                            .flex_col()
                            .md(|look| look.flex()),
                    )
                    .role(Role::Complementary)
                    .child(
                        div().look(Look::new().p_3().pb_1()).child(
                            Input::new()
                                .placeholder("Filter")
                                .aria_label("Filter the sections")
                                .value(query.read().clone())
                                .on_value_change({
                                    let query = query.clone();
                                    move |next: String| query.set(next)
                                }),
                        ),
                    )
                    .child(
                        html::tag()
                            .scroller(links)
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h_0()
                                    .flex_1()
                                    .flex_col()
                                    .gap_3()
                                    .overflow_y_scroll()
                                    .p_3(),
                            )
                            .role(Role::Navigation)
                            .aria_label("Sections")
                            .children(groups_matching(&query.read()).into_iter().map(|group| {
                                div()
                                    .id(group)
                                    .look(Look::new().flex().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .px_2()
                                                    .pb_1()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(GROUPS[group]),
                                    )
                                    .children(
                                        topics_matching(group, &query.read()).into_iter().map(
                                            |index| {
                                                html::button()
                                                    .key(index)
                                                    .look(link_look())
                                                    .id(link_id(index))
                                                    .when_some(
                                                        current_of(reading.read().index == index),
                                                        |parent, text| parent.aria_current(text),
                                                    )
                                                    .on_click({
                                                        let go_to = go_to.clone();
                                                        let index = index.clone();
                                                        move |_| go_to(index)
                                                    })
                                                    .child(TOPICS[index].name)
                                                    .child(named_place(link_id(index)))
                                            },
                                        ),
                                    )
                            }))
                            .when(groups_matching(&query.read()).is_empty(), |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .px_2()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .role(Role::Status)
                                        .child("No section has that name"),
                                )
                            }),
                    ),
            )
            .child(
                html::tag()
                    .scroller(pages)
                    .look(
                        Look::new()
                            .min_h_0()
                            .overflow_y_scroll()
                            .px_5()
                            .py_6()
                            .focus_visible(|look| {
                                look.inset_ring(px(2.0), theme().ring.opacity(0.4))
                            })
                            .md(|look| look.px_8()),
                    )
                    .id(base.peek().clone())
                    .tabindex(0)
                    .role(Role::Region)
                    .aria_label("Documentation")
                    .on_scroll(move |_| follow(&base.peek(), reading))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_8().pb_24())
                            .children((0..TOPICS.len()).map(|index| {
                                div()
                                    .id(index)
                                    .look(Look::new().flex().flex_col().gap_2())
                                    .child(named_place(section_id_of(&base.peek(), index)))
                                    .child(section_mark(&base.peek(), index))
                                    .child(
                                        html::tag()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(GROUPS[TOPICS[index].group]),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_lg()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child(TOPICS[index].name),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .max_w(rems(35.0))
                                                    .text_sm()
                                                    .line_height(relative(1.625)),
                                            )
                                            .child(TOPICS[index].text),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().foreground.opacity(0.04))
                                                    .flex()
                                                    .min_h_10()
                                                    .items_center()
                                                    .gap_2()
                                                    .rounded(theme().radius_lg)
                                                    .pr_1()
                                                    .pl_3(),
                                            )
                                            .child(
                                                div()
                                                    .look(cn([
                                                        Look::new().font_family(MONO),
                                                        Look::new()
                                                            .min_w_0()
                                                            .flex_1()
                                                            .truncate()
                                                            .font_family(MONO)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    ]))
                                                    .child(TOPICS[index].example),
                                            )
                                            .child(
                                                CopyButton::new()
                                                    .text(TOPICS[index].example)
                                                    .label("Copy the example"),
                                            ),
                                    )
                            })),
                    ),
            )
    }
}
