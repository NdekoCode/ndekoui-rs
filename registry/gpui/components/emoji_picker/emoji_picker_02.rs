use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;

use super::parts::emojis::name_of;
use super::parts::picker::{EmojiPicker, use_picker_memory};

#[derive(Clone)]
struct Quick {
    glyph: &'static str,
    word: &'static str,
    count: usize,
}

const QUICK: [Quick; 5] = [
    Quick {
        glyph: "👍",
        word: "Like",
        count: 8,
    },
    Quick {
        glyph: "👏",
        word: "Bravo",
        count: 5,
    },
    Quick {
        glyph: "💡",
        word: "Clever",
        count: 3,
    },
    Quick {
        glyph: "😂",
        word: "Funny",
        count: 1,
    },
    Quick {
        glyph: "😢",
        word: "Sad",
        count: 0,
    },
];

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .gap_3()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn bar_look() -> Look {
    Look::new()
        .surface_raised()
        .w_fit()
        .max_w_full()
        .rounded(px(22.0))
}

fn choice_look() -> Look {
    Look::new()
        .group("choice")
        .relative()
        .flex()
        .size_9()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_size(px(22.0))
        .line_height(relative(1.0))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-pressed", |look| {
            look.bg(theme().primary.opacity(0.12))
        })
}

fn glyph_look() -> Look {
    Look::new()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .group_hover("choice", |look| look.translate_y(rems(-0.25)).scale(1.25))
        .group_focus_visible("choice", |look| look.translate_y(rems(-0.25)).scale(1.25))
        .group_active("choice", |look| look.scale(1.0))
        .motion_reduce(|look| look.no_transition())
}

fn word_look() -> Look {
    Look::new()
        .bg(theme().foreground)
        .text_color(theme().background)
        .pointer_events_none()
        .absolute()
        .top_neg_7()
        .whitespace_nowrap()
        .rounded(theme().radius_md)
        .px_1p5()
        .py_0p5()
        .text_size(px(11.0))
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_hover("choice", |look| look.opacity(1.0))
        .group_focus_visible("choice", |look| look.opacity(1.0))
}

fn more_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .size_9()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::COLORS | Moves::MOVE, 200, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-expanded", |look| look.rotate(45.0))
        .motion_reduce(|look| look.transition_moves(Moves::COLORS))
        .svg_look(|look| look.size_4())
}

fn total_of(chosen: Option<&str>) -> usize {
    let others: usize = QUICK.iter().map(|quick| quick.count).sum();
    others + usize::from(chosen.is_some())
}

fn summary_of(chosen: Option<&str>) -> String {
    let total = count_of(total_of(chosen), "reaction", None);
    let Some(glyph) = chosen else {
        return total;
    };
    format!("{total}, yours is {}", name_of(glyph))
}

fn shown_glyphs(chosen: Option<&str>) -> Vec<String> {
    let mut quick: Vec<&Quick> = QUICK.iter().filter(|quick| quick.count > 0).collect();
    quick.sort_by_key(|quick| std::cmp::Reverse(quick.count));
    let mut glyphs: Vec<String> = quick.iter().map(|quick| quick.glyph.to_string()).collect();
    glyphs.truncate(3);
    let Some(chosen) = chosen else {
        return glyphs;
    };
    glyphs.retain(|glyph| glyph != chosen);
    glyphs.truncate(2);
    glyphs.insert(0, chosen.to_string());
    glyphs
}

fn next_choice_of(chosen: Option<&str>, glyph: &str) -> Option<String> {
    let is_same = chosen == Some(glyph);
    (!is_same).then(|| glyph.to_string())
}

pub struct EmojiPicker02 {
    key: Key,
}

component!(EmojiPicker02);
ndekoui_gpui::default_new!(EmojiPicker02);

#[allow(dead_code)]
impl EmojiPicker02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EmojiPicker02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let memory = use_picker_memory(window, cx);
        let chosen = use_signal(window, cx, || None::<String>);
        let is_open = use_signal(window, cx, || false);
        let current = chosen();
        let current = current.as_deref();
        let choose = {
            let is_open = is_open.clone();
            move |glyph: &str| {
                let next = next_choice_of(chosen.peek().as_deref(), glyph);
                chosen.set(next);
                is_open.set(false);
            }
        };
        div()
            .look(Look::new().flex().w_full().max_w(rems(28.0)).flex_col().gap_2())
            .role(Role::Region)
            .aria_label("Post with reactions")
            .child(
                div()
                    .look(card_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("The night shift now ends at five"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(
                                "Proofing moved to the cold room, so the first loaves go in an hour later. Thank you to everyone who tried it last week.",
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_center()
                                            .gap_0p5()
                                            .text_base()
                                            .line_height(relative(1.0)),
                                    )
                                    .data("aria-hidden", true)
                                    .children(
                                        shown_glyphs(current)
                                            .into_iter()
                                            .map(|glyph| {
                                                div()
                                                    .id(glyph.clone())
                                                    .look(
                                                        Look::new()
                                                            .transition(
                                                                Moves::OPACITY | Moves::MOVE,
                                                                200,
                                                                Curve::Default,
                                                            )
                                                            .starting(|look| look.scale(0.6).opacity(0.0)),
                                                    )
                                                    .child(glyph)
                                            }),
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
                                    .role(Role::Status)
                                    .child(summary_of(current)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(bar_look())
                    .child(
                        div()
                            .look(
                                Look::new().flex().w_fit().items_center().gap_0p5().p_1(),
                            )
                            .role(Role::Group)
                            .aria_label("React")
                            .children(
                                QUICK
                                    .iter()
                                    .map(|quick| {
                                        html::button()
                                            .key(quick.glyph)
                                            .look(choice_look())
                                            .aria_label(quick.word)
                                            .aria_pressed(current == Some(quick.glyph))
                                            .on_click({
                                                let choose = choose.clone();
                                                let quick = quick.clone();
                                                move |_| choose(quick.glyph)
                                            })
                                            .child(div().look(glyph_look()).child(quick.glyph))
                                            .child(
                                                div()
                                                    .look(word_look())
                                                    .data("aria-hidden", true)
                                                    .child(quick.word),
                                            )
                                    }),
                            )
                            .child(
                                html::button()
                                    .look(more_look())
                                    .aria_label("Every emoji")
                                    .aria_expanded(is_open())
                                    .on_click({
                                        let is_open = is_open.clone();
                                        move |_| is_open.toggle()
                                    })
                                    .child(PlusIcon::new()),
                            ),
                    )
                    .child(
                        AnimatedSize::new()
                            .when(
                                is_open(),
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .hairline_t()
                                                        .border_color(theme().border)
                                                        .transition(Moves::OPACITY, 200, Curve::Default)
                                                        .starting(|look| look.opacity(0.0)),
                                                )
                                                .child(
                                                    EmojiPicker::new(memory)
                                                        .on_pick(move |glyph: String| choose(&glyph)),
                                                ),
                                        )
                                },
                            ),
                    ),
            )
    }
}
