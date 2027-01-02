use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

#[derive(Clone)]
struct Framework {
    value: &'static str,
    label: &'static str,
}

const FRAMEWORKS: [Framework; 4] = [
    Framework {
        value: "react",
        label: "React",
    },
    Framework {
        value: "nextjs",
        label: "Next.js",
    },
    Framework {
        value: "astro",
        label: "Astro",
    },
    Framework {
        value: "gatsby",
        label: "Gatsby",
    },
];

fn inset_field_look() -> Look {
    Look::new()
        .w_full()
        .min_w_0()
        .rounded(theme().radius_md)
        .border_1()
        .border_color(transparent_black())
        .bg(theme().card)
        .text_base()
        .line_height(rems(1.5))
        .text_color(theme().foreground)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .max_w_80()
        .gap_0()
        .pt_2()
        .selection(|look| {
            look.bg(theme().primary)
                .text_color(theme().primary_foreground)
        })
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .focus_visible(|look| {
            look.border_color(theme().foreground.opacity(0.3))
                .ring(px(3.0), theme().ring.opacity(0.25))
        })
        .disabled(|look| look.pointer_events_none().cursor_not_allowed().opacity(0.5))
        .has_focus_visible(|look| {
            look.border_color(theme().foreground.opacity(0.3))
                .ring(px(3.0), theme().ring.opacity(0.25))
        })
        .has_data("popup-open", |look| {
            look.border_color(theme().foreground.opacity(0.3))
        })
        .has_data("disabled", |look| look.cursor_not_allowed().opacity(0.5))
        .when_data("aria-invalid", |look| {
            look.border_color(theme().destructive.opacity(0.6))
                .ring_color(theme().destructive.opacity(0.2))
        })
        .when_data("invalid", |look| {
            look.border_color(theme().destructive.opacity(0.6))
                .ring_color(theme().destructive.opacity(0.2))
        })
        .md(|look| look.text_size(px(13.0)))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .ring_color(theme().foreground.opacity(0.15))
                .focus_visible(|look| {
                    look.border_color(theme().foreground.opacity(0.25))
                        .ring_color(theme().ring.opacity(0.25))
                })
                .when_data("aria-invalid", |look| {
                    look.ring_color(theme().destructive.opacity(0.4))
                })
                .when_data("invalid", |look| {
                    look.ring_color(theme().destructive.opacity(0.4))
                })
        })
}

fn bare_trigger_look() -> Look {
    Look::new()
        .h_7()
        .bg(transparent_black())
        .shadow_none()
        .ring_width(px(0.0))
        .focus_visible(|look| look.border_color(transparent_black()).ring_width(px(0.0)))
        .when_data("popup-open", |look| look.border_color(transparent_black()))
        .dark(|look| {
            look.bg(transparent_black())
                .focus_visible(|look| look.border_color(transparent_black()))
        })
}

fn framework_item_label(row: &Framework) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

fn frameworks_item_labels() -> Vec<ItemLabel> {
    FRAMEWORKS.iter().map(framework_item_label).collect()
}

pub struct Select29 {
    key: Key,
}

component!(Select29);
ndekoui_gpui::default_new!(Select29);

#[allow(dead_code)]
impl Select29 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select29 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = frameworks_item_labels();
        Field::new()
            .look(inset_field_look())
            .child(
                FieldLabel::new()
                    .look(Look::new().px_2p5().text_xs().line_height(rems(1.0)))
                    .child("Framework"),
            )
            .child(
                Select::new()
                    .items(items)
                    .child(
                        SelectTrigger::new()
                            .look(bare_trigger_look())
                            .child(SelectValue::new().placeholder("Pick a framework")),
                    )
                    .child(
                        SelectContent::new().children(FRAMEWORKS.iter().map(|framework| {
                            SelectItem::new()
                                .key(framework.value)
                                .value(framework.value)
                                .child(framework.label)
                        })),
                    ),
            )
    }
}
