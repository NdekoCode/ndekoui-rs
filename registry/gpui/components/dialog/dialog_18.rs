use gpui::Role;
use ndekoui_gpui::icons::{CheckIcon, RefreshCcwIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
    DialogTrigger,
};
use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

#[derive(Clone)]
struct Plan {
    value: &'static str,
    label: &'static str,
    price: &'static str,
}

const PLANS: [Plan; 3] = [
    Plan {
        value: "essential",
        label: "Essential",
        price: "$4 per member, monthly",
    },
    Plan {
        value: "standard",
        label: "Standard",
        price: "$19 per member, monthly",
    },
    Plan {
        value: "enterprise",
        label: "Enterprise",
        price: "$32 per member, monthly",
    },
];

const FEATURES: [&str; 6] = [
    "Unlimited projects",
    "Exports without a watermark",
    "Unlimited members and free viewers",
    "Unlimited file uploads",
    "Refund within 7 days",
    "Advanced permissions",
];

fn icon_tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_10()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
}

fn plan_card_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .w_full()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .bg(theme().card)
        .px_3p5()
        .py_3()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().border)
        .transition(Moves::SHADOW, 150, Curve::Default)
        .has_data("checked", |look| {
            look.shadow_css(&[
                BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0)),
                BoxShadow::new(px(0.0), px(6.0), theme().primary.opacity(0.35))
                    .blur_radius(px(16.0))
                    .spread_radius(px(-8.0)),
            ])
            .ring_color(theme().primary.opacity(0.45))
        })
}

pub struct Dialog18 {
    key: Key,
}

component!(Dialog18);
ndekoui_gpui::default_new!(Dialog18);

#[allow(dead_code)]
impl Dialog18 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dialog18 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let look_2 = button_variants(ButtonVariant::Outline, ButtonSize::Lg);
        let look_3 = button_variants(ButtonVariant::Default, ButtonSize::Lg);
        Dialog::new()
            .child(DialogTrigger::new().look(look).child("Change plan"))
            .child(
                DialogContent::new()
                    .look(Look::new().max_w(rems(28.0)))
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                div()
                                    .look(icon_tile_look())
                                    .data("aria-hidden", true)
                                    .child(RefreshCcwIcon::new().look(Look::new().size_5())),
                            )
                            .child(
                                DialogHeader::new()
                                    .child(DialogTitle::new().child("Change your plan"))
                                    .child(
                                        DialogDescription::new()
                                            .child("The new price applies from your next invoice."),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_5())
                            .child(
                                RadioGroup::new()
                                    .look(Look::new().gap_2())
                                    .default_value("standard")
                                    .aria_label("Plan")
                                    .children(PLANS.iter().map(|plan| {
                                        let item_id = format!("{id}-{}", plan.value);
                                        div()
                                            .id(plan.value)
                                            .look(plan_card_look())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new().grid().flex_grow_1().gap_1p5(),
                                                    )
                                                    .child(
                                                        Label::new()
                                                            .r#for(item_id.clone())
                                                            .child(plan.label),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .text_xs()
                                                                    .line_height(rems(1.0))
                                                                    .tabular(),
                                                            )
                                                            .child(plan.price),
                                                    ),
                                            )
                                            .child(
                                                RadioGroupItem::new()
                                                    .look(
                                                        Look::new().after(|look| {
                                                            look.absolute().inset_0()
                                                        }),
                                                    )
                                                    .value(plan.value)
                                                    .id(item_id),
                                            )
                                            .into_any_element()
                                    })),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_3())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Every paid plan includes:"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .flex_col()
                                                    .gap_2()
                                                    .text_size(px(13.0)),
                                            )
                                            .role(Role::List)
                                            .children(FEATURES.into_iter().map(|feature| {
                                                div()
                                                    .id(feature)
                                                    .look(Look::new().flex().gap_2())
                                                    .child(
                                                        CheckIcon::new().look(
                                                            Look::new()
                                                                .text_color(theme().primary_ink)
                                                                .mt_0p5()
                                                                .size_4()
                                                                .flex_shrink_0(),
                                                        ),
                                                    )
                                                    .child(feature)
                                            })),
                                    ),
                            )
                            .child(
                                DialogFooter::new()
                                    .child(DialogClose::new().look(look_2).child("Cancel"))
                                    .child(DialogClose::new().look(look_3).child("Change plan")),
                            ),
                    ),
            )
    }
}
