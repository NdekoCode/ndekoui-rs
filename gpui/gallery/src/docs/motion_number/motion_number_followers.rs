use ndekoui_gpui::number_format::{Notation, NumberFormatOptions};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const FOLLOWERS_BEFORE: u32 = 999;

fn compact_format() -> NumberFormatOptions {
    NumberFormatOptions {
        notation: Notation::Compact,
        maximum_fraction_digits: Some(1),
        ..NumberFormatOptions::default()
    }
}

fn followers_of(is_following: bool) -> u32 {
    if is_following {
        return FOLLOWERS_BEFORE + 1;
    }
    FOLLOWERS_BEFORE
}

fn follower_word_of(count: u32) -> &'static str {
    if count == 1 {
        return "follower";
    }
    "followers"
}

fn button_variant_of(is_following: bool) -> ButtonVariant {
    if is_following {
        return ButtonVariant::Outline;
    }
    ButtonVariant::Default
}

fn button_label_of(is_following: bool) -> &'static str {
    if is_following {
        return "Following";
    }
    "Follow"
}

pub struct MotionNumberFollowers {
    key: Key,
}

component!(MotionNumberFollowers);
ndekoui_gpui::default_new!(MotionNumberFollowers);

#[allow(dead_code)]
impl MotionNumberFollowers {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MotionNumberFollowers {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_following = use_signal(window, cx, || false);
        let followers = followers_of(is_following());
        let follower_word = follower_word_of(followers);
        let toggle_follow = move |_| is_following.toggle();

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w_full()
                    .max_w_96()
                    .items_center()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                Avatar::new()
                    .look(Look::new().size_10())
                    .seed("Mira Okafor"),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .truncate()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Mira Okafor"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_baseline()
                                    .gap_1()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                MotionNumber::new()
                                    .value(f64::from(followers))
                                    .format(compact_format()),
                            )
                            .child(div().child(follower_word)),
                    ),
            )
            .child(
                Button::new()
                    .variant(button_variant_of(is_following()))
                    .size(ButtonSize::Sm)
                    .on_click(toggle_follow)
                    .child(button_label_of(is_following())),
            )
    }
}
