use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::page_moves::{named_place, scroll_to_start, use_named_scroll};

use super::parts::reading::{Reading, TOP_GAP, follow, section_id_of, section_mark};

#[derive(Clone)]
struct Part {
    title: &'static str,
    is_inner: bool,
    text: &'static str,
}

const PARTS: [Part; 7] = [
    Part {
        title: "Before you start",
        is_inner: false,
        text: "A starter is flour and water that has learned to rise. Keep it in a glass jar, on a shelf where the warmth of the oven never reaches it.",
    },
    Part {
        title: "Choose the flour",
        is_inner: true,
        text: "Rye wakes up faster than wheat and forgives a missed day. Buy small bags, because old flour makes a tired starter that smells of paste.",
    },
    Part {
        title: "Weigh, never guess",
        is_inner: true,
        text: "Equal weights of flour and water give a paste that pours slowly from a spoon. A cup of flour can be a third heavier than the next one, so use a scale.",
    },
    Part {
        title: "The first week",
        is_inner: false,
        text: "Feed it once a day at the same hour. On the third day it may go flat and smell sharp. That is the moment most people throw it away, and it is one feeding from working.",
    },
    Part {
        title: "Signs of life",
        is_inner: true,
        text: "Look for a dome, then for small holes on the side of the glass. When it doubles in four hours, two days in a row, it can lift a loaf.",
    },
    Part {
        title: "Keeping it going",
        is_inner: false,
        text: "In the cold room it needs one feeding a week. Take it out the evening before you bake, feed it, and leave it covered with a cloth.",
    },
    Part {
        title: "When you travel",
        is_inner: true,
        text: "Spread a spoonful on baking paper, let it dry for a day, and break it into flakes. They keep for a year and wake up in warm water.",
    },
];

fn frame_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .grid()
        .h(rems(26.0))
        .w_full()
        .min_w_0()
        .max_w(rems(48.0))
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .sm(|look| look.grid_columns(&[Track::Fr(1.0), Track::Rem(13.0)]))
}

fn link_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .truncate()
        .rounded(theme().radius_md)
        .pr_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-current=location", |look| {
            look.text_color(theme().foreground)
        })
}

fn mark_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .absolute()
        .top_1p5()
        .left_0()
        .h_5()
        .w_0p5()
        .rounded_full()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

const LINK_PX: usize = 32;

fn indent_of(is_inner: bool) -> Look {
    if is_inner {
        return Look::new().pl_7();
    }
    Look::new().pl_3p5()
}

fn heading_look_of(is_inner: bool) -> Look {
    if is_inner {
        return Look::new()
            .text_sm()
            .line_height(rems(1.25))
            .font_weight(FontWeight::MEDIUM);
    }
    Look::new()
        .text_lg()
        .line_height(rems(1.75))
        .font_weight(FontWeight::SEMIBOLD)
}

fn mark_style_of(index: usize) -> Look {
    let top = index * LINK_PX;
    Look::new().translate_y(px(top as f32))
}

fn current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("location")
}

pub struct Scrollspy01 {
    key: Key,
}

component!(Scrollspy01);
ndekoui_gpui::default_new!(Scrollspy01);

#[allow(dead_code)]
impl Scrollspy01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Scrollspy01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reading = use_signal(window, cx, Reading::default);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let pages = use_named_scroll(window, cx, &base.peek());
        let go_to = {
            let base = base.clone();
            move |index: usize| {
                let base = base.peek();
                scroll_to_start(&base, &section_id_of(&base, index), TOP_GAP);
            }
        };
        div()
            .look(frame_look())
            .child(
                html::tag()
                    .scroller(pages)
                    .look(
                        Look::new()
                            .min_h_0()
                            .overflow_y_scroll()
                            .px_6()
                            .py_5()
                            .focus_visible(|look| {
                                look.inset_ring(px(2.0), theme().ring.opacity(0.4))
                            }),
                    )
                    .id(base.peek().clone())
                    .tabindex(0)
                    .role(Role::Region)
                    .aria_label("How to keep a starter")
                    .on_scroll({
                        let reading = reading.clone();
                        move |_| follow(&base.peek(), reading)
                    })
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_6().pb_10())
                            .children((0..PARTS.len()).map(|index| {
                                div()
                                    .id(index)
                                    .look(Look::new().flex().flex_col().gap_1p5())
                                    .child(named_place(section_id_of(&base.peek(), index)))
                                    .child(section_mark(&base.peek(), index))
                                    .child(
                                        html::tag()
                                            .look(heading_look_of(PARTS[index].is_inner))
                                            .child(PARTS[index].title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_sm()
                                                    .line_height(relative(1.625)),
                                            )
                                            .child(PARTS[index].text),
                                    )
                            })),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_l()
                            .border_color(theme().border)
                            .hidden()
                            .flex_col()
                            .gap_2()
                            .p_4()
                            .sm(|look| look.flex()),
                    )
                    .role(Role::Navigation)
                    .aria_label("On this page")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .px_3p5()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("On this page"),
                    )
                    .child(
                        div()
                            .look(Look::new().relative())
                            .child(
                                div()
                                    .look(cn([mark_look(), mark_style_of(reading.read().index)]))
                                    .data("aria-hidden", true),
                            )
                            .children((0..PARTS.len()).map(|index| {
                                html::button()
                                    .key(index)
                                    .look(cn([link_look(), indent_of(PARTS[index].is_inner)]))
                                    .when_some(
                                        current_of(reading.read().index == index),
                                        |parent, text| parent.aria_current(text),
                                    )
                                    .on_click({
                                        let go_to = go_to.clone();
                                        let index = index.clone();
                                        move |_| go_to(index)
                                    })
                                    .child(PARTS[index].title)
                            })),
                    ),
            )
    }
}
