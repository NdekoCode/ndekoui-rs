use ndekoui_gpui::icons::{AlignCenterIcon, AlignJustifyIcon, AlignLeftIcon, AlignRightIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

fn item_look() -> Look {
    Look::new()
        .rounded_none()
        .bg(theme().primary.opacity(0.8))
        .text_color(theme().primary_foreground)
        .first(|look| look.rounded_l(theme().radius_md))
        .last(|look| look.rounded_r(theme().radius_md))
        .hover(|look| {
            look.bg(theme().primary)
                .text_color(theme().primary_foreground)
        })
        .focus_visible(|look| look.z(10))
        .when_data("pressed", |look| {
            look.bg(theme().primary)
                .text_color(theme().primary_foreground)
        })
}

pub struct Button32 {
    key: Key,
}

component!(Button32);
ndekoui_gpui::default_new!(Button32);

#[allow(dead_code)]
impl Button32 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button32 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let alignment = use_signal(window, cx, || vec!["center".to_string()]);
        let value = alignment();
        let select_alignment = move |next_alignment: Vec<String>| {
            let has_selection = !next_alignment.is_empty();
            if has_selection {
                alignment.set(next_alignment);
            }
        };
        ToggleGroup::new()
            .look(
                Look::new()
                    .children_look(|look| {
                        look.not_last(|look| {
                            look.border_r(theme().hairline)
                                .border_color(theme().background)
                        })
                    })
                    .gap_0(),
            )
            .value(value)
            .on_value_change(select_alignment)
            .aria_label("Text alignment")
            .child(
                ToggleGroupItem::new()
                    .look(item_look())
                    .value("left")
                    .aria_label("Align left")
                    .child(AlignLeftIcon::new()),
            )
            .child(
                ToggleGroupItem::new()
                    .look(item_look())
                    .value("center")
                    .aria_label("Align center")
                    .child(AlignCenterIcon::new()),
            )
            .child(
                ToggleGroupItem::new()
                    .look(item_look())
                    .value("right")
                    .aria_label("Align right")
                    .child(AlignRightIcon::new()),
            )
            .child(
                ToggleGroupItem::new()
                    .look(item_look())
                    .value("justify")
                    .aria_label("Align justify")
                    .child(AlignJustifyIcon::new()),
            )
    }
}
