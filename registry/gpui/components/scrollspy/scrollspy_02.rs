use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::ArrowUpIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::ui::page_moves::{named_place, scroll_to_start, use_named_scroll};

use super::parts::reading::{Reading, follow, section_id_of, section_mark};

const CHAPTERS: [(&str, &str); 5] = [
    (
        "The road to the mill",
        "The van leaves at four, when the only lights on the coast road are the ones over the harbor. Ines drives with the window down. She says the smell of the sea wakes the dough as well as the baker, and nobody has found a way to prove her wrong.",
    ),
    (
        "A door without a sign",
        "The mill has no name outside. You find it by the noise, a slow knock like a boat against a pier. Inside, the flour hangs in the light and settles on every shoulder. The miller talks about rain the way other people talk about money.",
    ),
    (
        "Forty sacks",
        "Forty sacks fit in the van if the last row stands up. Milo counts them twice, once going in and once in his head on the way back. Last winter the count was wrong by one, and the shop sold out by nine in the morning for a week.",
    ),
    (
        "The first oven",
        "By six the first oven is at its heat. The loaves go in on long wooden boards, and for a few minutes nobody speaks. Then the crust begins to crackle, a sound like light steps on dry leaves, and the radio comes back on.",
    ),
    (
        "Opening",
        "At seven someone is already waiting under the awning. It is usually the same person, with the same dog, asking the same question about the end piece of the rye. The answer has been yes for eleven years.",
    ),
];

const WORDS_PER_MINUTE: usize = 200;

const LONG_MINUTES: usize = 6;

fn frame_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .relative()
        .flex()
        .h(rems(28.0))
        .w_full()
        .min_w_0()
        .max_w(rems(36.0))
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn bar_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h_0p5()
        .origin(0.0, 0.5)
}

fn return_look() -> Look {
    Look::new()
        .surface_raised()
        .absolute()
        .right_4()
        .bottom_4()
        .flex()
        .h_9()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded_full()
        .pr_3p5()
        .pl_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .starting(|look| look.translate_y(rems(0.75)).opacity(0.0))
}

const RING_LENGTH: f64 = 62.83;

fn bar_style_of(share: f64) -> Look {
    Look::new().scale_x(share as f32)
}

fn ring_style_of(share: f64) -> Look {
    let hidden = RING_LENGTH * (1.0 - share);
    Look::new()
        .stroke_dash(&[RING_LENGTH as f32])
        .stroke_offset(hidden as f32)
}

fn left_text_of(share: f64) -> String {
    let left = LONG_MINUTES as f64 * (1.0 - share);
    let minutes = left.ceil() as usize;
    if minutes == 0 {
        return "Finished".to_string();
    }
    format!("{minutes} min left")
}

fn percent_text_of(share: f64) -> String {
    let percent = (share * 100.0).round();
    format!("{percent}%")
}

fn chapter_words(index: usize) -> usize {
    CHAPTERS[index].1.split_whitespace().count()
}

fn chapter_time_of(index: usize) -> String {
    let words = chapter_words(index);
    let seconds = words * 60 / WORDS_PER_MINUTE;
    format!("{seconds} seconds")
}

pub struct Scrollspy02 {
    key: Key,
}

component!(Scrollspy02);
ndekoui_gpui::default_new!(Scrollspy02);

#[allow(dead_code)]
impl Scrollspy02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Scrollspy02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reading = use_signal(window, cx, Reading::default);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let pages = use_named_scroll(window, cx, &base.peek());
        let back_to_top = {
            let base = base.clone();
            move |_: ClickEvent| {
                let base = base.peek();
                scroll_to_start(&base, &section_id_of(&base, 0), 200.0);
            }
        };
        div()
            .look(frame_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .relative()
                            .flex()
                            .h_12()
                            .flex_shrink_0()
                            .items_center()
                            .gap_3()
                            .px_5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(CHAPTERS[reading.read().index].0),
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
                            .child(left_text_of(reading.read().share)),
                    )
                    .child(
                        div()
                            .look(Look::new().absolute().left_0().right_0().bottom_0().h_0p5())
                            .role(Role::ProgressIndicator)
                            .aria_label("Read so far")
                            .aria_min_numeric_value(0f64)
                            .aria_max_numeric_value(100f64)
                            .aria_numeric_value((reading.read().share * 100.0).round())
                            .child(
                                div().look(cn([bar_look(), bar_style_of(reading.read().share)])),
                            ),
                    ),
            )
            .child(
                html::tag()
                    .scroller(pages)
                    .look(
                        Look::new()
                            .min_h_0()
                            .flex_1()
                            .overflow_y_scroll()
                            .px_6()
                            .py_8()
                            .focus_visible(|look| {
                                look.inset_ring(px(2.0), theme().ring.opacity(0.4))
                            })
                            .sm(|look| look.px_10()),
                    )
                    .id(base.peek().clone())
                    .tabindex(0)
                    .role(Role::Region)
                    .aria_label("Story")
                    .on_scroll({
                        let reading = reading.clone();
                        move |_| follow(&base.peek(), reading)
                    })
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_8().pb_12())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance(),
                                    )
                                    .child("Bread before the town wakes"),
                            )
                            .children((0..CHAPTERS.len()).map(|index| {
                                div()
                                    .id(index)
                                    .look(Look::new().flex().flex_col().gap_2())
                                    .child(named_place(section_id_of(&base.peek(), index)))
                                    .child(section_mark(&base.peek(), index))
                                    .child(
                                        html::tag()
                                            .look(
                                                Look::new()
                                                    .text_base()
                                                    .line_height(rems(1.5))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child(CHAPTERS[index].0),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(chapter_time_of(index)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(15.0))
                                                    .line_height(rems(1.75)),
                                            )
                                            .child(CHAPTERS[index].1),
                                    )
                            })),
                    ),
            )
            .when(reading.read().share > 0.12, |parent| {
                parent.child(
                    html::button()
                        .look(return_look())
                        .aria_label("Back to the top")
                        .on_click(back_to_top)
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .relative()
                                        .flex()
                                        .size_6()
                                        .items_center()
                                        .justify_center(),
                                )
                                .child(
                                    paint::vector(24.0, 24.0)
                                        .look(
                                            Look::new()
                                                .absolute()
                                                .inset_0()
                                                .size_full()
                                                .rotate(-90.0),
                                        )
                                        .data("aria-hidden", true)
                                        .shape(
                                            paint::circle(12.0, 12.0, 10.0)
                                                .look(cn([
                                                    Look::new().stroke_width(px(2.0)),
                                                    Look::new()
                                                        .stroke(theme().foreground.opacity(0.1)),
                                                ]))
                                                .attribute("fill", "none"),
                                        )
                                        .shape(
                                            paint::circle(12.0, 12.0, 10.0)
                                                .look(cn([
                                                    Look::new().stroke_width(px(2.0)),
                                                    Look::new().stroke(theme().primary),
                                                    ring_style_of(reading.read().share),
                                                ]))
                                                .attribute("fill", "none")
                                                .attribute("stroke-linecap", "round"),
                                        ),
                                )
                                .child(ArrowUpIcon::new().look(Look::new().size_3())),
                        )
                        .child(percent_text_of(reading.read().share)),
                )
            })
    }
}
