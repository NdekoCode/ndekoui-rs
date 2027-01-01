use gpui::Role;
use ndekoui_gpui::html::ScrollEvent;
use ndekoui_gpui::icons::{ClockIcon, ListTreeIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::lib::words::count_of;

use super::parts::surface::card_look;

const WORDS_PER_MINUTE: usize = 200;

const OFFSET: f64 = 48.0;

fn page_look() -> Look {
    Look::new()
        .relative()
        .h_96()
        .overflow_y_scroll()
        .px_6()
        .py_5()
}

fn entry_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .w_full()
        .cursor_pointer()
        .items_baseline()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .py_1p5()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("aria-current", |look| {
            look.bg(theme().foreground.opacity(0.06))
                .text_color(theme().foreground)
        })
        .when_data("nested", |look| look.pl_5())
}

#[derive(Clone)]
struct Section {
    title: &'static str,
    is_nested: bool,
    body: &'static str,
}

static SECTIONS: [Section; 6] = [
    Section {
        title: "Why we keep a compost",
        is_nested: false,
        body: "A garden throws away more than it eats. Leaves, stems, coffee from the kitchen and the last of the beans all go to the same corner, and by the next spring they are soil again. We tried buying bags for two seasons. The bags were heavy, the soil was poor, and the bill came every month.",
    },
    Section {
        title: "What goes in",
        is_nested: false,
        body: "Anything that grew, cut small. Mix one bucket of green with two buckets of brown: grass and peelings on one side, dry leaves and cardboard on the other. The pile should feel like a sponge that somebody has already squeezed.",
    },
    Section {
        title: "Green, for heat",
        is_nested: true,
        body: "Peelings, coffee, fresh weeds without seeds. They wake the pile up in a day or two. Too much of them and it smells, which means it needs leaves and air.",
    },
    Section {
        title: "Brown, for air",
        is_nested: true,
        body: "Dry leaves, straw, torn cardboard without tape. Keep a full bag next to the pile through the winter, because nothing brown falls from the trees in May.",
    },
    Section {
        title: "Turning the pile",
        is_nested: false,
        body: "Once a week in summer, once a month when it is cold. Move the outside to the middle with the long fork. If steam comes out, it is working. Two people do it in ten minutes, one person does it in thirty and complains.",
    },
    Section {
        title: "When it is ready",
        is_nested: false,
        body: "It is dark, it crumbles, and it smells like a forest after rain. Sieve it on a dry day and spread two fingers of it around the plants. What stays in the sieve starts the next pile.",
    },
];

fn words_in(section: &Section) -> usize {
    section.body.split_whitespace().count()
}

fn total_words() -> usize {
    SECTIONS.iter().map(words_in).sum()
}

fn minutes_of(words: usize) -> usize {
    words.div_ceil(WORDS_PER_MINUTE).max(1)
}

fn seconds_text_of(section: &Section) -> String {
    let seconds = words_in(section) * 60 / WORDS_PER_MINUTE;
    let rounded = seconds.div_ceil(5) * 5;
    format!("{rounded} s")
}

fn left_text_of(share: f64) -> String {
    let words = total_words() as f64 * (1.0 - share);
    let minutes = minutes_of(words.round() as usize);
    if share >= 1.0 {
        return "Read to the end".to_string();
    }
    let counted = count_of(minutes, "minute", None);
    format!("About {counted} left")
}

fn share_of(top: f64, height: f64, visible: f64) -> f64 {
    let most = height - visible;
    if most <= 0.0 {
        return 1.0;
    }
    let share = (top + 1.0) / most;
    share.clamp(0.0, 1.0)
}

fn heading_look_of(section: &Section) -> Look {
    match section.is_nested {
        true => Look::new()
            .text_sm()
            .line_height(rems(1.25))
            .font_weight(FontWeight::SEMIBOLD),
        false => Look::new()
            .text_base()
            .line_height(rems(1.5))
            .font_weight(FontWeight::SEMIBOLD),
    }
}

fn section_id_of(prefix: &str, index: usize) -> String {
    format!("{prefix}-section-{index}")
}

