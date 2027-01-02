use ndekoui_gpui::icons::{LightbulbIcon, ThumbsUpIcon, TriangleAlertIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentGlyph {
    Lightbulb,
    TriangleAlert,
    ThumbsUp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SegmentOption {
    pub value: &'static str,
    pub label: &'static str,
    pub icon: Option<SegmentGlyph>,
}

fn thumb_look() -> Look {
    Look::new()
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.09))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn track_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .w_full()
        .rounded(theme().radius_lg)
        .p_0p5()
}

fn glyph_view_of(glyph: SegmentGlyph) -> AnyElement {
    match glyph {
        SegmentGlyph::Lightbulb => LightbulbIcon::new().into_any_element(),
        SegmentGlyph::TriangleAlert => TriangleAlertIcon::new().into_any_element(),
        SegmentGlyph::ThumbsUp => ThumbsUpIcon::new().into_any_element(),
    }
}

fn option_of(options: &[SegmentOption], next_values: &[String]) -> Option<SegmentOption> {
    let next_value = next_values.first()?;
    let mut candidates = options.iter();
    let found = candidates.find(|candidate| candidate.value == next_value);
    found.copied()
}

pub struct ChoiceSegments {
    key: Key,
    value: &'static str,
    options: Vec<SegmentOption>,
    on_value_change: EventHandler<&'static str>,
    label: String,
    look: Option<Look>,
}

component!(ChoiceSegments);

#[allow(dead_code)]
impl ChoiceSegments {
    #[track_caller]
    pub fn new(options: impl Into<Vec<SegmentOption>>) -> Self {
        Self {
            key: Key::here(),
            value: "",
            options: options.into(),
            on_value_change: Callback::new(|_| {}),
            label: String::new(),
            look: None,
        }
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for ChoiceSegments {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value,
            options,
            on_value_change,
            label,
            look,
            ..
        } = self;

        let pressed_values = vec![value.to_string()];
        let choices = options.clone();
        let change_value = move |next_values: Vec<String>| {
            let option = option_of(&choices, &next_values);
            if let Some(option) = option {
                on_value_change.call(option.value);
            }
        };
        let caller_looks = look.unwrap_or_default();
        let looks = cn([track_look(), caller_looks]);
        ToggleGroup::new()
            .look(looks)
            .aria_label(label)
            .value(pressed_values)
            .on_value_change(change_value)
            .travel(true)
            .size(ToggleSize::Sm)
            .indicator_look(thumb_look())
            .children(options.into_iter().map(|option| {
                ToggleGroupItem::new()
                    .key(option.value)
                    .look(Look::new().flex_1().rounded(theme().radius_md))
                    .value(option.value)
                    .children(option.icon.map(glyph_view_of))
                    .child(option.label)
            }))
    }
}
