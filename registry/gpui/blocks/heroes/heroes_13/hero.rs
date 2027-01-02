use gpui::Role;
use ndekoui_gpui::frames::BoxProbe;
use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::motion::{InViewOptions, use_in_view_within};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::settle::{Settle, SettleItem};

use super::data::{ABILITIES_ANCHOR, CHAT_ANCHOR, HERO};

const FIRST_SIGHT: InViewOptions = InViewOptions {
    margin: None,
    amount: 0.0,
    once: true,
};

pub(super) fn section_look() -> Look {
    Look::new()
        .relative()
        .px_4()
        .py_16()
        .sm(|look| look.px_6().py_24())
        .lg(|look| look.px_8())
}

/// The name a section answers to when a button leads to it.
pub(super) fn section_name(anchor: &str) -> String {
    format!("section={anchor}")
}

fn go_to(anchor: &str, should_glide: bool) {
    let section = format!("[data-{}]", section_name(anchor));
    page::start_on(&section, 0.0, should_glide);
}

pub struct Hero {
    key: Key,
    place: BoxProbe,
}

component!(Hero);

impl Hero {
    #[track_caller]
    pub fn new(place: BoxProbe) -> Self {
        Self {
            key: Key::here(),
            place,
        }
    }
}

impl RenderOnce for Hero {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = use_in_view_within(window, cx, FIRST_SIGHT);
        let should_glide = !prefers_reduced_motion(cx);
        let least_height = vh(100.0) - px(88.0);
        let section = section_look().flex().min_h(least_height).items_center();
        let title = Look::new()
            .text_size(rems(2.25))
            .line_height(rems(2.5))
            .font_weight(FontWeight::SEMIBOLD)
            .balance()
            .sm(|look| look.text_size(rems(3.0)).line_height(relative(1.0)))
            .lg(|look| look.text_size(rems(3.75)));
        let description = Look::new()
            .text_color(theme().muted_foreground)
            .mx_auto()
            .max_w(rems(36.0))
            .text_base()
            .line_height(rems(1.5));
        let badge = Look::new()
            .text_color(theme().muted_foreground)
            .h_6()
            .px_2();
        let column = Look::new()
            .flex()
            .flex_col()
            .items_center()
            .gap_6()
            .text_center();
        let actions = Look::new()
            .flex()
            .flex_wrap()
            .justify_center()
            .gap_2()
            .pt_1();
        let settle = Settle::new()
            .is_shown(view.is_in_view())
            .look(column)
            .child(
                SettleItem::new().child(
                    Badge::new()
                        .variant(BadgeVariant::Secondary)
                        .look(badge)
                        .child(HERO.eyebrow),
                ),
            )
            .child(SettleItem::new().child(div().look(title).role(Role::Heading).child(HERO.title)))
            .child(SettleItem::new().child(div().look(description).child(HERO.description)))
            .child(
                SettleItem::new()
                    .look(actions)
                    .child(
                        Button::new()
                            .size(ButtonSize::Lg)
                            .href(HERO.primary_href)
                            .on_click(move |_| go_to(CHAT_ANCHOR, should_glide))
                            .child(HERO.primary_action)
                            .child(ArrowRightIcon::new()),
                    )
                    .child(
                        Button::new()
                            .size(ButtonSize::Lg)
                            .variant(ButtonVariant::Outline)
                            .href(HERO.secondary_href)
                            .on_click(move |_| go_to(ABILITIES_ANCHOR, should_glide))
                            .child(HERO.secondary_action),
                    ),
            );
        div().look(section).child(self.place.probe()).child(
            div()
                .look(Look::new().relative().mx_auto().w_full().max_w(rems(48.0)))
                .child(settle)
                .child(view.probe()),
        )
    }
}
