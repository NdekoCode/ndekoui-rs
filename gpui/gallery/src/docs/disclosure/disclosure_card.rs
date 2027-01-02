use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::CompassIcon;
use ndekoui_gpui::motion::{SpringOptions, Target, Transition};
use ndekoui_gpui::prelude::*;

use crate::components::core::disclosure::{
    Disclosure, DisclosureContent, DisclosureTrigger, DisclosureVariants,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const CONTENT_VARIANTS: DisclosureVariants = DisclosureVariants {
    expanded: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    collapsed: Target {
        opacity: Some(0.0),
        y: Some(0.0),
        ..Target::NONE
    },
};

const TRANSITION: Transition = Transition::Spring(SpringOptions::physical(26.7, 4.1, 0.2));

fn tile_closed_look() -> Look {
    Look::new().blur(px(0.0))
}

fn tile_open_look() -> Look {
    Look::new().blur(px(3.0)).scale(1.1)
}

fn tile_open_still_look() -> Look {
    Look::new().blur(px(3.0))
}

fn tile_look_of(is_open: bool, should_reduce_motion: bool) -> Look {
    if !is_open {
        return tile_closed_look();
    }
    if should_reduce_motion {
        return tile_open_still_look();
    }
    tile_open_look()
}

pub struct DisclosureCard {
    key: Key,
}

component!(DisclosureCard);
ndekoui_gpui::default_new!(DisclosureCard);

#[allow(dead_code)]
impl DisclosureCard {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DisclosureCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let toggle = move || is_open.toggle();
        let look = tile_look_of(is_open(), should_reduce_motion());

        div()
            .look(
                Look::new()
                    .relative()
                    .h(px(350.0))
                    .w(px(290.0))
                    .overflow_hidden()
                    .rounded(theme().radius_xl),
            )
            .child(
                html::tag()
                    .on_click(move |_| toggle())
                    .child(
                        div()
                            .look(
                                cn([
                                    Look::new()
                                        .bg(theme().success.opacity(0.1))
                                        .pointer_events_none()
                                        .flex()
                                        .h(px(350.0))
                                        .w_full()
                                        .items_start()
                                        .gap_3()
                                        .p_5()
                                        .select_none(),
                                    look.transition(Moves::ALL, 500, Curve::OutQuint),
                                ]),
                            )
                            .role(Role::Image)
                            .aria_label("Ridge trail at sunrise")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .gem_plate(theme().success)
                                            .size_9()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .justify_center()
                                            .rounded(theme().radius_lg),
                                    )
                                    .child(CompassIcon::new().look(Look::new().size_4())),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Vell ridge"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("2,000 m, day two"),
                                    ),
                            ),
                    ),
            )
            .child(
                Disclosure::new()
                    .look(
                        Look::new()
                            .surface_raised()
                            .absolute()
                            .right_0()
                            .bottom_0()
                            .left_0()
                            .rounded(theme().radius_xl)
                            .px_4()
                            .pt_2(),
                    )
                    .on_open_change(move |next| is_open.set(next))
                    .open(is_open())
                    .variants(CONTENT_VARIANTS)
                    .transition(TRANSITION)
                    .child(
                        DisclosureTrigger::new()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .w_full()
                                    .pb_2()
                                    .text_left()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .on_click(move |_| toggle())
                            .child("Fernhill Outdoor Club"),
                    )
                    .child(
                        DisclosureContent::new()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .flex_col()
                                            .pb_4()
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().foreground))
                                            .child("Spring trail series"),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().line_clamp(3))
                                            .child(
                                                "Twelve runners, three days on the Vell ridge at 2,000 metres. The series follows the club through fog, scree and one very long descent, with pacing notes from the coaches after each stage.",
                                            ),
                                    )
                                    .child(
                                        Button::new()
                                            .look(Look::new().mt_3().w_full())
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::Sm)
                                            .child("Read the trail guide"),
                                    ),
                            ),
                    ),
            )
    }
}
