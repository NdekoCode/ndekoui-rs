use gpui::Role;
use ndekoui_gpui::icons::{CheckIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};

fn follow_key_of(is_following: bool) -> &'static str {
    if is_following {
        return "following";
    }
    "follow"
}

fn follow_label_of(is_following: bool) -> &'static str {
    if is_following {
        return "Following";
    }
    "Follow thread"
}

fn fold_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Hide the sources";
    }
    "Show the sources"
}

pub struct ChatMotionDemo {
    key: Key,
}

component!(ChatMotionDemo);
ndekoui_gpui::default_new!(ChatMotionDemo);

#[allow(dead_code)]
impl ChatMotionDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ChatMotionDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let fold_id = use_id(window, cx);
        let is_following = use_signal(window, cx, || false);
        let is_fold_open = use_signal(window, cx, || false);
        let following = is_following();
        let fold_open = is_fold_open();
        let follow_key = follow_key_of(following);
        let follow_label = follow_label_of(following);
        let fold_label = fold_label_of(fold_open);
        let is_plus_shown = !following;
        let toggle_follow = move |_| {
            let current = is_following();
            is_following.set(!current);
        };
        let toggle_fold = move |_| {
            let current = is_fold_open();
            is_fold_open.set(!current);
        };

        div()
            .look(
                Look::new()
                    .flex()
                    .w_full()
                    .max_w_80()
                    .flex_col()
                    .items_center()
                    .gap_5(),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .aria_pressed(following)
                    .on_click(toggle_follow)
                    .child(Swap::new().swap_key(follow_key).content(move || {
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .when(following, |parent| parent.child(CheckIcon::new()))
                            .when(is_plus_shown, |parent| parent.child(PlusIcon::new()))
                            .child(follow_label)
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().w_full().flex_col().items_center())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .aria_expanded(fold_open)
                            .on_click(toggle_fold)
                            .child(fold_label),
                    )
                    .child(
                        Fold::new()
                            .look(Look::new().w_full())
                            .open(fold_open)
                            .id(fold_id.clone())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .pt_2()
                                            .text_size(px(13.0)),
                                    )
                                    .role(Role::List)
                                    .child(div().child("The API reference, pagination section"))
                                    .child(div().child("The 2.4 entry of the changelog")),
                            ),
                    ),
            )
    }
}
