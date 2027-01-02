use ndekoui_gpui::icons::{BrushIcon, EraserIcon, Icon, ScissorsIcon, SwatchBookIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

struct Tool {
    value: &'static str,
    label: &'static str,
    icon: Icon,
}

const TOOLS: &[Tool] = &[
    Tool {
        value: "palette",
        label: "Palette",
        icon: SwatchBookIcon,
    },
    Tool {
        value: "brush",
        label: "Brush",
        icon: BrushIcon,
    },
    Tool {
        value: "eraser",
        label: "Eraser",
        icon: EraserIcon,
    },
    Tool {
        value: "cut",
        label: "Cut",
        icon: ScissorsIcon,
    },
];

fn choice_card_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .bg(theme().card)
        .p_4()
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

pub struct Radio11 {
    key: Key,
}

component!(Radio11);
ndekoui_gpui::default_new!(Radio11);

#[allow(dead_code)]
impl Radio11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        RadioGroup::new()
            .look(Look::new().w_full().grid_cols(2))
            .default_value("palette")
            .aria_label("Tool")
            .children(TOOLS.iter().map(|tool| {
                let item_id = format!("{id}-{}", tool.value);
                div()
                    .id(tool.value)
                    .look(choice_card_look())
                    .child(
                        div()
                            .look(Look::new().flex().justify_between().gap_2())
                            .child(
                                RadioGroupItem::new()
                                    .look(
                                        Look::new()
                                            .order(1)
                                            .after(|look| look.absolute().inset_0()),
                                    )
                                    .value(tool.value)
                                    .id(item_id.clone()),
                            )
                            .child(
                                (tool.icon)
                                    .draw()
                                    .look(Look::new().text_color(theme().muted_foreground).size_4())
                                    .into_any_element(),
                            ),
                    )
                    .child(Label::new().r#for(item_id).child(tool.label))
                    .into_any_element()
            }))
    }
}
