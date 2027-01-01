use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;

#[derive(Clone)]
struct Day {
    value: &'static str,
    label: &'static str,
    default_checked: Option<bool>,
    disabled: Option<bool>,
}

const DAYS: &[Day] = &[
    Day {
        value: "monday",
        label: "Monday",
        default_checked: Some(true),
        disabled: None,
    },
    Day {
        value: "tuesday",
        label: "Tuesday",
        default_checked: Some(true),
        disabled: None,
    },
    Day {
        value: "wednesday",
        label: "Wednesday",
        default_checked: None,
        disabled: None,
    },
    Day {
        value: "thursday",
        label: "Thursday",
        default_checked: Some(true),
        disabled: None,
    },
    Day {
        value: "friday",
        label: "Friday",
        default_checked: Some(true),
        disabled: None,
    },
    Day {
        value: "saturday",
        label: "Saturday",
        default_checked: None,
        disabled: None,
    },
    Day {
        value: "sunday",
        label: "Sunday",
        default_checked: None,
        disabled: Some(true),
    },
];

fn day_chip_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .size_8()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme().card)
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().foreground)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.15))
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .has_data("checked", |look| {
            look.bg(theme().primary)
                .text_color(theme().primary_foreground)
                .ring_color(mix(black(), theme().primary, 0.15))
        })
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .has_data("disabled", |look| look.cursor_not_allowed().opacity(0.5))
        .dark(|look| {
            look.has_data("checked", |look| {
                look.ring_color(mix(white(), theme().primary, 0.15))
            })
        })
}

pub struct Checkbox19 {
    key: Key,
}

component!(Checkbox19);
ndekoui_gpui::default_new!(Checkbox19);

#[allow(dead_code)]
impl Checkbox19 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox19 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().flex_col().gap_y_3())
            .role(Role::Group)
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .text_size(px(13.0))
                            .line_height(relative(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Days of the week"),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_1p5())
                    .children(DAYS.iter().map(|day| {
                        let item_id = format!("{id}-{}", day.value);
                        let initial = day
                            .label
                            .chars()
                            .next()
                            .map(String::from)
                            .unwrap_or_default();
                        html::label()
                            .key(day.value)
                            .look(day_chip_look())
                            .child(
                                Checkbox::new()
                                    .look(Look::new().sr_only())
                                    .id(item_id)
                                    .value(day.value)
                                    .default_checked(day.default_checked.unwrap_or_default())
                                    .disabled(day.disabled.unwrap_or_default()),
                            )
                            .child(
                                div()
                                    .look(Look::new())
                                    .data("aria-hidden", true)
                                    .child(initial.to_string()),
                            )
                            .child(div().look(Look::new().sr_only()).child(day.label))
                            .into_any_element()
                    })),
            )
    }
}
