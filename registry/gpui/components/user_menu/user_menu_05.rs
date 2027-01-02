use ndekoui_gpui::icons::{BellIcon, CircleUserRoundIcon, KeyboardIcon, LogOutIcon};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::user_menu::parts::face::notice;

fn bar_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .h_12()
        .w_full()
        .min_w_0()
        .max_w_96()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_xl)
        .pr_2p5()
        .pl_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn avatar_button_look() -> Look {
    Look::new()
        .ml_1()
        .flex()
        .rounded_full()
        .transition(Moves::SHADOW | Moves::MOVE, 150, Curve::OutStrong)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
        .when_data("popup-open", |look| {
            look.ring(px(3.0), theme().foreground.opacity(0.1))
        })
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
}

fn head_look() -> Look {
    Look::new().flex().items_center().gap_2p5().px_2().py_2()
}

pub struct UserMenu05 {
    key: Key,
}

component!(UserMenu05);
ndekoui_gpui::default_new!(UserMenu05);

#[allow(dead_code)]
impl UserMenu05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for UserMenu05 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(bar_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Orders"),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .aria_label("Notifications")
                    .on_click(notice("Your notifications would open here"))
                    .child(BellIcon::new()),
            )
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(avatar_button_look())
                            .aria_label("Account of Rosa Lind")
                            .child(Avatar::new().look(Look::new().size_7()).seed("Rosa Lind")),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().w(rems(15.0)))
                            .align(Align::End)
                            .child(
                                div()
                                    .look(head_look())
                                    .child(
                                        Avatar::new().look(Look::new().size_9()).seed("Rosa Lind"),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child("Rosa Lind"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .truncate()
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child("rosa@halden.example"),
                                            ),
                                    ),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .on_click(notice("Your account would open here"))
                                    .child(CircleUserRoundIcon::new())
                                    .child("Manage account"),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .on_click(notice("The keyboard guide would open here"))
                                    .child(KeyboardIcon::new())
                                    .child("Keyboard shortcuts"),
                            )
                            .child(DropdownMenuSeparator::new())
                            .child(
                                DropdownMenuItem::new()
                                    .on_click(notice("You would be signed out here"))
                                    .child(LogOutIcon::new())
                                    .child("Sign out"),
                            ),
                    ),
            )
    }
}
