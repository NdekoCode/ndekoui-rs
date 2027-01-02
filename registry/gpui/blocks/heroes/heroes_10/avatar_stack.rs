use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;

use super::data::{HERO, VISIBLE_COUNT};
use super::stack::Stack;

fn avatar_look() -> Look {
    Look::new()
        .outline(px(2.0), theme().background)
        .absolute()
        .top_0()
        .left_0()
        .size_9()
        .using(|look, vars| look.translate_x(px(24.0) * vars.number("slot")))
        .transition(Moves::MOVE | Moves::OPACITY, 500, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn arriving_look() -> Look {
    Look::new().starting(|look| {
        look.opacity(0.0)
            .using(|look, vars| look.translate_x(px(24.0) * (vars.number("slot") - 1.0)))
    })
}

fn slot_style_of(slot: usize) -> Look {
    Look::new().var("slot", slot)
}

fn arrival_look_of(is_newest: bool, has_joined: bool) -> Look {
    let is_arriving = is_newest && has_joined;
    if is_arriving {
        return arriving_look();
    }
    Look::new()
}

fn tuck_look_of(is_tucked: bool) -> Look {
    if is_tucked {
        return Look::new().opacity(0.0);
    }
    Look::new().opacity(1.0)
}

fn avatar_look_of(slot: usize, has_joined: bool) -> Look {
    let tuck = tuck_look_of(slot >= VISIBLE_COUNT);
    let arrival = arrival_look_of(slot == 0, has_joined);
    cn([avatar_look(), tuck, arrival])
}

pub struct AvatarStack {
    key: Key,
    stack: Stack,
    has_joined: bool,
}

component!(AvatarStack);

#[allow(dead_code)]
impl AvatarStack {
    #[track_caller]
    pub fn new(stack: Stack) -> Self {
        Self {
            key: Key::here(),
            stack,
            has_joined: false,
        }
    }

    pub fn has_joined(mut self, has_joined: bool) -> Self {
        self.has_joined = has_joined;
        self
    }
}

impl RenderOnce for AvatarStack {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            stack, has_joined, ..
        } = self;

        let count = f64::from(stack.count);
        div()
            .look(Look::new().flex().items_center().gap_3())
            .child(
                div()
                    .look(Look::new().flex().items_center())
                    .child(
                        div()
                            .look(Look::new().relative().h_9().w_24().flex_shrink_0())
                            .data("aria-hidden", true)
                            .children(stack.members.iter().enumerate().map(|(slot, member)| {
                                Avatar::new()
                                    .key(member.id.to_string())
                                    .look(cn([
                                        slot_style_of(slot),
                                        avatar_look_of(slot, has_joined),
                                    ]))
                                    .seed(member.name.clone())
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .outline(px(2.0), theme().background)
                                    .relative()
                                    .z(10)
                                    .flex()
                                    .h_9()
                                    .items_center()
                                    .rounded_full()
                                    .px_3()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(MotionNumber::new().look(Look::new().tabular()).value(count)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().items_start().text_left())
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)))
                            .child(HERO.count_caption),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(HERO.count_note),
                    ),
            )
    }
}