fn active_at(heights: &[f64], top: f64, share: f64) -> usize {
    let last = SECTIONS.len() - 1;
    if share >= 1.0 {
        return last;
    }
    let mut reached = 0.0;
    for (index, height) in heights.iter().enumerate() {
        reached += height;
        if reached > top + OFFSET {
            return index;
        }
    }
    last
}

fn open_section(prefix: &str, index: usize) {
    open_section_script(prefix, &section_id_of(prefix, index));
}

pub struct Editor08 {
    key: Key,
}

component!(Editor08);
ndekoui_gpui::default_new!(Editor08);

#[allow(dead_code)]
impl Editor08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Editor08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let page_id = use_id(window, cx);
        let heights = use_signal(window, cx, || vec![0.0_f64; SECTIONS.len()]);
        let top = use_signal(window, cx, || 0.0_f64);
        let share = use_signal(window, cx, || 0.0_f64);
        let active = active_at(&heights.read(), top(), share());
        let minutes = minutes_of(total_words());
        let follow = {
            let share = share.clone();
            move |event: ScrollEvent| {
                let next_top = event.scroll_top();
                let height = f64::from(event.scroll_height());
                let visible = f64::from(event.client_height());
                top.set(next_top);
                share.set(share_of(next_top, height, visible));
            }
        };
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .grid()
                    .w_full()
                    .max_w(rems(48.0))
                    .overflow_hidden()
                    .md(|look| look.grid_columns(&[Track::Fr(1.0), Track::Rem(14.0)])),
            ]))
            .role(Role::Region)
            .aria_label("Document with an outline")
            .child(
                div()
                    .look(Look::new().min_w_0())
                    .child(
                        div()
                            .look(Look::new().bg(theme().foreground.opacity(0.06)).h_0p5())
                            .child(div().look(cn([
                                Look::new().bg(theme().primary).h_full().origin(0.0, 0.5),
                                Look::new().scale_x(share() as f32),
                            ]))),
                    )
                    .child(
                        html::tag()
                            .look(page_look())
                            .id(page_id.clone())
                            .tabindex(0)
                            .role(Role::Region)
                            .aria_label("Compost handbook")
                            .on_scroll(follow)
                            .children(SECTIONS.iter().enumerate().map(|(index, section)| {
                                html::tag()
                                    .key(index)
                                    .look(Look::new().flex().flex_col().gap_2().pb_7())
                                    .id(section_id_of(&page_id, index))
                                    .on_resize({
                                        let heights = heights.clone();
                                        move |event| {
                                            let Ok(size) = event.get_border_box_size();
                                            heights.write()[index] = size.height;
                                        }
                                    })
                                    .child(
                                        div().look(heading_look_of(section)).child(section.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_sm()
                                                    .line_height(rems(1.5)),
                                            )
                                            .child(section.body),
                                    )
                            })),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .order(-9999)
                            .flex()
                            .flex_col()
                            .gap_3()
                            .p_3()
                            .md(|look| look.order(9999)),
                    )
                    .role(Role::Complementary)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .px_2()
                                    .pt_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(ClockIcon::new().look(Look::new().size_3p5()))
                            .child(count_of(minutes, "minute", None))
                            .child(", ")
                            .child(count_of(total_words(), "word", None)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::Navigation)
                            .aria_label("Outline")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .px_2()
                                            .pb_1()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(ListTreeIcon::new().look(Look::new().size_3p5()))
                                    .child("Outline"),
                            )
                            .children(SECTIONS.iter().enumerate().map(|(index, section)| {
                                html::button()
                                    .key(index)
                                    .look(entry_look())
                                    .data("nested", section.is_nested)
                                    .when(index == active, |parent| parent.aria_current("true"))
                                    .on_click({
                                        let page_id = page_id.clone();
                                        move |_| open_section(&page_id, index)
                                    })
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().flex_1().truncate())
                                            .child(section.title),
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
                                            .child(seconds_text_of(section)),
                                    )
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_auto()
                                    .px_2()
                                    .pb_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(left_text_of(share())),
                    ),
            )
    }
}

const SECTION_GAP_PX: f64 = 20.0;

fn open_section_script(_: &str, section_id: &str) {
    page::start_on(section_id, SECTION_GAP_PX, false);
}
