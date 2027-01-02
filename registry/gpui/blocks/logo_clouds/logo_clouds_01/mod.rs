pub mod data;
pub mod mark_shape;

use gpui::Role;
use ndekoui_gpui::prelude::*;

use self::data::{MARKS, SECTION};
use self::mark_shape::MarkShape;

fn is_repeated_mark(index: i32) -> bool {
    index >= MARKS.len() as i32
}

fn hidden_from_readers_of(is_repeated: bool) -> Option<bool> {
    if is_repeated {
        return Some(true);
    }
    None
}

fn look_when(is_set: bool, look: Look) -> Look {
    if is_set {
        return look;
    }
    Look::new()
}

pub struct LogoClouds01 {
    key: Key,
}

component!(LogoClouds01);
ndekoui_gpui::default_new!(LogoClouds01);

#[allow(dead_code)]
impl LogoClouds01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LogoClouds01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .px_4()
                    .py_12()
                    .sm(|look| look.px_6().py_16())
                    .lg(|look| look.px_8()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_8(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_center()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM)
                                    .balance(),
                            )
                            .child(SECTION.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .group("group")
                                    .relative()
                                    .overflow_hidden()
                                    .mask_fade(Edge::Left, relative(0.0), relative(0.15))
                                    .mask_fade(Edge::Right, relative(0.0), relative(0.15))
                                    .motion_reduce(|look| look.no_mask()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .w_fit()
                                            .var("marquee-duration", 44000.0)
                                            .group_hover("group", |look| look.animation_paused())
                                            .motion_safe(|look| look.animate(Animation::Marquee))
                                            .motion_reduce(|look| {
                                                look.w_full().flex_wrap().justify_center().gap_y_6()
                                            }),
                                    )
                                    .role(Role::List)
                                    .children((0..).zip(MARKS.iter().chain(MARKS.iter())).map(
                                        |(index, mark)| {
                                            let is_repeated = is_repeated_mark(index);
                                            div()
                                                .id(format!("{}-{index}", mark.name))
                                                .look(cn([
                                                    Look::new()
                                                        .text_color(
                                                            theme().foreground.opacity(0.55),
                                                        )
                                                        .flex()
                                                        .flex_shrink_0()
                                                        .items_center()
                                                        .gap_2p5()
                                                        .px_6()
                                                        .sm(|look| look.px_9()),
                                                    look_when(
                                                        is_repeated,
                                                        Look::new()
                                                            .motion_reduce(|look| look.hidden()),
                                                    ),
                                                ]))
                                                .data(
                                                    "aria-hidden",
                                                    hidden_from_readers_of(is_repeated)
                                                        .map(|flag| flag.to_string())
                                                        .is_some(),
                                                )
                                                .child(MarkShape::new(mark.shape))
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_base()
                                                                .line_height(rems(1.5))
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .whitespace_nowrap(),
                                                        )
                                                        .child(mark.name),
                                                )
                                                .into_any_element()
                                        },
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_center()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .balance(),
                            )
                            .child(SECTION.note),
                    ),
            )
    }
}
