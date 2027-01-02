use gpui::Role;
use ndekoui_gpui::icons::{BrushIcon, EraserIcon, Icon, ScissorsIcon, SwatchBookIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

struct Tool {
    value: &'static str,
    label: &'static str,
    icon: Icon,
    default_checked: Option<bool>,
}

const TOOLS: &[Tool] = &[
    Tool {
        value: "palette",
        label: "Palette",
        icon: SwatchBookIcon,
        default_checked: Some(true),
    },
    Tool {
        value: "brush",
        label: "Brush",
        icon: BrushIcon,
        default_checked: None,
    },
    Tool {
        value: "eraser",
        label: "Eraser",
        icon: EraserIcon,
        default_checked: None,
    },
    Tool {
        value: "cut",
        label: "Cut",
        icon: ScissorsIcon,
        default_checked: None,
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

pub struct Checkbox17 {
    key: Key,
}

component!(Checkbox17);
ndekoui_gpui::default_new!(Checkbox17);

#[allow(dead_code)]
impl Checkbox17 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Checkbox17 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().grid().w_full().grid_cols(2).gap_3())
            .role(Role::Group)
            .aria_label("Tools")
            .children(TOOLS.iter().map(|tool| {
                let item_id = format!("{id}-{}", tool.value);
                div()
                    .id(tool.value)
                    .look(choice_card_look())
                    .child(
                        div()
                            .look(Look::new().flex().justify_between().gap_2())
                            .child(
                                Checkbox::new()
                                    .look(
                                        Look::new()
                                            .order(1)
                                            .after(|look| look.absolute().inset_0()),
                                    )
                                    .id(item_id.clone())
                                    .value(tool.value)
                                    .default_checked(tool.default_checked.unwrap_or_default()),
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
